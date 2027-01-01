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
use std::{collections::BTreeMap, error::Error, fmt::Write, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let usage = "usage: module_references WORKSPACE MEMBER MODULE [use BYTE | refs FILE BYTE | spellings BYTE [BYTE ...] | trace START END [BYTE] | compare LEFT_START LEFT_END RIGHT_START RIGHT_END]";
    let [root, member, module, query @ ..] = args.as_slice() else {
        return Err(usage.into());
    };
    let root = Path::new(root).canonicalize()?;
    let mut spellings = BTreeMap::new();
    let (use_at, refs_at, ranges, pick) = match query {
        [] => (None, None, vec![], None),
        [action, byte] if action == "use" => (Some(byte.parse::<usize>()?), None, vec![], None),
        [action, positions @ ..] if action == "spellings" && !positions.is_empty() => {
            for byte in positions {
                spellings.insert(byte.parse::<usize>()?, String::new());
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

    let (entry_source, _) = graph.source(&entry).ok_or("missing entry")?;
    let source = entry_source
        .source_context()
        .ok_or("missing entry source")?;
    let mut report = String::new();
    let mut boundaries = String::new();
    let mut builtins = String::new();
    let exact = !ranges.is_empty() || !spellings.is_empty();
    let trace = ranges.len() == 1;
    let original = if exact && source.loading_map.is_some() {
        graph
            .source_comments(&entry)
            .ok_or("missing entry witness")?
            .original_text()
    } else {
        &source.source_text
    };
    if exact {
        for &byte in spellings.keys() {
            if byte >= original.len() || !original.is_char_boundary(byte) {
                return Err("expected an original UTF-8 entry byte before EOF".into());
            }
        }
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
        let (at, bytes) = location(&root, source, site.range(), exact)?;
        if use_at.is_some_and(|offset| !bytes.contains(&offset)) {
            continue;
        }
        let text = if spellings.is_empty() {
            source.source_text.get(site.range().start..site.range().end)
        } else {
            original.get(bytes.clone())
        }
        .ok_or("invalid occurrence")?;
        let mut line = format!("#{} {at} {text:?}", id.index());
        if !spellings.is_empty() {
            let node = entry_source
                .arena()
                .node(site.node())
                .ok_or("missing reference node")?;
            write!(line, " {:?}", node.kind())?;
        }
        let mut full = [false; 2];
        let mut partial = Vec::new();
        for (i, range) in ranges.iter().enumerate() {
            if range.start <= bytes.start && bytes.end <= range.end {
                full[i] = true;
            } else if range.start < bytes.end && bytes.start < range.end {
                partial.push(if trace { "range" } else { ["left", "right"][i] });
            }
        }
        let side = match full {
            [true, false] if trace => "inside ",
            [true, true] => "both ",
            [true, false] => "left ",
            [false, true] => "right ",
            _ => "",
        };
        match row.resolution() {
            NameResolution::Resolved(target) => {
                let hit = pick.is_some_and(|p| bytes.contains(&p));
                owners
                    .entry(target.symbol())
                    .or_insert_with(Vec::new)
                    .push((id.index(), line, full, side, partial, hit, bytes, text));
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
    for (symbol, uses) in owners {
        let (owner, env) = graph.source(symbol.module()).ok_or("missing owner")?;
        let decl = owner
            .arena()
            .node(graph.declaration(symbol)?)
            .ok_or("missing declaration")?;
        let SourceAnchor::Range(range) = decl.origin().anchor() else {
            return Err("missing declaration range".into());
        };
        let owner = owner.source_context().ok_or("missing owner source")?;
        let (at, bytes) = location(&root, owner, *range, exact)?;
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
        if !spellings.is_empty() {
            for (_, line, .., bytes, text) in &uses {
                for (_, out) in spellings.range_mut(bytes.clone()) {
                    writeln!(out, "  from {line} -> {name} {at}")?;
                    let mut found = false;
                    for (_, other, .., written) in &uses {
                        if written != text {
                            writeln!(out, "  other {other}")?;
                            found = true;
                        }
                    }
                    if !found {
                        writeln!(out, "  no other spelling")?;
                    }
                }
            }
            continue;
        }
        if trace {
            let mut inside = Vec::new();
            let mut outside = Vec::new();
            let mut hits = Vec::new();
            for (index, line, full, _, partial, hit, ..) in uses {
                if !partial.is_empty() {
                    writeln!(boundaries, "partial range {line} -> {name} {at}")?;
                    continue;
                }
                if hit {
                    hits.push(format!("#{index}"));
                }
                if full[0] {
                    inside.push(line);
                } else {
                    outside.push(line);
                }
            }
            if inside.is_empty() {
                continue;
            }
            groups += 1;
            if let Some(byte) = pick
                && !outside.is_empty()
                && !hits.is_empty()
            {
                selected = true;
                write!(report, "Selected at byte {byte} via {} | ", hits.join(", "))?;
            }
            writeln!(report, "{:?} {name} {at}", info.kind())?;
            for line in inside {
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
        for (index, line, full, side, partial, ..) in uses {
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
    if let Some(byte) = pick
        && !selected
    {
        writeln!(
            report,
            "No symbol used both inside and outside matches byte {byte}."
        )?;
    }
    for (byte, matches) in spellings {
        writeln!(report, "Selected byte {byte}")?;
        if matches.is_empty() {
            writeln!(report, "  no checked source reference")?;
        } else {
            report.push_str(&matches);
        }
    }
    if !ranges.is_empty() {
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
) -> Result<(String, std::ops::Range<usize>), Box<dyn Error>> {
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
    ))
}
