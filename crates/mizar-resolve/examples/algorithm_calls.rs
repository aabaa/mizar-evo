//! Run `cargo run --frozen -p mizar-resolve --example algorithm_calls -- ROOT [BYTE | --at BYTE...]`.
//! Use a locked workspace with one dependency-free member and one .miz file.
//! Omit BYTE to list callers, or give a zero-based original UTF-8 byte offset
//! inside one declaration. Use ROOT --at BYTE... to find all enclosing calls
//! per offset, with one-based actuals in written order. Ranges are half-open.
//! A degraded application or selected part yields only a candidate.
//! Unresolved sites imply no target, recursion, executability or contract result.

use mizar_resolve::{
    env::SymbolKind, imports::LockedWorkspace, resolved_ast::ModuleId,
    symbols::source_algorithm_call_navigation,
};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, LoadedToOriginalRange, LoadedToOriginalRangeKind,
    ModulePath, SessionIdAllocator, SnapshotRegistry, SourceAnchor, SourceInput, SourceOriginInput,
    TextRange, ToolchainInfo, WorkspaceRoot, hash_text, normalize_source_path,
};
use std::{env, error::Error, fs, path::Path};

fn span(range: &LoadedToOriginalRange) -> String {
    let TextRange { start, end } = range.original;
    format!("{start}..{end} ({:?})", range.kind)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (root, byte, positions) = match args.as_slice() {
        [root] => (root, None, vec![]),
        [root, byte] if byte != "--at" => (root, Some(byte.parse::<usize>()?), vec![]),
        [root, flag, bytes @ ..] if flag == "--at" && !bytes.is_empty() => (
            root,
            None,
            bytes
                .iter()
                .map(|b| b.parse::<usize>())
                .collect::<Result<Vec<_>, _>>()?,
        ),
        _ => return Err("usage: algorithm_calls ROOT [BYTE | --at BYTE...]".into()),
    };
    let workspace = WorkspaceRoot::new(root);
    let locked = LockedWorkspace::read(&workspace, None)?;
    let mut members = locked.members();
    let (Some((key, package, inputs)), None) = (members.next(), members.next()) else {
        return Err("expected one workspace member".into());
    };
    let [file] = package.files.as_slice() else {
        return Err("expected one .miz source".into());
    };
    let path = package.root.join(&file.normalized_path);
    let module = file
        .source_relative_path
        .strip_suffix(".miz")
        .ok_or("invalid module")?;
    let input = SourceInput {
        package_id: package.package_id.clone(),
        module_path: ModulePath::new(module.replace('/', ".")),
        normalized_path: normalize_source_path(&package.root, &path)?,
        edition: package.edition.clone(),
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
    let graph = locked.load_local(key, &entry, sources[0].0.source_hash, snapshot.id, &ids)?;
    let (arena, symbols) = graph.source(&entry).ok_or("missing local source")?;
    let source = arena.source_context().ok_or("missing source context")?;
    let calls = source_algorithm_call_navigation(arena, symbols)?;
    let original = graph
        .source_comments(&entry)
        .map_or(source.source_text.as_ref(), |witness| {
            witness.original_text()
        });
    if fs::read(&path)? != original.as_bytes() {
        return Err("source changed during inspection".into());
    }
    if !positions.is_empty() {
        println!("{} (original UTF-8 bytes, end exclusive)", path.display());
        for position in positions {
            println!("byte {position}");
            let contains = |range: &LoadedToOriginalRange| {
                (range.original.start..range.original.end).contains(&position)
            };
            for (caller, region, application, callee, args, state) in &calls {
                if !contains(application) {
                    continue;
                }
                let (role, precision) = if contains(callee) {
                    (format!("callee {}", span(callee)), callee.kind)
                } else if let Some(i) = args.iter().position(contains) {
                    (format!("actual {} {}", i + 1, span(&args[i])), args[i].kind)
                } else {
                    ("other".to_owned(), application.kind)
                };
                let confidence = if application.kind == LoadedToOriginalRangeKind::Exact
                    && precision == LoadedToOriginalRangeKind::Exact
                {
                    "match"
                } else {
                    "candidate"
                };
                println!(
                    "  {confidence} {} {region:?} {state:?} application {} {role}",
                    caller.primary_spelling(),
                    span(application)
                );
            }
        }
        return Ok(());
    }
    let mut callers = Vec::new();
    for caller in symbols
        .symbols()
        .iter()
        .filter(|s| s.kind() == SymbolKind::Algorithm)
    {
        let SourceAnchor::Range(range) = caller.origin().anchor() else {
            return Err("missing declaration range".into());
        };
        let loaded = TextRange {
            start: range.start,
            end: range.end,
        };
        let declaration = match &source.loading_map {
            Some(map) => map
                .original_range_for_loaded(range.source_id, loaded)
                .map_err(|error| format!("{error:?}"))?,
            None => LoadedToOriginalRange {
                original: loaded,
                kind: LoadedToOriginalRangeKind::Exact,
            },
        };
        let TextRange { start, end } = declaration.original;
        if byte.is_none_or(|position| (start..end).contains(&position)) {
            callers.push((caller, declaration));
        }
    }
    if byte.is_some() && callers.len() != 1 {
        return Err("expected a byte inside exactly one local algorithm declaration".into());
    }
    callers.sort_by_key(|(_, declaration)| declaration.original.start);
    println!("{} (original UTF-8 bytes, end exclusive)", path.display());
    for (caller, declaration) in callers {
        println!(
            "algorithm {} {}",
            caller.primary_spelling(),
            span(&declaration)
        );
        for (_, region, application, callee, args, state) in calls
            .iter()
            .filter(|(owner, ..)| std::ptr::eq(*owner, caller))
        {
            println!(
                "  {region:?} {state:?} application {} callee {} arguments [{}]",
                span(application),
                span(callee),
                args.iter().map(span).collect::<Vec<_>>().join(", ")
            );
        }
    }
    Ok(())
}
