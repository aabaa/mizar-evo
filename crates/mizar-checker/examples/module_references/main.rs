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
    let usage = "usage: module_references WORKSPACE MEMBER MODULE [use BYTE | refs FILE BYTE]";
    let [root, member, module, query @ ..] = args.as_slice() else {
        return Err(usage.into());
    };
    let root = Path::new(root).canonicalize()?;
    let (use_at, refs_at) = match query {
        [] => (None, None),
        [action, byte] if action == "use" => (Some(byte.parse::<usize>()?), None),
        [action, file, byte] if action == "refs" => (
            None,
            Some((root.join(file).canonicalize()?, byte.parse::<usize>()?)),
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
    let hashes = sources
        .iter()
        .map(|(src, _)| {
            (
                ModuleId::new(src.package_id.clone(), src.module_path.clone()),
                src.source_hash,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let graph = ModuleResolver::load_with_frontends(
        &workspace,
        &entry,
        *hashes.get(&entry).ok_or("unknown entry module")?,
        snapshot.id,
        &ids,
        &BTreeMap::new(),
        |id, output, _| {
            if hashes.get(id) != Some(&output.source.source_hash) {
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
    // A call and a citation can have different spellings and the same SymbolId.
    let mut owners = BTreeMap::new();
    for (id, row) in checked.iter() {
        let site = row.site();
        let (at, bytes) = location(&root, source, site.range())?;
        if use_at.is_some_and(|offset| !bytes.contains(&offset)) {
            continue;
        }
        let text = source
            .source_text
            .get(site.range().start..site.range().end)
            .ok_or("invalid occurrence")?;
        let line = format!("#{} {at} {text:?}", id.index());
        match row.resolution() {
            NameResolution::Resolved(target) => {
                owners
                    .entry(target.symbol())
                    .or_insert_with(Vec::new)
                    .push((id.index(), line));
            }
            NameResolution::ResolvedBuiltin(target) => {
                if refs_at.is_none() {
                    writeln!(
                        report,
                        "{line} -> builtin {} (no source)",
                        target.spelling()
                    )?;
                }
            }
            _ => return Err("unsupported reference result".into()),
        }
    }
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
        let (at, bytes) = location(&root, owner, *range)?;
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
        let mut ids = Vec::new();
        for (index, line) in uses {
            writeln!(report, "{line} -> {name}")?;
            ids.push(format!("#{index}"));
        }
        writeln!(
            report,
            "{:?} {name} {at} <- {}\n",
            info.kind(),
            ids.join(", ")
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
        bytes = map
            .original_range_for_loaded(range.source_id, bytes)
            .map_err(|_| "invalid disk range")?
            .original;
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
