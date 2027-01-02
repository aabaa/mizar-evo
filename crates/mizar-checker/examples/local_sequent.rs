//! Follow binding sites in one locked, dependency-free Mizar package.

use mizar_checker::source_sequent::check_source_sequent;
use mizar_resolve::{imports::LockedWorkspace, resolved_ast::ModuleId};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, LineMap, LoadedToOriginalRangeKind, ModulePath,
    SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput, SourceRange, TextRange,
    ToolchainInfo, WorkspaceRoot, hash_text, normalize_source_path,
};
use std::{env, error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    enum Query<'a> {
        At(usize),
        Boundaries(usize, usize),
        Excerpt(usize, usize),
        Excerpts(usize, usize, usize, usize, &'a str, Vec<(usize, usize)>),
        Uses(&'a str, usize, usize),
        Switches(&'a str, usize, usize),
        Neighbors(usize, usize, usize),
        Ranges(usize, usize, usize),
        Selection(&'a str, &'a [String]),
    }

    let args = env::args().skip(1).collect::<Vec<_>>();
    let (root, query) = match args.as_slice() {
        [root] => (root, None),
        [root, flag, byte] if flag == "--binding-at" => (root, Some(Query::At(byte.parse()?))),
        [root, flag, start, end] if flag == "--binding-boundaries" => {
            (root, Some(Query::Boundaries(start.parse()?, end.parse()?)))
        }
        [root, flag, start, end] if flag == "--binding-excerpt" => {
            (root, Some(Query::Excerpt(start.parse()?, end.parse()?)))
        }
        [root, flag, a, b, c, d, pairs @ ..]
            if match flag.as_str() {
                "--binding-budgets" => !pairs.is_empty(),
                "--binding-excerpts"
                | "--binding-appendix"
                | "--binding-distribution"
                | "--binding-sequential" => pairs.is_empty(),
                _ => false,
            } =>
        {
            let mut budgets = Vec::new();
            for pair in pairs {
                let (initial, follow_up) =
                    pair.split_once('/').ok_or("expected INITIAL/FOLLOWUP")?;
                budgets.push((initial.parse()?, follow_up.parse()?));
            }
            (
                root,
                Some(Query::Excerpts(
                    a.parse()?,
                    b.parse()?,
                    c.parse()?,
                    d.parse()?,
                    flag,
                    budgets,
                )),
            )
        }
        [root, flag, name, start, end] if flag == "--binding-uses" => {
            (root, Some(Query::Uses(name, start.parse()?, end.parse()?)))
        }
        [root, flag, name, start, end] if flag == "--binding-switches" => (
            root,
            Some(Query::Switches(name, start.parse()?, end.parse()?)),
        ),
        [root, flag, byte, start, end] if flag == "--binding-neighbors" => {
            let query = Query::Neighbors(byte.parse()?, start.parse()?, end.parse()?);
            (root, Some(query))
        }
        [root, flag, byte, start, end] if flag == "--binding-ranges" => {
            let query = Query::Ranges(byte.parse()?, start.parse()?, end.parse()?);
            (root, Some(query))
        }
        [root, flag, selected, candidates @ ..] if flag == "--binding-selection" => {
            (root, Some(Query::Selection(selected, candidates)))
        }
        _ => {
            return Err("usage: local_sequent PACKAGE_DIRECTORY \
                        [--binding-at BYTE | --binding-boundaries START END | \
                        --binding-excerpt START END | --binding-excerpts START1 END1 START2 END2 | \
                        --binding-appendix START1 END1 START2 END2 | \
                        --binding-distribution START1 END1 START2 END2 | \
                        --binding-sequential START1 END1 START2 END2 | \
                        --binding-budgets START1 END1 START2 END2 INITIAL/FOLLOWUP ... | \
                        --binding-uses NAME START END | --binding-neighbors BYTE START END | \
                        --binding-ranges BYTE START END | --binding-switches NAME START END | \
                        --binding-selection BYTE[,BYTE...] [BYTE|START..END ...]]"
                .into());
        }
    };
    let workspace = WorkspaceRoot::new(root);
    let locked = LockedWorkspace::read(&workspace, None).map_err(|e| format!("workspace: {e}"))?;
    let mut members = locked.members();
    let (Some((key, package, inputs)), None) = (members.next(), members.next()) else {
        return Err("expected one workspace member".into());
    };
    let [file] = package.files.as_slice() else {
        return Err("expected one .miz source".into());
    };
    let path = package.root.join(&file.normalized_path);
    let raw = fs::read_to_string(&path)?;
    let display = path
        .strip_prefix(env::current_dir()?)
        .unwrap_or(&path)
        .display();
    if query.is_none() {
        println!("{display} (source inspection only, no proof checked)\n{raw}");
    }

    let module = Path::new(&file.source_relative_path).with_extension("");
    let input = SourceInput {
        package_id: package.package_id.clone(),
        module_path: ModulePath::new(module.to_str().ok_or("invalid module")?.replace('/', ".")),
        edition: package.edition.clone(),
        normalized_path: normalize_source_path(&package.root, &path)?,
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let entry = ModuleId::new(input.package_id.clone(), input.module_path.clone());
    let ids = InMemorySessionIdAllocator::new();
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, sources) = registry.load_snapshot(
        ids.next_request_id()?,
        (
            workspace,
            vec![],
            hash_text(&fs::read_to_string(Path::new(root).join("Cargo.lock"))?),
            ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
            inputs,
        ),
        vec![(DiskSourceLoader::new(&package.root), input)],
    )?;
    let graph = locked
        .load_local(key, &entry, sources[0].0.source_hash, snapshot.id, &ids)
        .map_err(|e| format!("Frontend/Resolve: {e}"))?;
    let (arena, symbols) = graph.source(&entry).ok_or("missing resolved source")?;
    let source = arena.source_context().ok_or("missing Frontend context")?;
    let original = graph
        .source_comments(&entry)
        .map_or(source.source_text.as_ref(), |w| w.original_text());
    if original != raw {
        return Err("source changed during intake".into());
    }
    if query.is_none() {
        println!(
            "Frontend/Resolve: {} nodes, {} symbols",
            arena.arena().len(),
            symbols.symbols().iter().count()
        );
    }
    let checked =
        check_source_sequent(arena, symbols).map_err(|e| format!("check_source_sequent: {e}"))?;

    if let Some(query) = query {
        let project = |range: SourceRange| {
            if range.source_id != source.source_id
                || source.source_text.get(range.start..range.end).is_none()
            {
                return Err("invalid checked source range".to_owned());
            }
            let loaded = TextRange::new(range.start, range.end);
            let span = match &source.loading_map {
                Some(map) => {
                    let mapped = map
                        .original_range_for_loaded(range.source_id, loaded)
                        .map_err(|e| format!("source range: {e:?}"))?;
                    if mapped.kind != LoadedToOriginalRangeKind::Exact {
                        return Err("degraded original range".to_owned());
                    }
                    mapped.original
                }
                None if source.source_text.as_ref() == original => loaded,
                None => return Err("missing loading map".to_owned()),
            };
            if original.get(span.start..span.end).is_none() {
                return Err("invalid original range".to_owned());
            }
            Ok(span)
        };
        let span = |r: &TextRange| format!("[{}, {})", r.start, r.end);
        let mut sites = Vec::new();
        let mut guards = Vec::new();
        let ranges = matches!(query, Query::Ranges(..));
        if ranges
            || matches!(
                query,
                Query::Selection(..)
                    | Query::Neighbors(..)
                    | Query::Switches(..)
                    | Query::Excerpt(..)
                    | Query::Excerpts(..)
            )
        {
            for (id, name, _, binder) in checked.bindings() {
                let origin = project(binder)?;
                sites.push((origin, id, name, "declaration", origin));
                for (_, range, binding) in checked.terms() {
                    if binding != id {
                        continue;
                    }
                    if range == binder {
                        guards.push((id, name, origin));
                    } else {
                        sites.push((project(range)?, id, name, "written use", origin));
                    }
                }
            }
            sites.sort_by_key(|(r, ..)| (r.start, r.end));
        }
        if let Query::Switches(_, start, end)
        | Query::Excerpt(start, end)
        | Query::Excerpts(start, end, ..) = query
        {
            let invalid = |a, b| b <= a || original.get(a..b).is_none();
            if invalid(start, end)
                || matches!(query, Query::Excerpts(_, _, c, d, ..) if invalid(c, d))
            {
                return Err("expected a nonempty original UTF-8 range".into());
            }
            if matches!(query, Query::Excerpts(_, _, c, d, ..) if start < d && c < end) {
                return Err("expected disjoint original excerpts".into());
            }
            let count = checked.bindings().count();
            if checked.terms().any(|(_, _, id)| id >= count) {
                return Err("missing declaration for recorded term".into());
            }
            if let Query::Switches(name, ..) = query {
                sites.retain(|&(_, _, spelling, ..)| spelling == name);
            }
            if sites
                .iter()
                .any(|&(r, _, name, ..)| r.start == r.end || &original[r.start..r.end] != name)
            {
                return Err("missing exact spelling at recorded site".into());
            }
            if sites.windows(2).any(|pair| pair[0].0.end > pair[1].0.start) {
                if matches!(query, Query::Switches(..)) {
                    return Err("ambiguous overlapping sites for this spelling".into());
                }
                return Err("ambiguous overlapping binding sites".into());
            }
        }
        let (byte, end, spelling) = match query {
            Query::At(byte) => (byte, None, None),
            Query::Boundaries(start, end) => (start, Some(end), None),
            Query::Uses(name, start, end) => (start, Some(end), Some(name)),
            Query::Excerpts(a, b, c, d, flag, budgets) => {
                let appendix = flag == "--binding-appendix";
                let distribution = flag == "--binding-distribution";
                println!(
                    "{display} first [{a}, {b}) second [{c}, {d}) (exact original bytes, no proof checked)"
                );
                let excerpts = [(a, b), (c, d)];
                let side = |r: TextRange| {
                    excerpts
                        .iter()
                        .position(|&(start, end)| start <= r.start && r.end <= end)
                };
                let mut required = vec![[false; 2]; checked.bindings().count()];
                for &(r, id, name, role, origin) in &sites {
                    if role != "written use" {
                        continue;
                    }
                    if let Some(i) = side(r) {
                        required[id][i] = true;
                        let label = ["first", "second"][i];
                        if !appendix {
                            println!("{label} written use {} -> #{id} {name}", span(&r));
                        } else if side(origin).is_none() {
                            println!("{label} written use {} -> appendix #{id}", span(&r));
                        }
                    } else if !appendix
                        && excerpts
                            .iter()
                            .any(|&(start, end)| start < r.end && r.start < end)
                    {
                        println!("excluded partial #{id} {name} written use {}", span(&r));
                    }
                }
                if flag == "--binding-sequential" || flag == "--binding-budgets" {
                    let orders = [(0, 1, "first then second"), (1, 0, "second then first")];
                    let costs = orders.map(|(prior, later, order)| {
                        println!("{order}");
                        let (mut initial, mut additional) = (0, 0);
                        for i in [prior, later] {
                            for &(r, id, _, role, _) in &sites {
                                if role != "declaration" || !required[id][i] || side(r) == Some(i) {
                                    continue;
                                }
                                let raw = &original[r.start..r.end];
                                let action = if i == prior {
                                    initial += raw.len();
                                    "initial"
                                } else if side(r) == Some(prior) {
                                    "reuse prior body"
                                } else if required[id][prior] {
                                    "reuse prior appendix"
                                } else {
                                    additional += raw.len();
                                    "additional"
                                };
                                println!("{action} #{id} {} {raw}", span(&r));
                            }
                        }
                        println!(
                            "initial {initial} bytes, additional {additional} bytes, total {} bytes",
                            initial + additional
                        );
                        (order, initial, additional)
                    });
                    for (initial_limit, follow_up_limit) in budgets {
                        println!("appendix budgets {initial_limit}/{follow_up_limit} bytes");
                        let mut feasible = Vec::new();
                        for (order, initial, additional) in costs {
                            let initial_gap = initial.saturating_sub(initial_limit);
                            let follow_up_gap = additional.saturating_sub(follow_up_limit);
                            let status = if initial_gap == 0 && follow_up_gap == 0 {
                                feasible.push((order, initial + additional));
                                "feasible"
                            } else {
                                "infeasible"
                            };
                            println!(
                                "{order} {status}, initial deficit {initial_gap}, follow-up deficit {follow_up_gap}"
                            );
                        }
                        if let Some(minimum) = feasible.iter().map(|&(_, total)| total).min() {
                            for (order, total) in feasible {
                                if total == minimum {
                                    println!("minimum total {total} bytes ({order})");
                                }
                            }
                        } else {
                            println!("no feasible order");
                        }
                    }
                    return Ok(());
                }
                let (mut included, mut missing) = (0, 0);
                let mut copies = [0usize; 2];
                let mut bytes = [0; 2];
                let (mut common_bytes, mut duplicate_bytes) = (0, 0);
                for (r, id, name, role, _) in sites {
                    if role != "declaration" {
                        continue;
                    }
                    let need = match required[id] {
                        [true, true] => "shared",
                        [true, false] => "first only",
                        [false, true] => "second only",
                        [false, false] => continue,
                    };
                    let supplied = side(r);
                    let coverage = if let Some(i) = supplied {
                        included += 1;
                        ["included in first", "included in second"][i]
                    } else {
                        missing += 1;
                        if distribution {
                            "common appendix"
                        } else {
                            "missing from both, add"
                        }
                    };
                    if distribution {
                        let raw = &original[r.start..r.end];
                        let [first, second] = [0, 1].map(|i| {
                            if required[id][i] && supplied != Some(i) {
                                copies[i] += 1;
                                bytes[i] += raw.len();
                                raw.len()
                            } else {
                                0
                            }
                        });
                        let common = if supplied.is_none() { raw.len() } else { 0 };
                        // Only an ID missing on both requesting sides duplicates an addition.
                        let duplicate = first.min(second);
                        common_bytes += common;
                        duplicate_bytes += duplicate;
                        println!(
                            "#{id} {} {raw} ({need}, {coverage}) | first {first}, second {second}, common {common}, duplicate {duplicate}, saved {}",
                            span(&r),
                            first + second - common
                        );
                    } else if !appendix {
                        println!("{need} #{id} {name} declaration {coverage} {}", span(&r));
                    } else if supplied.is_none() {
                        println!("appendix #{id} {} {}", span(&r), &original[r.start..r.end]);
                    }
                }
                if distribution {
                    let total = bytes[0] + bytes[1];
                    println!(
                        "first missing {} declarations ({} bytes), second missing {} ({} bytes)",
                        copies[0], bytes[0], copies[1], bytes[1]
                    );
                    println!(
                        "separate {} copies ({total} bytes), common appendix {missing} ({common_bytes} bytes), {duplicate_bytes} duplicate bytes, {} bytes saved",
                        copies[0] + copies[1],
                        total - common_bytes
                    );
                    return Ok(());
                }
                let action = if appendix { "in appendix" } else { "to add" };
                println!(
                    "{} required declarations, {included} included, {missing} {action}",
                    included + missing
                );
                return Ok(());
            }
            Query::Excerpt(start, end) => {
                println!("{display} [{start}, {end}) (exact original bytes, no proof checked)");
                let inside = |r: TextRange| start <= r.start && r.end <= end;
                let mut required = vec![false; checked.bindings().count()];
                let (mut left, mut right) = (start, end);
                for &(r, id, name, role, origin) in &sites {
                    if role != "written use" || r.end <= start || end <= r.start {
                        continue;
                    }
                    if !inside(r) {
                        println!("excluded partial #{id} {name} written use {}", span(&r));
                        continue;
                    }
                    let side = if inside(origin) { "inside" } else { "outside" };
                    println!(
                        "written use {} -> #{id} {name} declaration {} {side}",
                        span(&r),
                        span(&origin)
                    );
                    required[id] = true;
                    left = left.min(origin.start);
                    right = right.max(origin.end);
                }
                if !required.contains(&true) {
                    println!("no complete written uses in excerpt");
                }
                println!("minimal extension [{left}, {right})");
                // Newly covered uses do not create requirements for the original excerpt.
                for (r, id, name, role, _) in sites {
                    if left <= r.start && r.end <= right && !inside(r) {
                        let kind = if required[id] { "required" } else { "other" };
                        println!("added {role} {} of {kind} binding #{id} {name}", span(&r));
                    }
                }
                return Ok(());
            }
            Query::Switches(name, start, end) => {
                println!("{display} [{start}, {end}) (exact original bytes, no proof checked)");
                let mut previous: Option<usize> = None;
                let mut switched = false;
                for (i, &(r, id, _, role, origin)) in sites.iter().enumerate() {
                    if r.end <= start || end <= r.start {
                        continue;
                    }
                    if r.start < start || end < r.end {
                        println!("excluded partial #{id} {name} {role} {}", span(&r));
                        previous = None;
                        continue;
                    }
                    if role != "written use" {
                        continue;
                    }
                    println!(
                        "written use {} -> #{id} {name} declared at {}",
                        span(&r),
                        span(&origin)
                    );
                    // Advance even on the same ID so the next pair is consecutive.
                    let Some(j) = previous.replace(i) else {
                        continue;
                    };
                    let (left, from, ..) = sites[j];
                    if from == id {
                        continue;
                    }
                    switched = true;
                    println!("switch #{from} {} -> #{id} {}", span(&left), span(&r));
                    for (between, binding, ..) in &sites[j + 1..i] {
                        println!(
                            "  intervening declaration #{binding} {name} {}",
                            span(between)
                        );
                    }
                }
                for (id, spelling, r) in guards {
                    if spelling == name && r.start < end && start < r.end {
                        println!("excluded guard #{id} {name} {}", span(&r));
                    }
                }
                if !switched {
                    println!("no recorded binding switch for {name} in selection");
                }
                return Ok(());
            }
            Query::Neighbors(byte, start, end) | Query::Ranges(byte, start, end) => {
                if byte >= original.len() || !original.is_char_boundary(byte) {
                    return Err("expected a UTF-8 character start in the original file".into());
                }
                if end <= start || original.get(start..end).is_none() {
                    return Err("expected a nonempty original UTF-8 edit range".into());
                }
                let contains = |r: TextRange| (r.start..r.end).contains(&byte);
                let mut hits = sites.iter().filter(|(r, ..)| contains(*r));
                let Some(&(site, selected, name, role, origin)) = hits.next() else {
                    return Err("no recorded site at selection".into());
                };
                if hits.next().is_some() {
                    return Err("ambiguous binding selection".into());
                }
                sites.retain(|&(_, _, spelling, ..)| spelling == name);
                if !ranges && sites.windows(2).any(|pair| pair[0].0.end > pair[1].0.start) {
                    return Err("ambiguous overlapping sites for this spelling".into());
                }
                println!(
                    "{display} edit [{start}, {end}) (exact original bytes, no proof checked)"
                );
                println!(
                    "byte {byte} selects #{selected} {name} {role} {} declared at {}",
                    span(&site),
                    span(&origin)
                );
                for (r, id, _, role, _) in &sites {
                    if r.start < end && start < r.end && (r.start < start || end < r.end) {
                        println!("excluded partial #{id} {name} {role} {}", span(r));
                    }
                }
                for (id, spelling, r) in guards {
                    if spelling == name && (!ranges || (r.start < end && start < r.end)) {
                        println!("excluded guard #{id} {name} {}", span(&r));
                    }
                }
                if ranges {
                    let mut intervals = Vec::new();
                    let mut left = start;
                    let mut uses = Vec::new();
                    let mut furthest = 0;
                    for (i, &(r, id, _, role, _)) in sites.iter().enumerate() {
                        // A containing site can overlap several later candidates.
                        let overlaps = r.start < furthest
                            || sites
                                .get(i + 1)
                                .is_some_and(|(next, ..)| next.start < r.end);
                        furthest = furthest.max(r.end);
                        if r.end <= start || end <= r.start {
                            continue;
                        }
                        let whole = start <= r.start && r.end <= end;
                        if overlaps {
                            println!("overlapping candidate #{id} {name} {role} {}", span(&r));
                        }
                        if id != selected {
                            if whole && !overlaps {
                                println!("excluded #{id} {name} {role} {}", span(&r));
                            }
                            // Even a partial or overlapping foreign site cuts the interval.
                            if !uses.is_empty() {
                                intervals.push((left, r.start, std::mem::take(&mut uses)));
                            }
                            left = left.max(r.end);
                        } else if whole && !overlaps && role == "written use" {
                            uses.push(span(&r));
                        }
                    }
                    if !uses.is_empty() {
                        intervals.push((left, end, uses));
                    }
                    if intervals.is_empty() {
                        println!("no complete unambiguous written use of #{selected} {name}");
                    }
                    for (left, right, uses) in intervals {
                        println!(
                            "maximal [{left}, {right}) -> #{selected} {name} written uses {}",
                            uses.join(", ")
                        );
                    }
                    return Ok(());
                }
                for (side, before) in [("before", true), ("after", false)] {
                    let nearest = |by_id: bool| {
                        let mut pool = sites.iter().filter(|(_, id, ..)| !by_id || *id == selected);
                        if before {
                            pool.rfind(|(r, ..)| r.end <= start)
                        } else {
                            pool.find(|(r, ..)| end <= r.start)
                        }
                    };
                    let binding = nearest(true);
                    let spelling = nearest(false);
                    for (kind, neighbor) in [("same ID", binding), ("same spelling", spelling)] {
                        if let Some((r, id, _, role, declaration)) = neighbor {
                            println!(
                                "{side} {kind} -> #{id} {name} {role} {} declared at {}",
                                span(r),
                                span(declaration)
                            );
                        } else {
                            println!("{side} {kind} -> none");
                        }
                    }
                    if binding != spelling {
                        println!("{side} differs (spelling crosses to another binding)");
                    }
                }
                return Ok(());
            }
            Query::Selection(start, candidates) => {
                let mut selected = Vec::new();
                let mut proposed = vec![false; sites.len()];
                let mut separate = Vec::new();
                let anchors = start.split(',').map(|s| (true, s));
                let inputs = candidates.iter().map(|s| (false, s.as_str()));
                for (anchor, input) in anchors.chain(inputs) {
                    let kind = if anchor { "selection" } else { "candidate" };
                    let (first, last) = match input.split_once("..") {
                        Some((a, b)) if !anchor => (a.parse()?, Some(b.parse::<usize>()?)),
                        _ => (input.parse::<usize>()?, None),
                    };
                    if first >= original.len()
                        || !original.is_char_boundary(first)
                        || last.is_some_and(|b| b <= first || !original.is_char_boundary(b))
                    {
                        return Err(format!("invalid original UTF-8 {kind} {input}").into());
                    }
                    let hits = sites
                        .iter()
                        .enumerate()
                        .filter(|(_, (r, ..))| {
                            first < r.end && last.map_or(r.start <= first, |b| r.start < b)
                        })
                        .collect::<Vec<_>>();
                    match hits.as_slice() {
                        [] => separate.push(format!("{kind} {input} has no recorded site")),
                        [(_, (_, id, ..))] if anchor => selected.push((first, *id)),
                        [(i, (r, ..))] if last.is_none_or(|b| *r == TextRange::new(first, b)) => {
                            proposed[*i] = true;
                        }
                        _ => {
                            let reason = if hits.len() > 1 {
                                "ambiguous"
                            } else {
                                "partial"
                            };
                            for (_, (r, id, name, role, _)) in hits {
                                separate.push(format!(
                                    "{reason} {kind} {input} overlaps #{id} {name} {role} {}",
                                    span(r)
                                ));
                            }
                        }
                    }
                }
                println!("{display} (exact original bytes, no proof checked)");
                for row in separate {
                    println!("{row}");
                }
                for (byte, binding) in selected {
                    println!("selection at {byte} for binding #{binding}");
                    for ((r, id, name, role, _), &included) in sites.iter().zip(&proposed) {
                        let status = match (*id == binding, included) {
                            (true, true) => "included",
                            (true, false) => "missing",
                            (false, true) => "mixed",
                            (false, false) => continue,
                        };
                        println!("  {status} #{id} {name} {role} {}", span(r));
                    }
                    for (id, _, r) in &guards {
                        if *id == binding {
                            println!("  excluded guard #{id} {}", span(r));
                        }
                    }
                }
                return Ok(());
            }
        };
        if byte >= original.len() || !original.is_char_boundary(byte) {
            return Err("expected a UTF-8 character start in the original file".into());
        }
        if let Some(end) = end {
            if end <= byte || original.get(byte..end).is_none() {
                return Err("expected a nonempty original UTF-8 range".into());
            }
            let inside = |r: TextRange| byte <= r.start && r.end <= end;
            let outside = |r: TextRange| r.end <= byte || end <= r.start;
            let prefix = if spelling.is_some() { "excluded " } else { "" };
            let mut groups = Vec::new();
            let mut partial = Vec::new();
            let mut guards = Vec::new();
            for (id, name, _, binder) in checked.bindings() {
                if spelling.is_some_and(|wanted| wanted != name) {
                    continue;
                }
                let origin = project(binder)?;
                let label = format!("#{id} {name} declared at {}", span(&origin));
                if spelling.is_none() && !inside(origin) && !outside(origin) {
                    partial.push(format!(
                        "partial declaration #{id} {name} at {}",
                        span(&origin)
                    ));
                }
                let include_inside = spelling.is_some() || outside(origin);
                let include_outside = spelling.is_none() && inside(origin);
                let mut uses = Vec::new();
                for (_, range, binding) in checked.terms() {
                    if binding != id {
                        continue;
                    }
                    if range == binder {
                        if !outside(origin) {
                            guards.push(format!("{prefix}guard for {label}"));
                        }
                        continue;
                    }
                    let site = project(range)?;
                    if !inside(site) && !outside(site) {
                        partial.push(format!(
                            "{prefix}partial written use {} of {label}",
                            span(&site)
                        ));
                    } else if (include_inside && inside(site)) || (include_outside && outside(site))
                    {
                        uses.push(site);
                    }
                }
                if !uses.is_empty() {
                    let (kind, side) = if spelling.is_some() {
                        uses.sort_by_key(|r| (r.start, r.end));
                        ("selected", "inside")
                    } else if inside(origin) {
                        ("internal", "outside")
                    } else {
                        ("external", "inside")
                    };
                    groups.push(format!(
                        "{kind} binding {label}\n  {side} written uses {}",
                        uses.iter().map(span).collect::<Vec<_>>().join(", ")
                    ));
                }
            }
            println!("{display} [{byte}, {end}) (exact original bytes, no proof checked)");
            if groups.is_empty() {
                if let Some(name) = spelling {
                    println!("no recorded written uses of {name} in selection");
                } else {
                    println!("no recorded written uses cross the boundary");
                }
            }
            for row in groups.iter().chain(&partial).chain(&guards) {
                println!("{row}");
            }
            return Ok(());
        }
        let contains = |span: TextRange| (span.start..span.end).contains(&byte);
        let mut hits = Vec::new();
        let mut uses = Vec::new();
        for (id, name, _, binder) in checked.bindings() {
            let origin = project(binder)?;
            if contains(origin) {
                hits.push((id, name, origin, origin));
            }
            for (_, range, binding) in checked.terms() {
                if binding != id || range == binder {
                    continue;
                }
                let site = project(range)?;
                if contains(site) {
                    hits.push((id, name, origin, site));
                } else {
                    uses.push((id, site));
                }
            }
        }
        println!("{display} byte {byte} (exact original bytes, no proof checked)");
        match hits.as_slice() {
            [] => println!("no recorded binding or term here"),
            [(id, name, origin, site)] => {
                println!(
                    "{} -> binding #{id} {name} declared at {}",
                    span(site),
                    span(origin)
                );
                for (_, range) in uses.iter().filter(|(binding, _)| binding == id) {
                    println!("other written use {}", span(range));
                }
            }
            _ => {
                for (id, name, _, site) in &hits {
                    println!("candidate #{id} {name} at {}", span(site));
                }
            }
        }
        return Ok(());
    }

    let lines = LineMap::new(source.source_id, original);
    let location = |range: SourceRange| -> Result<String, String> {
        let start = match &source.loading_map {
            Some(map) => map
                .original_offset_for_loaded(range.source_id, range.start)
                .map_err(|e| format!("source offset: {e:?}"))?,
            None => range.start,
        };
        let pos = lines
            .line_column_for_source(range.source_id, start)
            .map_err(|e| format!("source position: {e:?}"))?;
        Ok(format!("{}:{}", pos.line, pos.column))
    };
    println!("check_source_sequent returned SourceSequentCheck");
    let (predicate, theorem) = checked.symbols();
    let (definition, statement) = checked.ranges();
    println!(
        "{display}:{}  predicate {}",
        location(definition)?,
        predicate.fqn().as_str()
    );
    println!(
        "{display}:{}  theorem {}",
        location(statement)?,
        theorem.fqn().as_str()
    );
    if let Some(site) = checked.citation() {
        println!(
            "{display}:{}  cites {}",
            location(site)?,
            predicate.fqn().as_str()
        );
    }
    for (id, name, _, binder) in checked.bindings() {
        // Guard terms share the binder's range. Show only written uses.
        let uses = checked
            .terms()
            .filter(|&(_, range, binding)| binding == id && range != binder)
            .map(|(_, range, _)| location(range))
            .collect::<Result<Vec<_>, _>>()?;
        println!(
            "{display}:{}  {name} used at {}",
            location(binder)?,
            uses.join(", ")
        );
    }
    Ok(())
}
