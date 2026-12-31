//! Follow binding sites in one locked, dependency-free Mizar package.

use mizar_checker::source_sequent::check_source_sequent;
use mizar_resolve::{imports::LockedWorkspace, resolved_ast::ModuleId};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, LineMap, ModulePath, SessionIdAllocator,
    SnapshotRegistry, SourceInput, SourceOriginInput, SourceRange, ToolchainInfo, WorkspaceRoot,
    hash_text, normalize_source_path,
};
use std::{env, error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let [root] = &env::args().skip(1).collect::<Vec<_>>()[..] else {
        return Err("usage: local_sequent PACKAGE_DIRECTORY".into());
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
    println!("{display} (source inspection only, no proof checked)\n{raw}");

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
    println!(
        "Frontend/Resolve: {} nodes, {} symbols",
        arena.arena().len(),
        symbols.symbols().iter().count()
    );
    let checked =
        check_source_sequent(arena, symbols).map_err(|e| format!("check_source_sequent: {e}"))?;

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
