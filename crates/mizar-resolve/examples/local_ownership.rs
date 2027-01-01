//! Trace imports to the owners of a disk file in examples/local-ownership.
use std::{collections::BTreeMap, error::Error, fs, path::Path};

use mizar_build::planner::{default_runtime_hash, read_cargo_workspace};
use mizar_resolve::{imports::ModuleResolver, resolved_ast::ModuleId};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, LoadedSource, ModulePath, SessionIdAllocator,
    SnapshotRegistry, SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text,
    normalize_source_path,
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let query = match args.as_slice() {
        [] => None,
        [action, path, from, entry, package] if action == "--owners" && from == "--from" => {
            Some((Some(path), &[][..], entry, package))
        }
        [action, bytes @ .., from, entry, package]
            if action == "--same-file" && !bytes.is_empty() && from == "--from" =>
        {
            Some((None, bytes, entry, package))
        }
        _ => {
            return Err("usage: local_ownership [(--owners PATH | --same-file BYTE...) --from ENTRY_PATH PACKAGE]".into());
        }
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/local-ownership")
        .canonicalize()?;
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-UTF-8 workspace")?);
    let version = env!("CARGO_PKG_VERSION");
    let packages = read_cargo_workspace(&workspace, &version.parse()?)?;
    let mut inputs = Vec::new();
    for (key, package) in &packages {
        assert_eq!(key.source, package.package_id.as_str());
        for file in &package.files {
            let path = package.root.join(&file.normalized_path);
            let stem = file
                .source_relative_path
                .strip_suffix(".miz")
                .ok_or("expected .miz")?;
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
            ToolchainInfo::new(version),
            default_runtime_hash(&root, None).ok_or("missing workspace inputs")?,
        ),
        inputs,
    )?;

    // Keep every package coordinate for a disk path. A deeper root has no priority.
    let mut owners = BTreeMap::new();
    for (source, input) in &sources {
        let SourceOriginInput::Disk { path } = &input.origin else {
            return Err("expected disk input".into());
        };
        owners
            .entry(path.strip_prefix(&root)?)
            .or_insert_with(Vec::new)
            .push(source);
    }
    let identity = |s: &LoadedSource| ModuleId::new(s.package_id.clone(), s.module_path.clone());
    let load = |s: &LoadedSource| {
        ModuleResolver::load(
            &workspace,
            &identity(s),
            s.source_hash,
            snapshot.id,
            &ids,
            &Default::default(),
        )
    };
    if let Some((original, bytes, entry_path, package)) = query {
        let key_for = |s: &LoadedSource| {
            packages
                .keys()
                .find(|key| key.source == s.package_id.as_str())
        };
        let owner_query = if let Some(path) = original {
            Some((
                path,
                owners.get(Path::new(path)).ok_or("original not loaded")?,
            ))
        } else {
            None
        };
        let mut entries = owners
            .get(Path::new(entry_path))
            .ok_or("entry path not loaded")?
            .iter()
            .filter_map(|&s| Some((s, key_for(s)?)))
            .filter(|(_, key)| key.name == *package);
        let (entry, key) = entries.next().ok_or("package does not own entry")?;
        if entries.next().is_some() {
            return Err("ambiguous entry".into());
        }
        let graph = load(entry)?;
        let imports = graph.imports();
        // The inventory and resolver issue source IDs independently.
        let checked = |path: &str, source: &LoadedSource| {
            let (arena, _) = graph.source(&identity(source))?;
            let unit = arena.source_context()?;
            (unit.package_id == source.package_id
                && unit.module_path == source.module_path
                && unit.normalized_path == source.normalized_path
                && unit.file_path.strip_prefix(&root).ok()? == Path::new(path)
                && unit.source_hash == source.source_hash
                && unit.source_text == source.text
                && unit.origin == source.origin
                && unit.edition == source.edition)
                .then_some(unit)
        };
        let caller = checked(entry_path, entry).ok_or("entry source mismatch")?;
        if graph.entry() != &identity(entry)
            || imports.source_id() != caller.source_id
            || imports.source_hash() != caller.source_hash
        {
            return Err("entry import source mismatch".into());
        }
        println!(
            "entry {entry_path} -> {} {} ({}) / {} (capture {}, resolver {})",
            key.name,
            key.version,
            key.source,
            entry.module_path.as_str(),
            entry.source_id.to_nonportable_provenance_string(),
            caller.source_id.to_nonportable_provenance_string()
        );
        let Some((original, candidates)) = owner_query else {
            // Start from direct bindings, keeping each site's own module and origins.
            let mut sites = Vec::new();
            for edge in imports.resolution().resolved() {
                let span = edge.range();
                if edge.recovered() || span.source_id != caller.source_id || span.start >= span.end
                {
                    return Err("invalid import site".into());
                }
                let site = caller
                    .source_text
                    .get(span.start..span.end)
                    .ok_or("invalid import range")?;
                let id = edge.target();
                let (source, input) = sources
                    .iter()
                    .find(|(s, _)| &identity(s) == id)
                    .ok_or("missing direct import source")?;
                let SourceOriginInput::Disk { path } = &input.origin else {
                    return Err("expected disk input".into());
                };
                let original = path.strip_prefix(&root)?.to_str().ok_or("non-UTF-8 path")?;
                let target = checked(original, source).ok_or("target source mismatch")?;
                let key = key_for(source).ok_or("missing target package")?;
                let summary = imports
                    .summaries()
                    .iter()
                    .find(|summary| {
                        summary.module.package_id == id.package().as_str()
                            && summary.module.module_path == id.path().as_str()
                            && summary.source_hash == target.source_hash
                    })
                    .ok_or("missing direct import summary")?;
                let mut detail = format!(
                    "{entry_path} loaded[{}..{}] {site} -> {} {} ({}) / {} at {} (resolver {})",
                    span.start,
                    span.end,
                    key.name,
                    key.version,
                    key.source,
                    id.path().as_str(),
                    target.normalized_path.as_str(),
                    target.source_id.to_nonportable_provenance_string()
                );
                for label in &summary.exported_labels {
                    detail.push_str(&format!(
                        "\n    {} origin_id={}",
                        label.label, label.origin_id
                    ));
                }
                sites.push((span, &target.file_path, detail));
            }
            for byte in bytes {
                let position = byte.parse::<usize>()?;
                let mut hits = sites
                    .iter()
                    .filter(|(span, _, _)| (span.start..span.end).contains(&position));
                let (selected, path, detail) = hits.next().ok_or("no direct import at byte")?;
                if hits.next().is_some() {
                    return Err("ambiguous import position".into());
                }
                println!("loaded byte {position}: {detail}");
                println!("  disk {}", path.strip_prefix(&root)?.display());
                let mut found = false;
                for (span, other, detail) in &sites {
                    if span != selected && other.as_os_str() == path.as_os_str() {
                        println!("  other import {detail}");
                        found = true;
                    }
                }
                if !found {
                    println!("  no other direct import");
                }
            }
            return Ok(());
        };
        println!("{original} -> {} owner(s)", candidates.len());
        for source in candidates {
            let id = identity(source);
            let key = key_for(source).ok_or("missing owner package")?;
            println!(
                "  {} {} ({}) / {} at {} (capture {})",
                key.name,
                key.version,
                key.source,
                id.path().as_str(),
                source.normalized_path.as_str(),
                source.source_id.to_nonportable_provenance_string()
            );
            if &id == graph.entry() {
                println!("    entry itself");
                continue;
            }
            let mut edges = imports
                .resolution()
                .resolved()
                .iter()
                .filter(|edge| edge.target() == &id)
                .peekable();
            if edges.peek().is_none() {
                println!("    no direct import");
                continue;
            }
            let target = checked(original, source).ok_or("target source mismatch")?;
            for edge in edges {
                let span = edge.range();
                if span.source_id != caller.source_id || span.start >= span.end {
                    return Err("invalid import site".into());
                }
                let site = caller
                    .source_text
                    .get(span.start..span.end)
                    .ok_or("invalid import range")?;
                println!(
                    "    {entry_path}[{}..{}] {site} -> resolver {}",
                    span.start,
                    span.end,
                    target.source_id.to_nonportable_provenance_string()
                );
            }
        }
        return Ok(());
    }

    let (key, atlas) = packages
        .iter()
        .find(|(_, p)| p.root == root)
        .ok_or("missing root package")?;
    let radio = &atlas.dependencies["radio"];
    let signal = &packages[radio];
    assert_eq!(signal.root, root.join("src/relay"));
    println!("{} --radio--> {}", key.name, radio.name);
    for (key, package) in &packages {
        println!(
            "{} {} at {} = {}",
            key.name,
            key.version,
            package.root.display(),
            key.source
        );
    }
    let guide = Path::new("src/guide.miz");
    let pulse = Path::new("src/relay/src/pulse.miz");
    for path in [guide, pulse] {
        let candidates = owners.get(path).ok_or("missing file")?;
        let result = if candidates.len() == 1 {
            "unique (one package lists this path)"
        } else {
            "ambiguous (multiple packages list this path)"
        };
        println!("{} -> {result}", path.display());
        for source in candidates {
            println!(
                "  {} / {}",
                source.package_id.as_str(),
                source.module_path.as_str()
            );
        }
    }

    let [entry] = owners[guide][..] else {
        return Err("expected one guide owner".into());
    };
    let graph = load(entry)?;
    assert_eq!(graph.entry(), &identity(entry));
    assert_eq!(graph.entry().package(), &atlas.package_id);
    let [nearby, broadcast] = graph.imports().resolution().resolved() else {
        return Err("expected two imports".into());
    };
    assert_eq!(nearby.target().package(), &atlas.package_id);
    assert_eq!(broadcast.target().package(), &signal.package_id);
    assert_ne!(nearby.target(), broadcast.target());
    assert_eq!(owners[pulse].len(), 2);

    // Return from each resolved identity to the original disk input, in import order.
    for (route, id, path) in [
        ("entry", graph.entry(), guide),
        (nearby.spelling(), nearby.target(), pulse),
        (broadcast.spelling(), broadcast.target(), pulse),
    ] {
        let source = owners[path]
            .iter()
            .find(|s| &identity(s) == id)
            .ok_or("unmatched owner")?;
        let (arena, _) = graph.source(id).ok_or("missing resolved source")?;
        let unit = arena.source_context().ok_or("missing source context")?;
        assert_eq!(unit.package_id, source.package_id);
        assert_eq!(unit.module_path, source.module_path);
        assert_eq!(unit.normalized_path, source.normalized_path);
        assert_eq!(unit.source_text, source.text);
        let original = unit.file_path.strip_prefix(&root)?;
        assert_eq!(original, path);
        println!(
            "{route} -> {} / {}",
            id.package().as_str(),
            id.path().as_str()
        );
        println!(
            "  package path {} -> {}",
            unit.normalized_path.as_str(),
            original.display()
        );
        for line in unit.source_text.lines() {
            println!("  {line}");
        }
    }

    let missing = Path::new("src/missing.miz");
    let [caller] = owners[missing][..] else {
        return Err("expected one missing-target caller".into());
    };
    assert_eq!(caller.text.trim(), "import radio.guide;");
    assert_ne!(entry.package_id, signal.package_id);
    let error = load(caller).expect_err("guide belongs only to atlas");
    assert_eq!(error, "path.UnknownModule");
    println!(
        "{}: {} -> {error} ({} has no guide)",
        missing.display(),
        caller.text.trim(),
        radio.name
    );
    Ok(())
}
