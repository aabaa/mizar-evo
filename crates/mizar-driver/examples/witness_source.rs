//! Inspect selected policy witnesses on a trusted, fixed Unix checkout.
//!
//! Keep original cargo mizar deps and deps-check --all --json captures under
//! CAPTURE/{deps,deps-check}/ with stdout, empty stderr, exit and cwd (absolute
//! root). Store exit and cwd as one line each with a trailing newline.
//! Require exits 0 and 1 respectively. From the repository, for example,
//!
//!     cargo run --locked --offline -p mizar-driver --example witness_source -- \
//!         "$ROOT" "$CAPTURE" 1:2 2:2
//!
//! Use one-based violation:hop in saved order, or just the violation for a
//! count limit. Each distinct importing module loads once. Import ordinals
//! and half-open UTF-8 byte ranges start at zero. Exports have no import
//! ordinal. A shared hop says nothing about the outcome of an edit.
//!
//! Only a single dependency-free package with unchanged, already normalized
//! originals qualifies. Cargo metadata runs locked and offline. The local
//! Resolver and graph digest check correspondence on these fixed inputs.
//! They cannot authenticate the captures or recover producer-time occurrences.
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
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
    path::Path,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [root, capture, choices @ ..] = args.as_slice() else {
        return Err("expected ROOT CAPTURE VIOLATION[:HOP] ...".into());
    };
    if !cfg!(unix)
        || choices.is_empty()
        || root.contains('\\')
        || fs::canonicalize(root)?.to_str() != Some(root)
    {
        return Err("expected a canonical root and a selection".into());
    }
    let mut reports = Vec::new();
    for (command, exit) in [("deps", "0\n"), ("deps-check", "1\n")] {
        let dir = Path::new(capture).join(command);
        let raw = fs::read_to_string(dir.join("stdout"))?;
        let report: Value = serde_json::from_str(&raw)?;
        if raw != format!("{report}\n")
            || fs::read_to_string(dir.join("exit"))? != exit
            || fs::read_to_string(dir.join("cwd"))? != format!("{root}\n")
            || !fs::read(dir.join("stderr"))?.is_empty()
            || report["schema_version"] != 1
            || report["complete"] != true
            || report["scope"] != "all"
            || report["policy_active"] != true
            || report.get("error").is_some()
            || report["command"] != command
            || report["success"] != (command == "deps")
        {
            return Err("expected complete original v1 captures and observed statuses".into());
        }
        let rows = report["violations"]
            .as_array()
            .ok_or("missing violations")?;
        if rows.is_empty() != (command == "deps") {
            return Err("unexpected policy result".into());
        }
        reports.push(report);
    }
    let report = &reports[0];
    let check = &reports[1];
    let fields = report.as_object().ok_or("missing report")?;
    if fields.len() != check.as_object().ok_or("missing check")?.len()
        || fields.iter().any(|(k, v)| {
            !matches!(k.as_str(), "command" | "success" | "violations") && check.get(k) != Some(v)
        })
    {
        return Err("different analysis inputs or results".into());
    }
    let violations = check["violations"].as_array().ok_or("missing violations")?;
    let nodes = &report["nodes"];
    let edges = &report["edges"];
    let mut selected_edges = BTreeMap::new();
    let mut counts = Vec::new();
    for choice in choices {
        let (index, hop) = choice
            .split_once(':')
            .map_or((choice.as_str(), None), |(i, h)| (i, Some(h)));
        let id = index.parse::<usize>()?;
        let row = violations
            .get(id.checked_sub(1).ok_or("zero violation")?)
            .ok_or("unknown violation")?;
        let rule = row["rule"].as_str().ok_or("missing rule")?;
        if rule.starts_with("limit ")
            && row.get("target") == Some(&Value::Null)
            && row.get("witness") == Some(&Value::Null)
        {
            if hop.is_some() || !edges[row["source"].as_str().ok_or("missing owner")?].is_object() {
                return Err("a count limit has no hop".into());
            }
            counts.push(json!({"violation":id, "record":row}));
            continue;
        }
        let path = row["witness"].as_array().ok_or("missing witness")?;
        let hop = hop.ok_or("missing hop")?.parse::<usize>()?;
        if hop == 0
            || hop >= path.len()
            || path[0] != row["source"]
            || path.last() != row.get("target")
        {
            return Err("invalid witness or hop".into());
        }
        for pair in path.windows(2) {
            let from = pair[0].as_str().ok_or("missing source")?;
            let to = pair[1].as_str().ok_or("missing target")?;
            if !edges[from][to].is_array() {
                return Err("witness contains a nonedge".into());
            }
        }
        let from = path[hop - 1].as_str().ok_or("missing source")?;
        let to = path[hop].as_str().ok_or("missing target")?;
        selected_edges
            .entry(from)
            .or_insert_with(BTreeMap::new)
            .entry(to)
            .or_insert_with(Vec::new)
            .push(json!({"violation":id,"hop":hop,"record":row}));
    }
    // Follow Analysis::load from Cargo's forward file inventory. Never interpret
    // a report key as a path, or resolve a name relative to the caller.
    let workspace = WorkspaceRoot::new(root);
    let locked = LockedWorkspace::read(&workspace, None)?;
    let (key, package, inputs) = locked.members().next().ok_or("missing member")?;
    if locked.packages().len() != 1
        || package.dependency_policy.is_none()
        || !package.dependencies.is_empty()
        || package.root != Path::new(root)
    {
        return Err("expected one local package at its canonical root".into());
    }
    for name in ["Cargo.toml", "Cargo.lock"] {
        if !package.root.join(name).symlink_metadata()?.is_file() {
            return Err("expected local manifest and lock".into());
        }
    }
    let mut sources = Vec::new();
    for file in &package.files {
        let path = package.root.join(&file.normalized_path);
        let info = path.symlink_metadata()?;
        #[cfg(unix)]
        if info.nlink() != 1 {
            return Err("hard-linked source".into());
        }
        if !info.is_file() || path.canonicalize()? != path {
            return Err("aliased source".into());
        }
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
        let file = package.root.join(source.normalized_path.as_str());
        if fs::read(&file)? != source.text.as_bytes() {
            return Err("original bytes differ from Session text".into());
        }
        let mut uri = String::from("file://");
        for byte in file.as_os_str().as_encoded_bytes() {
            if byte.is_ascii_alphanumeric() || b"/-._~".contains(byte) {
                uri.push(char::from(*byte));
            } else {
                write!(uri, "%{byte:02X}")?;
            }
        }
        if node["package"] != source.package_id.as_str()
            || node["version"] != key.version.to_string()
            || node["path"] != path
            || node["source_hash"] != source.source_hash.to_lower_hex()
            || modules.insert(id, (module, source, uri)).is_some()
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
    let mut locations = Vec::new();
    for (from, targets) in selected_edges {
        let (entry, source, uri) = modules.get(from).ok_or("unknown source")?;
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
        for (module, captured, _) in modules.values() {
            if let Some((arena, _)) = graph.source(module) {
                let unit = arena.source_context().ok_or("missing source")?;
                if unit.package_id != captured.package_id
                    || unit.module_path != captured.module_path
                    || unit.file_path != package.root.join(captured.normalized_path.as_str())
                    || unit.source_hash != captured.source_hash
                    || unit.source_text != captured.text
                    || unit.normalized_path != captured.normalized_path
                {
                    return Err("different Resolver source".into());
                }
            }
        }
        if graph.entry() != entry || graph.source(entry).is_none() {
            return Err("missing Resolver owner".into());
        }
        for (to, witnesses) in targets {
            let (target, target_uri) = if to == "core" {
                (ModuleId::language_core()?, None)
            } else {
                let (target, _, uri) = modules.get(to).ok_or("unknown target")?;
                if graph.source(target).is_none() {
                    return Err("missing Resolver target".into());
                }
                (target.clone(), Some(uri))
            };
            let (imports, exports) =
                occurrences(&graph, &target).ok_or("unavailable source ranges")?;
            if imports.is_empty() && to != "core" {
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
            if edges[from][to] != expected {
                return Err("inconsistent edge kinds".into());
            }
            locations.push(json!({
               "from":from,"to":to,"witnesses":witnesses,"kinds":expected,
               "source_uri":uri,"source_hash":nodes[from]["source_hash"],"target_uri":target_uri,
               "target_hash":nodes[to]["source_hash"],
               "implicit_core":to=="core","imports":imports,"re_exports":exports
            }));
        }
        if graph.current_interface(snapshot.id).is_none() {
            return Err("stale Resolver inputs".into());
        }
    }
    println!(
        "{}",
        json!({
            "origin":"local Resolver","graph_id":report["graph_id"],
            "snapshot":snapshot.id.fingerprint().to_lower_hex(),
            "policy_success":check["success"],"locations":locations,"count_limits":counts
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
