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
    ops::Range,
    path::Path,
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let usage = "usage: module_references WORKSPACE MEMBER MODULE [use BYTE | refs FILE BYTE | trace START END [BYTE] | files START END [FILE BYTE] | compare LEFT_START LEFT_END RIGHT_START RIGHT_END | span FILE BYTE FILE BYTE | directed FILE BYTE FILE BYTE | width FILE BYTE FILE BYTE BUDGET | mutual FILE BYTE FILE BYTE | fixed START END FILE BYTE | exclude START END FILE BYTE]";
    let [root, member, module, query @ ..] = args.as_slice() else {
        return Err(usage.into());
    };
    let root = Path::new(root).canonicalize()?;
    let files = matches!(query, [action, ..] if action == "files");
    let directed = matches!(query, [action, ..] if action == "directed");
    let mutual = matches!(query, [action, ..] if action == "mutual");
    let exclude = matches!(query, [action, ..] if action == "exclude");
    let mut open_at = None;
    let mut span_at = Vec::new();
    let mut budget = None;
    let mut fixed = None;
    let (use_at, refs_at, ranges, pick) = match query {
        [] => (None, None, vec![], None),
        [action, byte] if action == "use" => (Some(byte.parse::<usize>()?), None, vec![], None),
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
        [action, a, b, c, d, rest @ ..]
            if (rest.is_empty() && (action == "span" || directed || mutual))
                || (action == "width" && rest.len() == 1) =>
        {
            if let [bytes] = rest {
                budget = Some(bytes.parse::<usize>()?);
            }
            for (file, byte) in [(a, b), (c, d)] {
                span_at.push((root.join(file).canonicalize()?, byte.parse::<usize>()?));
            }
            (None, None, vec![], None)
        }
        [action, start, end, file, byte] if action == "fixed" || exclude => {
            fixed = Some(start.parse::<usize>()?..end.parse()?);
            span_at.push((root.join(file).canonicalize()?, byte.parse::<usize>()?));
            (None, None, vec![], None)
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
    let exact = !ranges.is_empty() || !span_at.is_empty();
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
    let mut fixed_owner = None;
    let mut excluded = None;
    for (id, row) in checked.iter() {
        let site = row.site();
        let (at, bytes) = location(&root, source, site.range(), exact)?;
        if fixed.as_ref() == Some(&bytes) {
            let NameResolution::Resolved(target) = row.resolution() else {
                return Err("expected a source reference at the fixed site".into());
            };
            if fixed_owner.replace(target.symbol()).is_some() {
                return Err("ambiguous fixed reference".into());
            }
            if exclude {
                excluded = Some((id.index(), bytes.clone()));
                writeln!(report, "Excluded partner #{} {at}", id.index())?;
            } else {
                writeln!(report, "Fixed #{} {at}", id.index())?;
            }
        }
        if use_at.is_some_and(|offset| !bytes.contains(&offset)) {
            continue;
        }
        let text = source
            .source_text
            .get(site.range().start..site.range().end)
            .ok_or("invalid occurrence")?;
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
                owners
                    .entry(target.symbol())
                    .or_insert_with(Vec::new)
                    .push((id.index(), line, full, side, partial, hit, bytes));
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
    if fixed.is_some() && fixed_owner.is_none() {
        return Err("expected a complete checked reference at the fixed range".into());
    }
    let mut groups = 0;
    let mut selected = false;
    let mut declarations = BTreeMap::new();
    let mut sites = [Vec::new(), Vec::new()];
    let mut links = Vec::new();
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
        for (file, byte) in open_at.iter().chain(&span_at) {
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
        if !span_at.is_empty() {
            let anchored = fixed_owner == Some(symbol);
            let mut hits = span_at
                .iter()
                .enumerate()
                .filter(|(_, (file, byte))| owner.file_path == *file && bytes.contains(byte))
                .map(|(i, _)| i)
                .chain(anchored.then_some(1));
            let Some(i) = hits.next() else {
                continue;
            };
            if hits.next().is_some() {
                return Err("expected two distinct declaration symbols".into());
            }
            if !sites[i].is_empty() {
                return Err("ambiguous declaration position".into());
            }
            for (index, line, .., range) in uses {
                let link = format!("{line} -> {name} {at}");
                links.push((range.start, range.end, index, i, link));
                // Exclusion needs all original pairs. Only fixed restricts the initial set.
                if !anchored || exclude || fixed.as_ref() == Some(&range) {
                    sites[i].push(range);
                }
            }
            continue;
        }
        if single {
            let mut inside = Vec::new();
            let mut outside = Vec::new();
            let mut hits = Vec::new();
            for (index, line, full, _, partial, hit, _) in uses {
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
    if !span_at.is_empty() {
        let [a, b] = &sites;
        if a.is_empty() || b.is_empty() {
            return Err("expected two referenced source declarations".into());
        }
        let stage = if exclude { " before exclusion" } else { "" };
        writeln!(report, "{} candidate pairs{stage}", a.len() * b.len())?;
        links.sort();
        if directed || mutual || exclude || budget.is_some() {
            let mut occurrences = [Vec::new(), Vec::new()];
            for (start, end, id, side, link) in links {
                occurrences[side].push((id, start..end));
                writeln!(report, "{} {link}", ["A", "B"][side])?;
            }
            let [first, second] = &occurrences;
            if let Some(partner) = excluded {
                exclusion_changes(&mut report, first, second, partner)?;
            } else if let Some(bytes) = budget {
                search_width(&mut report, first, second, bytes)?;
            } else if mutual {
                mutual_pairs(&mut report, first, second)?;
            } else {
                writeln!(report, "A -> B")?;
                directed_spans(&mut report, first, second)?;
                writeln!(report, "B -> A")?;
                directed_spans(&mut report, second, first)?;
            }
        } else {
            for (start, end) in shortest_spans(a, b) {
                writeln!(report, "Shortest [{start}..{end}) | {} bytes", end - start)?;
                for (from, to, .., link) in &links {
                    if start <= *from && *to <= end {
                        writeln!(report, "  {link}")?;
                    }
                }
            }
        }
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

fn search_width(
    report: &mut String,
    a: &[(usize, Range<usize>)],
    b: &[(usize, Range<usize>)],
    budget: usize,
) -> std::fmt::Result {
    writeln!(report, "budget {budget} bytes | partner reuse allowed")?;
    let mut both = 0;
    let mut limiting = "";
    for (direction, from, to) in [("A -> B", a, b), ("B -> A", b, a)] {
        let span = |x: &Range<usize>, y: &Range<usize>| x.start.min(y.start)..x.end.max(y.end);
        let mut minima = Vec::new();
        for (id, x) in from {
            if let Some(len) = to.iter().map(|(_, y)| span(x, y).len()).min() {
                minima.push((id, x, len));
            }
        }
        let Some(width) = minima.iter().map(|(_, _, len)| *len).max() else {
            return writeln!(report, "unknown");
        };
        // Reuse makes each origin independent. Both directions must fit the same bound.
        if width > both {
            both = width;
            limiting = direction;
        } else if width == both {
            limiting = "both";
        }
        writeln!(report, "{direction} | minimum {width} bytes")?;
        for (id, x, len) in minima {
            let kind = if len == width { "limiting" } else { "nearest" };
            for (partner, y) in to {
                let Range { start, end } = span(x, y);
                if end - start == len {
                    writeln!(
                        report,
                        "  {kind} #{id} -> #{partner} [{start}..{end}) | {len} bytes"
                    )?;
                }
            }
            if len > budget {
                writeln!(report, "  no partner within budget #{id}")?;
            }
        }
    }
    writeln!(
        report,
        "both directions | minimum {both} bytes | limited by {limiting}"
    )
}

fn exclusion_changes(
    report: &mut String,
    from: &[(usize, Range<usize>)],
    to: &[(usize, Range<usize>)],
    (excluded, site): (usize, Range<usize>),
) -> std::fmt::Result {
    let mut changed = false;
    for (id, x) in from {
        let span = |y: &Range<usize>| x.start.min(y.start)..x.end.max(y.end);
        let old = span(&site);
        let remaining = to.iter().filter(|(j, _)| *j != excluded);
        let best = remaining.clone().map(|(_, y)| span(y).len()).min();
        // Only sources that chose the excluded partner lose a nearest choice.
        if best.is_some_and(|len| len < old.len()) {
            continue;
        }
        changed = true;
        writeln!(
            report,
            "before #{id} -> #{excluded} [{}..{}) | {} bytes",
            old.start,
            old.end,
            old.len()
        )?;
        let Some(len) = best else {
            writeln!(report, "  no candidate")?;
            continue;
        };
        let kind = if len == old.len() {
            "surviving tie"
        } else {
            "substitute"
        };
        for (j, y) in remaining {
            let Range { start, end } = span(y);
            if end - start == len {
                writeln!(
                    report,
                    "  {kind} #{id} -> #{j} [{start}..{end}) | {len} bytes (+{})",
                    len - old.len()
                )?;
            }
        }
    }
    if !changed {
        writeln!(report, "No nearest partners changed.")?;
    }
    Ok(())
}

fn mutual_pairs(
    report: &mut String,
    a: &[(usize, Range<usize>)],
    b: &[(usize, Range<usize>)],
) -> std::fmt::Result {
    let span = |x: &Range<usize>, y: &Range<usize>| x.start.min(y.start)..x.end.max(y.end);
    let mut left = vec![(usize::MAX, false); a.len()];
    let mut right = vec![(usize::MAX, false); b.len()];
    // Finish both sets of minima before deciding whether a choice is reciprocal.
    for ((_, x), (mx, _)) in a.iter().zip(&mut left) {
        for ((_, y), (my, _)) in b.iter().zip(&mut right) {
            let len = span(x, y).len();
            *mx = len.min(*mx);
            *my = len.min(*my);
        }
    }
    for ((i, x), (mx, paired_x)) in a.iter().zip(&mut left) {
        for ((j, y), (my, paired_y)) in b.iter().zip(&mut right) {
            let Range { start, end } = span(x, y);
            let len = end - start;
            match (len == *mx, len == *my) {
                (true, true) => {
                    *paired_x = true;
                    *paired_y = true;
                    write!(report, "mutual #{i} <-> #{j}")?;
                }
                (true, false) => write!(report, "one-way #{i} -> #{j}")?,
                (false, true) => write!(report, "one-way #{j} -> #{i}")?,
                (false, false) => continue,
            }
            writeln!(report, " [{start}..{end}) | {len} bytes")?;
        }
    }
    for ((id, _), (_, paired)) in a.iter().zip(left).chain(b.iter().zip(right)) {
        if !paired {
            writeln!(report, "no mutual partner #{id}")?;
        }
    }
    Ok(())
}

fn directed_spans(
    report: &mut String,
    from: &[(usize, Range<usize>)],
    to: &[(usize, Range<usize>)],
) -> std::fmt::Result {
    let span = |x: &Range<usize>, y: &Range<usize>| x.start.min(y.start)..x.end.max(y.end);
    let mut minima = Vec::new();
    for (id, x) in from {
        if let Some(len) = to.iter().map(|(_, y)| span(x, y).len()).min() {
            writeln!(report, "  nearest from #{id} | {len} bytes")?;
            minima.push((id, x, len));
        }
    }
    let Some(maximum) = minima.iter().map(|(_, _, len)| *len).max() else {
        return writeln!(report, "  unknown");
    };
    writeln!(report, "  maximum | {maximum} bytes")?;
    // Equal intervals can have different starting occurrences and partners.
    for (id, x, len) in minima {
        if len != maximum {
            continue;
        }
        for (partner, y) in to {
            let Range { start, end } = span(x, y);
            if end - start == len {
                writeln!(report, "    #{id} -> #{partner} [{start}..{end})")?;
            }
        }
    }
    Ok(())
}

fn shortest_spans(a: &[Range<usize>], b: &[Range<usize>]) -> BTreeSet<(usize, usize)> {
    let mut best = usize::MAX;
    let mut spans = BTreeSet::new();
    for x in a {
        for y in b {
            // Either reference can supply either end, including both ends for nesting.
            let start = x.start.min(y.start);
            let end = x.end.max(y.end);
            if end - start < best {
                best = end - start;
                spans.clear();
            }
            if end - start == best {
                spans.insert((start, end));
            }
        }
    }
    spans
}

#[test]
fn search_width_reuses_partners_and_includes_the_budget_boundary() {
    let a = [(3, 2..5), (8, 11..16)];
    let b = [(9, 18..20)];
    let mut report = String::new();
    search_width(&mut report, &a, &b, 9).unwrap();
    assert_eq!(
        report,
        concat!(
            "budget 9 bytes | partner reuse allowed\n",
            "A -> B | minimum 18 bytes\n",
            "  limiting #3 -> #9 [2..20) | 18 bytes\n",
            "  no partner within budget #3\n",
            "  nearest #8 -> #9 [11..20) | 9 bytes\n",
            "B -> A | minimum 9 bytes\n",
            "  limiting #9 -> #8 [11..20) | 9 bytes\n",
            "both directions | minimum 18 bytes | limited by A -> B\n",
        )
    );
    report.clear();
    search_width(&mut report, &b, &a, 18).unwrap();
    assert!(report.ends_with("both directions | minimum 18 bytes | limited by B -> A\n"));
    assert!(!report.contains("no partner"));
}

#[test]
fn search_width_keeps_tied_rows_and_reports_each_loss_once() {
    let a = [(0, 2..12), (2, 2..12)];
    let b = [(1, 3..5), (4, 8..11)];
    let mut report = String::new();
    search_width(&mut report, &a, &b, 9).unwrap();
    assert!(report.ends_with("both directions | minimum 10 bytes | limited by both\n"));
    assert_eq!(report.matches("  limiting ").count(), 8);
    assert_eq!(report.matches("  no partner").count(), 4);
    for (from, to) in [(&a, &b), (&b, &a)] {
        for (i, _) in from {
            assert!(report.contains(&format!("  no partner within budget #{i}\n")));
            for (j, _) in to {
                assert!(report.contains(&format!("  limiting #{i} -> #{j} [2..12) | 10 bytes\n")));
            }
        }
    }
}

#[test]
fn search_width_marks_nonlimiting_losses_and_skips_longer_choices() {
    let mut report = String::new();
    search_width(&mut report, &[(6, 1..4), (7, 8..10)], &[(8, 11..12)], 3).unwrap();
    assert!(
        report.contains("  nearest #7 -> #8 [8..12) | 4 bytes\n  no partner within budget #7\n")
    );
    assert!(!report.contains("#8 -> #6"));
    assert_eq!(report.matches("  no partner").count(), 3);
}

#[test]
fn exclusion_keeps_all_next_partners_only_for_affected_sources() {
    let from = [(1, 10..12), (2, 15..16)];
    let to = [(3, 6..8), (4, 9..10), (5, 14..16), (6, 30..31)];
    let mut report = String::new();
    exclusion_changes(&mut report, &from, &to, to[1].clone()).unwrap();
    assert_eq!(
        report,
        concat!(
            "before #1 -> #4 [9..12) | 3 bytes\n",
            "  substitute #1 -> #3 [6..12) | 6 bytes (+3)\n",
            "  substitute #1 -> #5 [10..16) | 6 bytes (+3)\n",
        )
    );
    report.clear();
    exclusion_changes(&mut report, &from, &to, to[3].clone()).unwrap();
    assert_eq!(report, "No nearest partners changed.\n");
}

#[test]
fn exclusion_preserves_surviving_ties_by_row_even_in_one_passage() {
    let from = [(7, 10..20)];
    let to = [(1, 11..12), (2, 13..14), (3, 15..16), (4, 19..21)];
    let mut report = String::new();
    exclusion_changes(&mut report, &from, &to, to[1].clone()).unwrap();
    assert_eq!(
        report,
        concat!(
            "before #7 -> #2 [10..20) | 10 bytes\n",
            "  surviving tie #7 -> #1 [10..20) | 10 bytes (+0)\n",
            "  surviving tie #7 -> #3 [10..20) | 10 bytes (+0)\n",
        )
    );
}

#[test]
fn exclusion_of_only_partner_leaves_each_source_without_a_distance() {
    let from = [(2, 1..4), (8, 10..11)];
    let to = [(6, 6..7)];
    let mut report = String::new();
    exclusion_changes(&mut report, &from, &to, to[0].clone()).unwrap();
    assert_eq!(
        report,
        concat!(
            "before #2 -> #6 [1..7) | 6 bytes\n  no candidate\n",
            "before #8 -> #6 [6..11) | 5 bytes\n  no candidate\n",
        )
    );
}

#[test]
fn mutual_classifies_both_directions_and_local_minima() {
    let a = [(1, 0..1), (3, 10..11), (6, 30..32)];
    let b = [(4, 12..13), (5, 28..29), (9, 44..45)];
    let mut report = String::new();
    mutual_pairs(&mut report, &a, &b).unwrap();
    assert_eq!(
        report,
        concat!(
            "one-way #1 -> #4 [0..13) | 13 bytes\n",
            "mutual #3 <-> #4 [10..13) | 3 bytes\n",
            "mutual #6 <-> #5 [28..32) | 4 bytes\n",
            "one-way #9 -> #6 [30..45) | 15 bytes\n",
            "no mutual partner #1\nno mutual partner #9\n",
        )
    );
}

#[test]
fn mutual_keeps_mixed_ties_and_distinct_rows_with_the_same_span() {
    let a = [(1, 10..11), (2, 15..16), (5, 30..40), (6, 30..40)];
    let b = [(3, 6..7), (4, 14..15), (7, 31..32), (8, 35..36)];
    let mut report = String::new();
    mutual_pairs(&mut report, &a, &b).unwrap();
    assert_eq!(
        report,
        concat!(
            "mutual #1 <-> #3 [6..11) | 5 bytes\n",
            "one-way #1 -> #4 [10..15) | 5 bytes\n",
            "mutual #2 <-> #4 [14..16) | 2 bytes\n",
            "mutual #5 <-> #7 [30..40) | 10 bytes\n",
            "mutual #5 <-> #8 [30..40) | 10 bytes\n",
            "mutual #6 <-> #7 [30..40) | 10 bytes\n",
            "mutual #6 <-> #8 [30..40) | 10 bytes\n",
        )
    );
}

#[test]
fn directed_takes_the_maximum_after_each_minimum_in_both_directions() {
    let a = [(2, 1..4), (7, 12..15)];
    let b = [(9, 17..21)];
    let mut report = String::new();
    directed_spans(&mut report, &a, &b).unwrap();
    assert_eq!(
        report,
        concat!(
            "  nearest from #2 | 20 bytes\n  nearest from #7 | 9 bytes\n",
            "  maximum | 20 bytes\n    #2 -> #9 [1..21)\n",
        )
    );
    report.clear();
    directed_spans(&mut report, &b, &a).unwrap();
    assert_eq!(
        report,
        "  nearest from #9 | 9 bytes\n  maximum | 9 bytes\n    #9 -> #7 [12..21)\n"
    );
}

#[test]
fn directed_preserves_tied_rows_and_nested_partners() {
    let a = [(1, 10..14), (3, 30..41), (4, 30..41)];
    let b = [(0, 3..5), (2, 17..21), (5, 32..35), (6, 35..36)];
    let mut report = String::new();
    directed_spans(&mut report, &a, &b).unwrap();
    assert_eq!(
        report,
        concat!(
            "  nearest from #1 | 11 bytes\n  nearest from #3 | 11 bytes\n",
            "  nearest from #4 | 11 bytes\n  maximum | 11 bytes\n",
            "    #1 -> #0 [3..14)\n    #1 -> #2 [10..21)\n",
            "    #3 -> #5 [30..41)\n    #3 -> #6 [30..41)\n",
            "    #4 -> #5 [30..41)\n    #4 -> #6 [30..41)\n",
        )
    );
}

#[test]
fn directed_empty_side_has_no_distance() {
    let site = [(1, 5..8)];
    let mut report = String::new();
    directed_spans(&mut report, &[], &site).unwrap();
    directed_spans(&mut report, &site, &[]).unwrap();
    assert_eq!(report, "  unknown\n  unknown\n");
}

#[test]
fn fixed_site_keeps_equal_minima_on_either_side() {
    let fixed = 10..14;
    let others = [3..5, 17..21, 22..23];
    assert_eq!(
        shortest_spans(std::slice::from_ref(&fixed), &others),
        BTreeSet::from([(3, 14), (10, 21)])
    );
}

#[test]
fn fixed_site_can_contain_or_be_inside_the_other_use() {
    let fixed = 10..14;
    let site = std::slice::from_ref(&fixed);
    let inside = shortest_spans(site, &[10..11, 12..14]);
    let outside = shortest_spans(site, &[8..15, 9..17]);
    assert_eq!(inside, BTreeSet::from([(10, 14)]));
    assert_eq!(outside, BTreeSet::from([(8, 15)]));
}

#[test]
fn shortest_keeps_ties_in_both_orders_and_discards_longer_pairs() {
    let a = [0..3, 10..12, 18..20];
    let b = [14..16, 30..32];
    let expected = BTreeSet::from([(10, 16), (14, 20)]);
    assert_eq!(shortest_spans(&a, &b), expected);
    assert_eq!(shortest_spans(&b, &a), expected);
}

#[test]
fn nested_references_share_one_complete_span() {
    let a = [5..20, 3..19];
    let b = [9..11, 15..18];
    assert_eq!(shortest_spans(&a, &b), BTreeSet::from([(5, 20)]));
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
