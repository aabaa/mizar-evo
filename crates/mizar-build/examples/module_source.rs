//! Find one owned source from saved, trusted Cargo Mizar output (Unix).
//!
//! Keep the original successful `cargo mizar deps --all --json` stdout and
//! `cargo metadata --format-version 1 --locked --offline` from the same
//! fixed workspace root with an explicit package name and version. Use
//! `jq -r '.modules[].module' deps.json` to list the exact keys. From the
//! Mizar repository, pass one whole key and the canonical package root.
//!
//!     cargo run --locked --offline -q -p mizar-build --example module_source -- \
//!         /absolute/package/root deps.json metadata.json "$full_key"
//!
//! Only selected local sources qualify. A match prints one file URI. Failure
//! leaves stdout empty. Keep the checkout fixed through navigation. Session
//! hashes UTF-8 after removing a leading BOM and converting CRLF to LF. Raw
//! bytes can differ. This cannot authenticate the reports, establish dependency
//! freshness or verify proofs.

use mizar_session::{Hash, hash_text, normalize_source_path, normalize_source_text};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt::Write;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::{env, fs};

#[derive(Deserialize)]
struct Metadata {
    version: u32,
    workspace_root: String,
    workspace_members: Vec<String>,
    packages: Vec<Package>,
    resolve: Resolution,
}

#[derive(Deserialize)]
struct Resolution {
    root: String,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    source: Value,
    manifest_path: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !cfg!(unix) {
        return Err("this example requires Unix paths".into());
    }
    let args = env::args().collect::<Vec<_>>();
    let [_, root, deps, metadata, key] = args.as_slice() else {
        return Err("usage: module_source ROOT DEPS_JSON METADATA_JSON FULL_MODULE_ID".into());
    };
    let raw = fs::read_to_string(deps)?;
    let graph: Value = serde_json::from_str(&raw)?;
    // The v1 producer prints a compact, ordered Value. Reject duplicate keys
    // (including duplicate node identities) that parsing alone would collapse.
    if raw.trim_end() != serde_json::to_string(&graph)?
        || graph["command"] != "deps"
        || graph["schema_version"] != 1
        || graph["scope"] != "all"
        || graph["complete"] != true
        || graph["success"] != true
        || graph.get("error").is_some()
        || graph["violations"].as_array().is_none_or(|v| !v.is_empty())
        || graph["graph_id"]
            .as_str()
            .and_then(Hash::from_lower_hex)
            .is_none()
        || graph["nodes"]["core"]["path"] != "core"
        || key == "core"
    {
        return Err("expected original complete deps --all output and an owned module".into());
    }
    let mut selected = BTreeSet::new();
    for row in graph["modules"].as_array().ok_or("missing selection")? {
        let id = row["module"].as_str().ok_or("missing identity")?;
        if !selected.insert(id) || !row["direct"].is_object() || row["direct"] != graph["edges"][id]
        {
            return Err("duplicate or inconsistent selection".into());
        }
    }
    let nodes = graph["nodes"].as_object().ok_or("missing nodes")?;
    let node = nodes.get(key).ok_or("missing node")?;
    let expected = node["source_hash"]
        .as_str()
        .and_then(Hash::from_lower_hex)
        .ok_or("missing source hash")?;
    if !selected.contains(key.as_str())
        || nodes
            .iter()
            .any(|(id, n)| n["package"] == node["package"] && !selected.contains(id.as_str()))
    {
        return Err("expected an exact selected key".into());
    }

    // Join by the opaque ID and the independently supplied root. Never open
    // a package path taken from metadata or split a display key at @ or #.
    let cargo: Metadata = serde_json::from_slice(&fs::read(metadata)?)?;
    let manifest = Path::new(root).join("Cargo.toml");
    let mut owners = cargo
        .packages
        .iter()
        .filter(|p| Path::new(&p.manifest_path) == manifest || p.id == node["package"]);
    let owner = owners.next().ok_or("missing owner")?;
    if owners.next().is_some()
        || cargo.version != 1
        || cargo.workspace_root != *root
        || cargo.resolve.root != owner.id
        || root.contains('\\')
        || fs::canonicalize(root)?.to_str() != Some(root)
        || manifest.to_str() != Some(&owner.manifest_path)
        || !owner.source.is_null()
        || owner.id.trim().is_empty()
        || cargo
            .workspace_members
            .iter()
            .filter(|id| **id == owner.id)
            .count()
            != 1
        || node["package"] != owner.id
        || node["version"] != owner.version
        || owner.name == "core"
        || !fs::symlink_metadata(&manifest)?.is_file()
        || !fs::symlink_metadata(Path::new(root).join("Cargo.lock"))?.is_file()
    {
        return Err("missing or ambiguous local owner".into());
    }
    mizar_build::planner::validate_package_id_spelling(&owner.name)?;
    semver::Version::parse(&owner.version)?;
    let current: toml::Table = fs::read_to_string(manifest)?.parse()?;
    let package = current.get("package").ok_or("missing package")?;
    if package.get("name").and_then(toml::Value::as_str) != Some(&owner.name)
        || package.get("version").and_then(toml::Value::as_str) != Some(&owner.version)
    {
        return Err("expected matching explicit package name and version".into());
    }

    // EN §12.2.2, in the producer's direction. Only directory entries under
    // this src tree supply filenames. Equal hashes never select a source.
    let root = Path::new(root);
    let mut dirs = vec![root.join("src")];
    let mut source = None;
    while let Some(dir) = dirs.pop() {
        if !fs::symlink_metadata(&dir)?.is_dir() {
            return Err("unsupported source directory".into());
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_name().as_encoded_bytes().contains(&b'\\') {
                return Err("unsupported path separator".into());
            }
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                dirs.push(path);
            } else if !kind.is_file() {
                return Err("unsupported source entry".into());
            } else if path.extension().is_some_and(|ext| ext == "miz") {
                let relative = normalize_source_path(root, &path)?;
                let stem = relative
                    .as_str()
                    .strip_prefix("src/")
                    .and_then(|s| s.strip_suffix(".miz"))
                    .ok_or("invalid source path")?;
                let name = format!("{}.{}", owner.name, stem.replace('/', "."));
                let id = format!("{name}@{}#{}", owner.version, owner.id);
                let row = &graph["nodes"][&id];
                if root.join(relative.as_str()) != path
                    || !selected.remove(id.as_str())
                    || row["path"] != name
                    || row["package"] != owner.id
                    || row["version"] != owner.version
                {
                    return Err("source inventory differs from selection".into());
                }
                if id == *key {
                    source = Some(path);
                }
            }
        }
    }
    let path = source.ok_or("missing source")?;
    let info = fs::symlink_metadata(&path)?;
    if !selected.is_empty() || !info.is_file() {
        return Err("missing or ambiguous source".into());
    }
    let file = fs::File::open(&path)?;
    #[cfg(unix)]
    {
        let opened = file.metadata()?;
        if opened.nlink() != 1 || (opened.dev(), opened.ino()) != (info.dev(), info.ino()) {
            return Err("aliased or replaced source".into());
        }
    }
    let (text, _) = normalize_source_text(&std::io::read_to_string(file)?);
    if hash_text(&text) != expected {
        return Err("unverified source text".into());
    }
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(byte) {
            uri.push(char::from(*byte));
        } else {
            write!(uri, "%{byte:02X}")?;
        }
    }
    println!("{uri}");
    Ok(())
}
