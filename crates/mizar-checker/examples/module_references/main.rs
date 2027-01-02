//! Browse checked references in one entry module. See README.md for a local example.

use mizar_checker::source_sequent::check_module_references;
use mizar_frontend::source::SourceUnit;
use mizar_resolve::{
    imports::{LockedWorkspace, ModuleResolver},
    resolved_ast::{ModuleId, NameResolution},
};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator, SnapshotRegistry,
    SourceAnchor, SourceInput, SourceOriginInput, SourceRange, TextRange, ToolchainInfo,
    WorkspaceRoot, hash_text, normalize_source_path,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt::Write,
    fs,
    path::Path,
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let usage = "usage: module_references WORKSPACE MEMBER MODULE [use BYTE | refs FILE BYTE | origin FILE | lines FILE BYTE FILE BYTE ... | best FILE BYTE FILE BYTE ... | trace START END [BYTE] | files START END [FILE BYTE] | compare LEFT_START LEFT_END RIGHT_START RIGHT_END]";
    let [root, member, module, query @ ..] = args.as_slice() else {
        return Err(usage.into());
    };
    let root = Path::new(root).canonicalize()?;
    let files = matches!(query, [action, ..] if action == "files");
    let best = matches!(query, [action, ..] if action == "best");
    let mut open_at = None;
    let mut origin = None;
    let mut targets = Vec::new();
    let (use_at, refs_at, ranges, pick) = match query {
        [] => (None, None, vec![], None),
        [action, byte] if action == "use" => (Some(byte.parse::<usize>()?), None, vec![], None),
        [action, file] if action == "origin" => {
            origin = Some(root.join(file).canonicalize()?);
            (None, None, vec![], None)
        }
        [action, rest @ ..] if action == "lines" || best => {
            let (pairs, tail) = rest.as_chunks::<2>();
            if pairs.len() < 2 || !tail.is_empty() {
                return Err(usage.into());
            }
            for [file, byte] in pairs {
                targets.push((root.join(file).canonicalize()?, byte.parse::<usize>()?));
            }
            (None, None, vec![], None)
        }
        [action, file, byte] if action == "refs" => (
            None,
            Some((root.join(file).canonicalize()?, byte.parse::<usize>()?)),
            vec![],
            None,
        ),
        [action, a, b, rest @ ..] if action == "trace" && rest.len() <= 1 => {
            let range = a.parse::<usize>()?..b.parse()?;
            let pick = rest.first().map(|byte| byte.parse::<usize>()).transpose()?;
            (None, None, vec![range], pick)
        }
        [_, a, b, rest @ ..] if files => {
            let range = a.parse::<usize>()?..b.parse()?;
            open_at = match rest {
                [] => None,
                [file, byte] => Some((root.join(file).canonicalize()?, byte.parse::<usize>()?)),
                _ => return Err(usage.into()),
            };
            (None, None, vec![range], None)
        }
        [action, a, b, c, d] if action == "compare" => (
            None,
            None,
            vec![a.parse::<usize>()?..b.parse()?, c.parse()?..d.parse()?],
            None,
        ),
        _ => return Err(usage.into()),
    };
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-UTF-8 root")?);
    let locked = LockedWorkspace::read(&workspace, Some(member))?;
    let (_, package, manifest) = locked.members().next().ok_or("unknown workspace member")?;
    let entry = ModuleId::new(package.package_id.clone(), ModulePath::new(module));

    // Capture the locked sources together. Only the resolver selects import edges.
    let mut inputs = Vec::new();
    for package in locked.packages().values() {
        for file in &package.files {
            let path = package.root.join(&file.normalized_path);
            let stem = file
                .source_relative_path
                .strip_suffix(".miz")
                .ok_or("invalid module")?;
            inputs.push((
                DiskSourceLoader::new(&package.root),
                SourceInput {
                    package_id: package.package_id.clone(),
                    module_path: ModulePath::new(stem.replace('/', ".")),
                    normalized_path: normalize_source_path(&package.root, &path)?,
                    edition: package.edition.clone(),
                    origin: SourceOriginInput::Disk { path },
                },
            ));
        }
    }
    let ids = InMemorySessionIdAllocator::new();
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, sources) = registry.load_snapshot(
        ids.next_request_id()?,
        (
            workspace.clone(),
            vec![],
            hash_text(&fs::read_to_string(root.join("Cargo.lock"))?),
            ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
            manifest,
        ),
        inputs,
    )?;
    let captured = sources
        .iter()
        .map(|(src, _)| {
            (
                ModuleId::new(src.package_id.clone(), src.module_path.clone()),
                src,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let graph = ModuleResolver::load_with_frontends(
        &workspace,
        &entry,
        captured
            .get(&entry)
            .ok_or("unknown entry module")?
            .source_hash,
        snapshot.id,
        &ids,
        &BTreeMap::new(),
        |id, output, _| {
            let saved = captured.get(id).ok_or("uncaptured module")?;
            let unit = &output.source;
            if saved.source_hash != unit.source_hash
                || saved.text != unit.source_text
                || saved.normalized_path != unit.normalized_path
                || saved.edition != unit.edition
                || saved.loading_map.as_ref().map(|m| &m.segments)
                    != unit.loading_map.as_ref().map(|m| &m.segments)
            {
                return Err("source changed during load".into());
            }
            Ok(())
        },
    )
    .map_err(|error| format!("module load failed: {error}"))?;
    let checked = check_module_references(&graph).map_err(|error| {
        let reason = match error.as_str() {
            "name.unresolved: unsupported source occurrence"
            | "name.unsupported-application"
            | "checker.unsupported-application" => "unsupported occurrence",
            _ if error.starts_with("name.unresolved: ") => "unresolved reference",
            _ => "reference check failed",
        };
        format!("{reason}: {error}")
    })?;

    let (source, _) = graph.source(&entry).ok_or("missing entry")?;
    let source = source.source_context().ok_or("missing entry source")?;
    let mut report = String::new();
    let mut boundaries = String::new();
    let mut builtins = String::new();
    let cover = !targets.is_empty();
    let exact = !ranges.is_empty() || origin.is_some() || cover;
    let single = ranges.len() == 1;
    if exact {
        let original = if source.loading_map.is_some() {
            graph
                .source_comments(&entry)
                .ok_or("missing entry witness")?
                .original_text()
        } else {
            &source.source_text
        };
        let invalid = ranges
            .iter()
            .any(|r| r.is_empty() || original.get(r.clone()).is_none());
        if let [range] = ranges.as_slice() {
            if invalid || pick.is_some_and(|p| p >= original.len() || !original.is_char_boundary(p))
            {
                return Err(
                    "expected a nonempty original UTF-8 range and an optional entry byte".into(),
                );
            }
            writeln!(report, "range [{}..{})", range.start, range.end)?;
        } else if let [left, right] = ranges.as_slice() {
            if invalid || left == right {
                return Err("expected distinct nonempty original UTF-8 byte ranges".into());
            }
            writeln!(
                report,
                "left [{}..{}) | right [{}..{})",
                left.start, left.end, right.start, right.end
            )?;
        }
    }
    // A call and a citation can have different spellings and the same SymbolId.
    let mut owners = BTreeMap::new();
    for (id, row) in checked.iter() {
        let site = row.site();
        let text = source
            .source_text
            .get(site.range().start..site.range().end)
            .ok_or("invalid occurrence")?;
        // A normalized CRLF still separates lines. Keep the owner even if no site fits.
        if cover && text.contains('\n') {
            match row.resolution() {
                NameResolution::Resolved(target) => {
                    owners.entry(target.symbol()).or_insert_with(Vec::new);
                }
                NameResolution::ResolvedBuiltin(_) => {}
                _ => return Err("unsupported reference result".into()),
            }
            continue;
        }
        let (at, bytes, number) = location(&root, source, site.range(), exact)?;
        if use_at.is_some_and(|offset| !bytes.contains(&offset)) {
            continue;
        }
        let line = format!("#{} {at} {text:?}", id.index());
        let mut full = [false; 2];
        let mut partial = Vec::new();
        for (i, range) in ranges.iter().enumerate() {
            if range.start <= bytes.start && bytes.end <= range.end {
                full[i] = true;
            } else if range.start < bytes.end && bytes.start < range.end {
                partial.push(if single {
                    "range"
                } else {
                    ["left", "right"][i]
                });
            }
        }
        let side = match full {
            [true, false] if single => "inside ",
            [true, true] => "both ",
            [true, false] => "left ",
            [false, true] => "right ",
            _ => "",
        };
        match row.resolution() {
            NameResolution::Resolved(target) => {
                let hit = pick.is_some_and(|p| bytes.contains(&p));
                let position = (number, bytes.start, id.index());
                owners
                    .entry(target.symbol())
                    .or_insert_with(Vec::new)
                    .push((position, line, full, side, partial, hit));
            }
            NameResolution::ResolvedBuiltin(target) if refs_at.is_none() => {
                let dest = if exact { &mut builtins } else { &mut report };
                let name = target.spelling();
                if !exact || !side.is_empty() {
                    writeln!(dest, "{side}{line} -> builtin {name} (no source)")?;
                }
                for side in partial {
                    writeln!(dest, "partial {side} {line} -> builtin {name} (no source)")?;
                }
            }
            NameResolution::ResolvedBuiltin(_) => {}
            _ => return Err("unsupported reference result".into()),
        }
    }
    let mut groups = 0;
    let mut selected = false;
    let mut declarations = BTreeMap::new();
    let mut lines = BTreeMap::new();
    let mut matched = BTreeSet::new();
    let mut coverage = BTreeMap::new();
    let mut selected_declarations = BTreeMap::new();
    let mut spellings = BTreeMap::new();
    for (ordinal, (symbol, uses)) in owners.into_iter().enumerate() {
        let (owner, env) = graph.source(symbol.module()).ok_or("missing owner")?;
        let decl = owner
            .arena()
            .node(graph.declaration(symbol)?)
            .ok_or("missing declaration")?;
        let SourceAnchor::Range(range) = decl.origin().anchor() else {
            return Err("missing declaration range".into());
        };
        let owner = owner.source_context().ok_or("missing owner source")?;
        let (at, bytes, _) = location(&root, owner, *range, exact)?;
        let mut chosen = origin.as_ref() == Some(&owner.file_path);
        for (index, (file, byte)) in open_at.iter().chain(&targets).enumerate() {
            if owner.file_path != *file {
                continue;
            }
            let original = if owner.loading_map.is_some() {
                graph
                    .source_comments(symbol.module())
                    .ok_or("missing declaration witness")?
                    .original_text()
            } else {
                &owner.source_text
            };
            if *byte >= original.len() || !original.is_char_boundary(*byte) {
                return Err("expected an original UTF-8 declaration byte".into());
            }
            if cover && bytes.contains(byte) {
                matched.insert(index);
                chosen = true;
            }
        }
        if cover && !chosen {
            continue;
        }
        if let Some((file, offset)) = &refs_at
            && (!bytes.contains(offset) || owner.file_path != *file)
        {
            continue;
        }
        let info = env.symbols().get(symbol).ok_or("missing symbol")?;
        let (key, _) = locked
            .packages()
            .iter()
            .find(|(_, p)| &p.package_id == symbol.module().package())
            .ok_or("missing declaring package")?;
        let name = format!(
            "{}@{}/{}.{}",
            key.name,
            key.version,
            symbol.module().path().as_str(),
            info.primary_spelling()
        );
        if origin.is_some() || cover {
            let declaration = format!("S{ordinal} {name} {at}");
            for ((number, start, index), line, ..) in uses {
                if cover {
                    coverage
                        .entry(number)
                        .or_insert_with(BTreeSet::new)
                        .insert(ordinal);
                }
                let sites = lines.entry(number).or_insert_with(BTreeMap::new);
                let site = format!("{line} -> SymbolId {declaration}");
                sites.insert((start, index), (chosen, site));
            }
            if cover {
                if best {
                    selected_declarations.insert(ordinal, declaration);
                }
                groups += 1;
                continue;
            }
            spellings
                .entry(info.primary_spelling())
                .or_insert_with(Vec::new)
                .push((chosen, declaration));
            continue;
        }
        if single {
            let mut inside = Vec::new();
            let mut outside = Vec::new();
            let mut hits = Vec::new();
            for ((_, _, index), line, full, _, partial, hit) in uses {
                if !partial.is_empty() {
                    writeln!(boundaries, "partial range {line} -> {name} {at}")?;
                    continue;
                }
                if hit {
                    hits.push(format!("#{index}"));
                }
                if full[0] {
                    inside.push((index, line));
                } else if !files {
                    outside.push(line);
                }
            }
            if inside.is_empty() {
                continue;
            }
            groups += 1;
            if files {
                // File and position order the index. Even coincident symbols stay separate.
                declarations
                    .entry(&owner.file_path)
                    .or_insert_with(BTreeMap::new)
                    .insert(
                        (bytes.start, bytes.end, symbol),
                        (format!("{:?} {name} {at}", info.kind()), inside),
                    );
                continue;
            }
            if let Some(byte) = pick
                && !outside.is_empty()
                && !hits.is_empty()
            {
                selected = true;
                write!(report, "Selected at byte {byte} via {} | ", hits.join(", "))?;
            }
            writeln!(report, "{:?} {name} {at}", info.kind())?;
            for (_, line) in inside {
                writeln!(report, "  inside {line}")?;
            }
            if outside.is_empty() {
                writeln!(report, "  no outside checked use")?;
            }
            for line in outside {
                writeln!(report, "  outside {line}")?;
            }
            continue;
        }
        let mut ids = Vec::new();
        let mut sides = [false; 2];
        for ((_, _, index), line, full, side, partial, _) in uses {
            for edge in partial {
                writeln!(boundaries, "partial {edge} {line} -> {name} {at}")?;
            }
            if exact && full == [false; 2] {
                continue;
            }
            sides[0] |= full[0];
            sides[1] |= full[1];
            writeln!(report, "{side}{line} -> {name}")?;
            ids.push(format!("#{index}"));
        }
        if exact {
            let class = match sides {
                [true, true] => "shared",
                [true, false] => "left only",
                [false, true] => "right only",
                _ => continue,
            };
            groups += 1;
            write!(report, "{class} | ")?;
        }
        writeln!(
            report,
            "{:?} {name} {at} <- {}\n",
            info.kind(),
            ids.join(", ")
        )?;
    }
    for (file, positions) in declarations {
        let path = file.strip_prefix(&root).unwrap_or(file);
        writeln!(report, "Open {}", path.display())?;
        for ((start, end, _), (declaration, sites)) in positions {
            let ids = sites
                .iter()
                .map(|(id, _)| format!("#{id}"))
                .collect::<Vec<_>>();
            writeln!(report, "  {declaration} <- {}", ids.join(", "))?;
            if let Some((chosen, byte)) = &open_at
                && chosen == file
                && (start..end).contains(byte)
            {
                selected = true;
                writeln!(report, "    Selected at byte {byte}")?;
                for (_, line) in sites {
                    writeln!(report, "    inside {line}")?;
                }
            }
        }
    }
    if open_at.is_some() && !selected {
        writeln!(
            report,
            "No declaration used in this range matches that position."
        )?;
    }
    if let Some(byte) = pick
        && !selected
    {
        writeln!(
            report,
            "No symbol used both inside and outside matches byte {byte}."
        )?;
    }
    if best {
        if matched.len() != targets.len() || groups < 2 {
            writeln!(report, "No matching selection of multiple declarations.")?;
        } else if let Some(maximum) = coverage.values().map(BTreeSet::len).max() {
            for (number, symbols) in coverage {
                if symbols.len() != maximum {
                    continue;
                }
                writeln!(
                    report,
                    "Line {number} covers {maximum} of {groups} selected SymbolIds"
                )?;
                for (_, site) in lines[&number].values() {
                    writeln!(report, "  {site}")?;
                }
                for (ordinal, declaration) in &selected_declarations {
                    if !symbols.contains(ordinal) {
                        writeln!(report, "  missing SymbolId {declaration}")?;
                    }
                }
            }
        } else {
            writeln!(report, "No complete selected use on a single line.")?;
            for declaration in selected_declarations.values() {
                writeln!(report, "  missing SymbolId {declaration}")?;
            }
        }
    } else if cover {
        let mut show = |numbers: &[u32]| -> std::fmt::Result {
            writeln!(report, "Lines {numbers:?}")?;
            for number in numbers {
                for (_, site) in lines[number].values() {
                    writeln!(report, "  {site}")?;
                }
            }
            Ok(())
        };
        if matched.len() == targets.len() && groups >= 2 {
            for (&number, symbols) in &coverage {
                if symbols.len() == groups {
                    show(&[number])?;
                    selected = true;
                }
            }
            if !selected {
                let mut later = coverage.iter();
                while let Some((&first, left)) = later.next() {
                    for (&second, right) in later.clone() {
                        if left.union(right).count() == groups {
                            show(&[first, second])?;
                            selected = true;
                        }
                    }
                }
            }
        }
        if !selected {
            writeln!(report, "No matching set of one or two lines.")?;
        }
    } else if let Some(file) = &origin {
        let path = file.strip_prefix(&root).unwrap_or(file);
        writeln!(report, "Declaration source {}", path.display())?;
        for (number, sites) in lines {
            if !sites.values().any(|(chosen, _)| *chosen) {
                continue;
            }
            selected = true;
            writeln!(report, "Line {number}")?;
            for (chosen, site) in sites.values() {
                let role = if *chosen { "select" } else { "other file" };
                writeln!(report, "  {role} {site}")?;
            }
        }
        if !selected {
            writeln!(report, "No matching checked occurrence in this entry.")?;
        }
        for (spelling, ids) in spellings {
            if ids.iter().any(|(hit, _)| *hit) && ids.iter().any(|(hit, _)| !hit) {
                writeln!(report, "Same name {spelling:?}, distinct SymbolIds")?;
                for (_, id) in ids {
                    writeln!(report, "  {id}")?;
                }
            }
        }
    } else if exact {
        writeln!(
            report,
            "{groups} source owners\nPartial overlaps (excluded)\n{boundaries}Builtins (no source owner)\n{builtins}"
        )?;
    }
    if !graph.documentation_current(snapshot.id) {
        return Err("source inputs changed".into());
    }
    println!(
        "{}.{} | {} checked occurrences | disk bytes [start..end)",
        member,
        module,
        checked.len()
    );
    if report.is_empty() {
        println!("No matching checked occurrence in this entry.");
    } else {
        print!("{report}");
    }
    Ok(())
}

fn location(
    root: &Path,
    source: &SourceUnit,
    range: SourceRange,
    exact: bool,
) -> Result<(String, std::ops::Range<usize>, u32), Box<dyn Error>> {
    let pos = source
        .line_map
        .line_column_range(range)
        .map_err(|_| "invalid source range")?
        .start;
    let mut bytes = TextRange {
        start: range.start,
        end: range.end,
    };
    if let Some(map) = &source.loading_map {
        let mapped = map
            .original_range_for_loaded(range.source_id, bytes)
            .map_err(|_| "invalid disk range")?;
        if exact && mapped.kind != mizar_session::LoadedToOriginalRangeKind::Exact {
            return Err("inexact disk range".into());
        }
        bytes = mapped.original;
    }
    if exact && bytes.start >= bytes.end {
        return Err("empty disk range".into());
    }
    let path = source
        .file_path
        .strip_prefix(root)
        .unwrap_or(&source.file_path);
    Ok((
        format!(
            "{}:{}:{} [{}..{})",
            path.display(),
            pos.line,
            pos.column,
            bytes.start,
            bytes.end
        ),
        bytes.start..bytes.end,
        pos.line,
    ))
}
