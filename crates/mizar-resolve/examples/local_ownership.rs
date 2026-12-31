//! Follow the two imports in examples/local-ownership back to their one disk file.
use std::{collections::BTreeMap, error::Error, fs, path::Path};

use mizar_build::planner::{default_runtime_hash, read_cargo_workspace};
use mizar_resolve::{imports::ModuleResolver, resolved_ast::ModuleId};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, LoadedSource, ModulePath, SessionIdAllocator,
    SnapshotRegistry, SourceInput, SourceOriginInput, ToolchainInfo, WorkspaceRoot, hash_text,
    normalize_source_path,
};

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/local-ownership")
        .canonicalize()?;
    let workspace = WorkspaceRoot::new(root.to_str().ok_or("non-UTF-8 workspace")?);
    let version = env!("CARGO_PKG_VERSION");
    let packages = read_cargo_workspace(&workspace, &version.parse()?)?;
    let (key, atlas) = packages
        .iter()
        .find(|(_, p)| p.root == root)
        .ok_or("missing root package")?;
    let radio = &atlas.dependencies["radio"];
    let signal = &packages[radio];
    assert_eq!(signal.root, root.join("src/relay"));
    println!("{} --radio--> {}", key.name, radio.name);

    let mut inputs = Vec::new();
    for (key, package) in &packages {
        assert_eq!(key.source, package.package_id.as_str());
        println!(
            "{} {} at {} = {}",
            key.name,
            key.version,
            package.root.display(),
            key.source
        );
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
