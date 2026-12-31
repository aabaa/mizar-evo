// From the repository, pass the two exact keys of a direct edge, including
// version and Cargo ID. Use original deps or deps-check --all --json stdout.
// cargo run --locked --offline -p mizar-driver --example import_occurrences -- \
//   "$ROOT" "$FROM" "$TO" < report.json
//
// Use a trusted, fixed, dependency-free Cargo package at its original root.
// Cargo metadata runs locked and offline. The graph digest checks consistency
// only. Each v1 edge stores kinds without occurrence ordinals or ranges.
// The local Resolver supplies all explicit imports and separate export paths
// for that pair, in zero-based half-open Session UTF-8 bytes. An implicit
// core edge alone has no source. An export does not select an import ordinal.
use mizar_resolve::{
    imports::{LockedWorkspace, ModuleResolver},
    resolved_ast::{ModuleId, builtin_tg_interface},
};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator, SnapshotRegistry,
    SourceInput, SourceOriginInput, SourceRange, ToolchainInfo, WorkspaceRoot, hash_text,
    normalize_source_path,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    path::Path,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [root, from, to] = args.as_slice() else {
        return Err("expected ROOT FROM TO".into());
    };
    let raw = io::read_to_string(io::stdin())?;
    let report: Value = serde_json::from_str(&raw)?;
    let nodes = &report["nodes"];
    let edges = &report["edges"];
    let kinds = &edges[from][to];
    let violations = report["violations"]
        .as_array()
        .ok_or("missing violations")?;
    if raw != format!("{report}\n")
        || report["schema_version"] != 1
        || !matches!(report["command"].as_str(), Some("deps" | "deps-check"))
        || report["success"] != violations.is_empty()
        || (report["command"] == "deps" && !violations.is_empty())
        || report["scope"] != "all"
        || report["complete"] != true
        || kinds.is_null()
    {
        return Err("expected an original complete v1 report and exact direct edge".into());
    }

    // Follow Analysis::load from Cargo's forward file inventory. Never interpret
    // a report key as a path, or resolve a name relative to the caller.
    let workspace = WorkspaceRoot::new(root);
    let locked = LockedWorkspace::read(&workspace, None)?;
    let (key, package, inputs) = locked.members().next().ok_or("missing member")?;
    if locked.packages().len() != 1 || package.root != Path::new(root) {
        return Err("expected one local package at its canonical root".into());
    }
    let mut sources = Vec::new();
    for file in &package.files {
        let path = package.root.join(&file.normalized_path);
        let module = file
            .source_relative_path
            .strip_suffix(".miz")
            .ok_or("invalid source")?;
        sources.push((
            DiskSourceLoader::new(&package.root),
            SourceInput {
                package_id: package.package_id.clone(),
                module_path: ModulePath::new(module.replace('/', ".")),
                normalized_path: normalize_source_path(&package.root, &path)?,
                edition: package.edition.clone(),
                origin: SourceOriginInput::Disk { path },
            },
        ));
    }
    let ids = InMemorySessionIdAllocator::new();
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, loaded) = registry.load_snapshot(
        ids.next_request_id()?,
        (
            workspace.clone(),
            Vec::new(),
            hash_text(&fs::read_to_string(package.root.join("Cargo.lock"))?),
            ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
            inputs,
        ),
        sources,
    )?;
    // Same v1 framing as Analysis::dependencies, including the entire snapshot.
    let digest =
        hash_text(&json!([snapshot.id.fingerprint().to_lower_hex(), nodes, edges]).to_string());
    if report["graph_id"] != digest.to_lower_hex() {
        return Err("saved graph does not match this snapshot".into());
    }
    let mut modules = BTreeMap::new();
    for (source, _) in loaded {
        let path = format!("{}.{}", key.name, source.module_path.as_str());
        let id = format!("{path}@{}#{}", key.version, source.package_id.as_str());
        let node = &nodes[&id];
        let module = ModuleId::new(source.package_id.clone(), source.module_path.clone());
        if node["package"] != source.package_id.as_str()
            || node["version"] != key.version.to_string()
            || node["path"] != path
            || node["source_hash"] != source.source_hash.to_lower_hex()
            || modules.insert(id, (module, source)).is_some()
        {
            return Err("inconsistent module identity".into());
        }
    }
    let (_, core_digest) = builtin_tg_interface().ok_or("missing virtual core")?;
    if nodes["core"]["interface_digest"] != core_digest.to_lower_hex()
        || nodes["core"]["edition"] != "2026"
        || nodes["core"]["path"] != "core"
        || nodes.as_object().ok_or("missing nodes")?.len() != modules.len() + 1
        || edges.as_object().ok_or("missing edges")?.len() != modules.len()
    {
        return Err("unexpected graph inventory".into());
    }
    let mut selected = modules.keys().map(String::as_str).collect::<BTreeSet<_>>();
    for row in report["modules"].as_array().ok_or("missing modules")? {
        let id = row["module"].as_str().ok_or("missing module ID")?;
        let direct = edges[id].as_object().ok_or("missing direct edges")?;
        if !selected.remove(id) || row["direct"] != edges[id] || row["direct_count"] != direct.len()
        {
            return Err("inconsistent direct edges".into());
        }
    }
    if !selected.is_empty() {
        return Err("incomplete selection".into());
    }
    let (entry, source) = modules.get(from).ok_or("unknown source")?;
    let target = if to == "core" {
        ModuleId::language_core()?
    } else {
        modules.get(to).ok_or("unknown target")?.0.clone()
    };
    let graph = ModuleResolver::load(
        &workspace,
        entry,
        source.source_hash,
        snapshot.id,
        &ids,
        &Default::default(),
    )?;
    // Resolver loads its own sources. Check the captured closure against the
    // snapshot without comparing session-local SourceIds across loads.
    for (module, captured) in modules.values() {
        if let Some((arena, _)) = graph.source(module) {
            let unit = arena.source_context().ok_or("missing source")?;
            if unit.source_text != captured.text || unit.normalized_path != captured.normalized_path
            {
                return Err("different Resolver source".into());
            }
        }
    }
    if graph.entry() != entry || (to != "core" && graph.source(&target).is_none()) {
        return Err("missing Resolver endpoint".into());
    }
    let (imports, exports) = occurrences(&graph, &target).ok_or("unavailable source ranges")?;
    if imports.is_empty() {
        return Err("no explicit import occurrence".into());
    }
    if to == "core" {
        let aliases = imports
            .iter()
            .filter_map(|row| row["alias"]["text"].as_str())
            .collect::<BTreeSet<_>>();
        if nodes[from]["core_aliases"] != json!(aliases) {
            return Err("inconsistent core aliases".into());
        }
    }
    let expected = if exports.is_empty() {
        json!(["import"])
    } else {
        json!(["import", "re-export"])
    };
    if kinds != &expected || graph.current_interface(snapshot.id).is_none() {
        return Err("inconsistent edge or stale inputs".into());
    }
    println!(
        "{}",
        json!({
            "origin": "local Resolver", "graph_id": report["graph_id"], "from": from, "to": to,
            "file": source.normalized_path.as_str(), "source_hash": nodes[from]["source_hash"],
            "imports": imports, "re_exports": exports
        })
    );
    Ok(())
}

fn occurrences(graph: &ModuleResolver, target: &ModuleId) -> Option<(Vec<Value>, Vec<Value>)> {
    let view = graph.imports();
    let unit = graph.source(view.module())?.0.source_context()?;
    if view.source_id() != unit.source_id
        || view.source_hash() != unit.source_hash
        || view.resolution().has_unresolved()
    {
        return None;
    }
    let span = |range: SourceRange| {
        unit.line_map.validate_range(range).ok()?;
        let text = unit.source_text.get(range.start..range.end)?;
        (!text.is_empty()).then(|| json!({"start":range.start,"end":range.end,"text":text}))
    };
    let mut imports = Vec::new();
    for binding in view
        .resolution()
        .resolved()
        .iter()
        .filter(|b| b.target() == target)
    {
        let mut row = json!({"ordinal":binding.ordinal(),"range":span(binding.range())?});
        if let Some(alias) = binding.explicit_alias() {
            row["alias"] = span(binding.alias_range()?)?;
            if row["alias"]["text"] != alias {
                return None;
            }
        }
        if let Some(member) = binding.branch_member_range() {
            row["branch_base"] = span(binding.branch_base_range()?)?;
            row["branch_member"] = span(member)?;
        }
        imports.push(row);
    }
    let mut exports = Vec::new();
    for (range, module) in view.exports() {
        if module.package_id == target.package().as_str()
            && module.module_path == target.path().as_str()
        {
            exports.push(span(*range)?);
        }
    }
    Some((imports, exports))
}
