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
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (root, query) = match args.as_slice() {
        [root] => (root, None),
        [root, flag, byte] if flag == "--binding-at" => {
            (root, Some((byte.parse::<usize>()?, None, None)))
        }
        [root, flag, start, end] if flag == "--binding-boundaries" => (
            root,
            Some((start.parse()?, Some(end.parse::<usize>()?), None)),
        ),
        [root, flag, start, end, other, limit] if flag == "--binding-between" => {
            let second = (other.parse::<usize>()?, limit.parse::<usize>()?);
            (
                root,
                Some((start.parse()?, Some(end.parse()?), Some(second))),
            )
        }
        _ => {
            return Err("usage: local_sequent PACKAGE_DIRECTORY \
                        [--binding-at BYTE | --binding-boundaries START END | \
                        --binding-between START END START END]"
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

    if let Some((byte, end, second)) = query {
        if byte >= original.len() || !original.is_char_boundary(byte) {
            return Err("expected a UTF-8 character start in the original file".into());
        }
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
        if let Some(end) = end {
            for (start, stop) in std::iter::once((byte, end)).chain(second) {
                if stop <= start || original.get(start..stop).is_none() {
                    return Err("expected a nonempty original UTF-8 range".into());
                }
            }
            if second.is_some_and(|(start, stop)| start < end && byte < stop) {
                return Err("expected disjoint original ranges".into());
            }
            let first = |r: TextRange| byte <= r.start && r.end <= end;
            let inside = |r: TextRange| {
                first(r) || second.is_some_and(|(start, stop)| start <= r.start && r.end <= stop)
            };
            let outside = |r: TextRange| {
                (r.end <= byte || end <= r.start)
                    && second.is_none_or(|(start, stop)| r.end <= start || stop <= r.start)
            };
            let mut groups = Vec::new();
            let mut partial = Vec::new();
            let mut guards = Vec::new();
            for (id, name, _, binder) in checked.bindings() {
                let origin = project(binder)?;
                let label = format!("#{id} {name} declared at {}", span(&origin));
                if !inside(origin) && !outside(origin) {
                    partial.push(format!(
                        "partial declaration #{id} {name} at {}",
                        span(&origin)
                    ));
                }
                let mut uses = Vec::new();
                let mut remaining = Vec::new();
                for (_, range, binding) in checked.terms() {
                    if binding != id {
                        continue;
                    }
                    if range == binder {
                        if !outside(origin) {
                            guards.push(format!("guard for {label}"));
                        }
                        continue;
                    }
                    let site = project(range)?;
                    if !inside(site) && !outside(site) {
                        partial.push(format!("partial written use {} of {label}", span(&site)));
                    } else if second.is_some() {
                        if inside(origin) && inside(site) && first(origin) != first(site) {
                            uses.push(span(&site));
                        } else if inside(origin) && outside(site) {
                            remaining.push(span(&site));
                        }
                    } else if (outside(origin) && inside(site)) || (inside(origin) && outside(site))
                    {
                        uses.push(span(&site));
                    }
                }
                if uses.is_empty() {
                    continue;
                }
                if second.is_some() {
                    let (from, to) = if first(origin) { (1, 2) } else { (2, 1) };
                    let outside_uses = if remaining.is_empty() {
                        "none".to_owned()
                    } else {
                        remaining.join(", ")
                    };
                    groups.push(format!(
                        "selection {from} binding {label}\n  selection {to} written uses {}\n  \
                         written uses outside both {outside_uses}",
                        uses.join(", ")
                    ));
                } else {
                    let (kind, side) = if inside(origin) {
                        ("internal", "outside")
                    } else {
                        ("external", "inside")
                    };
                    groups.push(format!(
                        "{kind} binding {label}\n  {side} written uses {}",
                        uses.join(", ")
                    ));
                }
            }
            let other = second.map_or_else(String::new, |(a, b)| format!(" and [{a}, {b})"));
            println!("{display} [{byte}, {end}){other} (exact original bytes, no proof checked)");
            if groups.is_empty() {
                if second.is_some() {
                    println!("no recorded written uses link the two selections");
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
