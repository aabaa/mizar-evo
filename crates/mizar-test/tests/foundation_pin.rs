use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use mizar_build::planner::{CargoPackage, CargoPackageKey, read_cargo_workspace};
use mizar_frontend::{
    lexical_env::{
        FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
        ResolvedImports,
    },
    orchestration::Frontend,
    parsing::MizarParserSeam,
    source::{FrontendSourceLoader, SourceUnitRequest},
};
use mizar_session::{
    BuildSnapshotId, DiskSourceLoader, InMemorySessionIdAllocator, ModulePath, SessionIdAllocator,
    SnapshotRegistry, SourceInput, SourceOrigin, SourceOriginInput, ToolchainInfo, WorkspaceRoot,
    hash_text, normalize_source_path,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

// Independently fixed after comparison with the local Base Git candidate's eight blobs.
// These are content gates, not a declaration or proof acceptance algorithm.
const PIN_SHA256: &str = "b69d167954155878da22d957c543b4f783d6b02b91c2827b0b8c9ca9b19e09c5";
const BASE_REVISION: &str = "173426c29117f8e0931cf5eadb45036711a680c7";
// Independent content gates for the reviewed extension; neither admits declarations.
const RELATION_PIN_SHA256: &str =
    "7767027cb82405684ae152e775c5f235b409fd141f52cf9b129942eb07bc290c";
const RELATION_REVISION: &str = "92133a5f69dbb8c5c1ccfcdd359ab6754eb3d04c";

// Source reuse gates only; neither digest grants numerical or proof admission.
const NUMERIC_PIN_SHA256: &str = "678853c7011e7826a1c5064a8fd862be7d96ee6da11e057fc93484861cd81b5a";
const NUMERIC_REVISION: &str = "d5b7216fceffc8c48957013c207cd7655de3b202";

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/x-base")
        .canonicalize()
        .unwrap()
}

fn numeric_fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/x-num")
        .canonicalize()
        .unwrap()
}

#[test]
fn numeric_extension_loads_and_parses_the_actual_foundation_sources() {
    let root = numeric_fixture_root();
    let inherited = fixture_root();
    let pin: Value =
        serde_json::from_slice(&fs::read(inherited.join("pin.json")).unwrap()).unwrap();
    for path in pin["files"].as_object().unwrap().keys() {
        assert_eq!(
            fs::read(root.join(path)).unwrap(),
            fs::read(inherited.join(path)).unwrap(),
            "inherited {path}"
        );
    }
    let lock = fs::read(root.join("Cargo.lock")).unwrap();
    let resolved = packages(&root);
    assert_eq!(resolved, packages(&root));
    assert_eq!(resolved.len(), 1);
    let package = resolved.values().next().unwrap();
    assert!(package.dependencies.is_empty());
    assert_eq!(
        package
            .files
            .iter()
            .map(|f| f.source_relative_path.as_str())
            .collect::<Vec<_>>(),
        ["numeric.miz", "subset.miz", "truth.miz"]
    );
    let mut repeated = Vec::new();
    for _ in 0..2 {
        let mut loaded = Vec::new();
        for file in &package.files {
            let path = package.root.join(&file.normalized_path);
            let module = file.source_relative_path.trim_end_matches(".miz");
            let output = Frontend::new(
                FrontendSourceLoader::new(DiskSourceLoader::new(&package.root)),
                NoImports,
                MizarParserSeam,
            )
            .run(
                SourceUnitRequest {
                    snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                        "mizar-session-build-snapshot-v1:{}",
                        "02".repeat(32)
                    ))
                    .unwrap(),
                    input: SourceInput {
                        package_id: package.package_id.clone(),
                        module_path: ModulePath::new(module),
                        normalized_path: normalize_source_path(&package.root, &path).unwrap(),
                        edition: package.edition.clone(),
                        origin: SourceOriginInput::Disk { path: path.clone() },
                    },
                },
                &InMemorySessionIdAllocator::new(),
            )
            .unwrap();
            assert!(
                output.diagnostics.is_empty(),
                "{module}: {:?}",
                output.diagnostics
            );
            let ast = output.ast.as_ref().unwrap();
            assert_eq!(ast.source_id, output.source.source_id);
            assert!(ast.token_nodes().iter().all(|id| {
                let range = ast.node(*id).unwrap().range;
                range.source_id == output.source.source_id
                    && range.end <= output.source.source_text.len()
            }));
            assert_eq!(
                output.source.source_text.as_bytes(),
                fs::read(path).unwrap()
            );
            assert_eq!(
                output.source.source_hash,
                hash_text(&output.source.source_text)
            );
            loaded.push((
                output.source.source_text,
                output.source.source_hash,
                output.source.package_id,
                output.source.module_path,
                output.source.normalized_path,
                output.source.edition,
                output.source.origin,
            ));
        }
        repeated.push(loaded);
    }
    assert_eq!(repeated[0], repeated[1]);
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn snapshot_matches_pin(root: &Path) -> bool {
    let Ok(raw) = fs::read(root.join("pin.json")) else {
        return false;
    };
    if sha256(&raw) != PIN_SHA256 {
        return false;
    }
    let pin: Value = serde_json::from_slice(&raw).unwrap();
    pin["source_origin"]["revision"] == BASE_REVISION
        && pin["files"]
            .as_object()
            .unwrap()
            .iter()
            .all(|(path, digest)| {
                fs::read(root.join(path))
                    .is_ok_and(|bytes| sha256(&bytes) == digest.as_str().unwrap())
            })
}

fn numeric_snapshot_matches_pin(root: &Path) -> bool {
    let Ok(raw) = fs::read(root.join("pin.json")) else {
        return false;
    };
    if sha256(&raw) != NUMERIC_PIN_SHA256 {
        return false;
    }
    let pin: Value = serde_json::from_slice(&raw).unwrap();
    let mut sources = fs::read_dir(root.join("foundation/src"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    sources.sort();
    pin["source_origin"]["revision"] == NUMERIC_REVISION
        && pin["predecessor"]["revision"] == BASE_REVISION
        && sources == ["lib.rs", "numeric.miz", "subset.miz", "truth.miz"]
        && pin["files"]
            .as_object()
            .unwrap()
            .iter()
            .all(|(path, digest)| {
                fs::read(root.join(path))
                    .is_ok_and(|bytes| sha256(&bytes) == digest.as_str().unwrap())
            })
}

fn scratch(name: &str) -> PathBuf {
    scratch_from(&fixture_root(), name)
}

fn scratch_from(source: &Path, name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "mizar-x-base-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    copy_tree(source, &path);
    path
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let target = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn packages(root: &Path) -> BTreeMap<CargoPackageKey, CargoPackage> {
    read_cargo_workspace(
        &WorkspaceRoot::new(root.to_str().unwrap()),
        &"0.1.0".parse().unwrap(),
    )
    .unwrap()
}

fn relation_root() -> PathBuf {
    fixture_root().parent().unwrap().join("x-rel")
}

fn relation_snapshot_matches_pin(root: &Path) -> bool {
    let Ok(raw) = fs::read(root.join("pin.json")) else {
        return false;
    };
    if sha256(&raw) != RELATION_PIN_SHA256 {
        return false;
    }
    let pin: Value = serde_json::from_slice(&raw).unwrap();
    pin["source_origin"]["revision"] == RELATION_REVISION
        && pin["source_origin"]["predecessor"] == BASE_REVISION
        && pin["files"]
            .as_object()
            .unwrap()
            .iter()
            .all(|(path, digest)| {
                fs::read(root.join(path))
                    .is_ok_and(|bytes| sha256(&bytes) == digest.as_str().unwrap())
            })
}

#[test]
fn relation_pin_preserves_inherited_bytes_and_declarations() {
    let root = relation_root();
    assert!(relation_snapshot_matches_pin(&root));
    let base: Value =
        serde_json::from_slice(&fs::read(fixture_root().join("pin.json")).unwrap()).unwrap();
    for path in base["files"].as_object().unwrap().keys() {
        assert_eq!(
            fs::read(root.join(path)).unwrap(),
            fs::read(fixture_root().join(path)).unwrap(),
            "{path}"
        );
    }
    let packet: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/relations.json")).unwrap()).unwrap();
    assert_eq!(packet["inherited"]["sha256"], base["sha256"]["interface"]);
    assert_eq!(
        packet["inherited"]["context_digest"],
        base["sha256"]["context"]
    );
    let inherited: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/interface.json")).unwrap()).unwrap();
    let mut known = BTreeMap::new();
    known.insert("inherited:context".to_owned(), Vec::new());
    for item in inherited["derivations"].as_array().unwrap().iter().chain(
        inherited["trusted_tg_reference"]["axioms"]
            .as_array()
            .unwrap(),
    ) {
        known.insert(
            format!("inherited:{}", item["id"].as_str().unwrap()),
            Vec::new(),
        );
    }
    let text = fs::read_to_string(root.join("foundation/src/relations.miz")).unwrap();
    let mut labels = Vec::new();
    for item in packet["declarations"].as_array().unwrap() {
        let label = item["label"].as_str().unwrap();
        let line = text
            .lines()
            .nth(item["line"].as_u64().unwrap() as usize - 1)
            .unwrap();
        assert!(
            line[item["column"].as_u64().unwrap() as usize - 1..].contains(&format!(" {label}:"))
        );
        assert_eq!(item["module"], "evo_foundation.relations");
        assert_eq!(item["path"], "foundation/src/relations.miz");
        assert!(!item["guard"].as_str().unwrap().is_empty());
        labels.push(label.to_owned());
        assert!(
            known
                .insert(
                    label.to_owned(),
                    item["dependencies"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap().to_owned())
                        .collect::<Vec<_>>()
                )
                .is_none()
        );
    }
    let mut source_labels = text
        .lines()
        .filter_map(|line| {
            let words = line.split_whitespace().collect::<Vec<_>>();
            (words.len() > 1 && ["func", "attr", "cluster", "mode"].contains(&words[0]))
                .then(|| words[1].trim_end_matches(':').to_owned())
        })
        .collect::<Vec<_>>();
    labels.sort();
    source_labels.sort();
    assert_eq!(labels, source_labels);
    for item in packet["derivations"].as_array().unwrap() {
        assert!(
            known
                .insert(
                    item["id"].as_str().unwrap().to_owned(),
                    item["premises"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap().to_owned())
                        .collect()
                )
                .is_none()
        );
    }
    // Independently require a closed, acyclic dependency inventory.
    while !known.is_empty() {
        let ready = known
            .iter()
            .filter(|(_, deps)| deps.is_empty())
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        assert!(
            !ready.is_empty(),
            "unresolved or circular prerequisites: {known:?}"
        );
        for id in &ready {
            known.remove(id);
        }
        for deps in known.values_mut() {
            deps.retain(|id| !ready.contains(id));
        }
    }
}

#[test]
fn relation_clients_preserve_original_spans_under_renaming_and_layout() {
    let root = scratch("relation-clients");
    copy_tree(&relation_root(), &root);
    let resolved = packages(&root);
    let package = resolved.values().next().unwrap();
    let path = package.root.join("src/relations.miz");
    let original = fs::read_to_string(&path).unwrap();
    let before = relation_frontend(package);
    let ast = before.ast.unwrap();
    let original_ranges = ast
        .token_nodes()
        .iter()
        .map(|id| {
            let range = ast.node(*id).unwrap().range;
            (range.start, range.end)
        })
        .collect::<Vec<_>>();
    let client = "\ntheorem IntersectionClient: for X, Y being set holds for z being object st z in set_intersection(X,Y) holds z in X by SetIntersectionDef;\ntheorem ApplicationClient: for f being FunctionGraph holds for a being object st a in graph_domain(f) holds ordered_pair(a,graph_value(f,a)) in f by GraphValueDef;\n";
    for suffix in [
        client.to_owned(),
        client.replace('X', "Left").replace('Y', "Right"),
        client.replace(" holds ", "\n  holds\n    "),
    ] {
        let combined = format!("{original}{suffix}");
        fs::write(&path, &combined).unwrap();
        let output = relation_frontend(package);
        assert_eq!(output.source.package_id, before.source.package_id);
        assert_eq!(output.source.module_path, before.source.module_path);
        assert_eq!(output.source.normalized_path, before.source.normalized_path);
        assert_eq!(output.source.source_hash, hash_text(&combined));
        let ast = output.ast.unwrap();
        let ranges = ast
            .token_nodes()
            .iter()
            .map(|id| {
                let range = ast.node(*id).unwrap().range;
                assert_eq!(range.source_id, output.source.source_id);
                (range.start, range.end)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            original_ranges,
            ranges
                .iter()
                .copied()
                .filter(|(start, _)| *start < original.len())
                .collect::<Vec<_>>()
        );
        assert!(
            ranges
                .iter()
                .any(|(start, end)| *start >= original.len() && *end <= combined.len())
        );
    }
    fs::write(path, original).unwrap();
    assert!(relation_snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn relation_set_laws_and_construction_dependencies_remain_guarded() {
    let root = relation_root();
    assert!(relation_snapshot_matches_pin(&root));
    let source = fs::read_to_string(root.join("foundation/src/relations.miz")).unwrap();
    assert_eq!(source.matches("commutativity;").count(), 2);
    assert_eq!(source.matches("idempotence;").count(), 2);
    let packet: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/relations.json")).unwrap()).unwrap();
    let recipe = |id| {
        packet["derivations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == id)
            .unwrap()
    };
    let laws = recipe("elementary_set_laws");
    assert_eq!(
        laws["conclusion"],
        "E subset X; X subset U(X,Y); I(X,Y) subset X; (Z subset X and Z subset Y) implies Z subset I(X,Y); Sub(A,I(B,C)) implies Sub(A,B)"
    );
    for reference in ["XBOOLE_1:2", "XBOOLE_1:7", "XBOOLE_1:17", "XBOOLE_1:19"] {
        assert!(
            laws["reference_items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.as_str().unwrap().starts_with(reference))
        );
    }
    assert_eq!(
        recipe("product_membership")["conclusion"],
        "Mem(K(a,b),C(A,B)) iff Mem(a,A) and Mem(b,B); C(E,B)=E=C(A,E)"
    );
    assert_eq!(
        recipe("union_projection_counterexample")["conclusion"],
        "Sub(U(A,B),C) implies Sub(A,C), while Sub(A,U(B,C)) does not imply Sub(A,B)"
    );
    for id in [
        "set_operation_properties",
        "pair_injective",
        "cartesian_product",
        "projections",
        "relation_construction_scheme",
        "graph_construction_scheme",
        "exact_function_scheme",
        "lambda_scheme",
    ] {
        let item = recipe(id);
        assert!(!item["derivation"].as_str().unwrap().is_empty());
        assert!(!item["premises"].as_array().unwrap().is_empty());
    }
    let refs = packet["correspondence"]["rows"].as_array().unwrap();
    for reference in [
        "XBOOLE_0:def1",
        "XBOOLE_0:def2",
        "XBOOLE_0:def3",
        "XBOOLE_0:def4",
        "TARSKI:def5",
    ] {
        assert!(refs.iter().any(|row| row["reference"] == reference));
    }
    assert!(
        packet["admission"]["excluded"]
            .as_array()
            .unwrap()
            .contains(&json!("XBOOLE_1:23 distributivity"))
    );
}

#[test]
fn relation_function_guards_keep_empty_output_and_codomain_cases_separate() {
    let root = relation_root();
    assert!(relation_snapshot_matches_pin(&root));
    let packet: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/relations.json")).unwrap()).unwrap();
    let declaration = |label| {
        packet["declarations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["label"] == label)
            .unwrap()
    };
    let recipe = |id| {
        packet["derivations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == id)
            .unwrap()
    };
    assert_eq!(
        declaration("PartialGraphDef")["formula"],
        "Part(A,B,f) iff Rel(f) and SV(f) and Sub(D(f),A) and Sub(V(f),B)"
    );
    assert_eq!(
        declaration("QuasiTotalGraphDef")["formula"],
        "Quasi(A,B,f) iff Part(A,B,f) and (B<>E implies D(f)=A) and (B=E implies f=E)"
    );
    assert_eq!(
        declaration("GraphValueDef")["guard"],
        "G_set(f) and Rel(f) and SV(f) and G_object(a)"
    );
    assert_eq!(
        declaration("GraphValueDef")["formula"],
        "G_set(F(f,a)) and (Mem(a,D(f)) implies Mem(K(a,F(f,a)),f)) and (not Mem(a,D(f)) implies F(f,a)=E)"
    );
    assert_eq!(
        declaration("ExactDomainDef")["role"],
        "attribute_definition"
    );
    assert_eq!(
        recipe("exact_domain_exception")["conclusion"],
        "Quasi(A,B,f) and (B=E implies A=E) imply D(f)=A; Quasi(A,E,f) implies f=E and D(f)=E"
    );
    assert_eq!(
        recipe("guarded_output")["conclusion"],
        "Part(A,B,f) and Mem(a,D(f)) implies Mem(F(f,a),B); Quasi(A,B,f) and B<>E and Mem(a,A) imply Mem(F(f,a),B)"
    );
    assert_eq!(
        recipe("quasi_witness")["conclusion"],
        "forall A,B:G_set exists f:G_set Quasi(A,B,f)"
    );
    assert_eq!(
        recipe("empty_output_examples")["conclusion"],
        "there exist f,a,c with Mem(a,D(f)) and F(f,a)=E, and not Mem(c,D(f)) and F(f,c)=E"
    );
    for id in [
        "relation_witness",
        "function_witness",
        "partial_witness",
        "quasi_witness",
        "constant_graph",
        "function_extensionality",
    ] {
        assert!(!recipe(id)["derivation"].as_str().unwrap().is_empty());
    }
    assert_eq!(packet["status"], "reviewed_source_packet_pending_admission");
    for pending in [
        "M-DEF declaration and theorem admission",
        "TG-PIN authenticated TG interface authority",
        "independent Formal certification",
    ] {
        assert!(
            packet["admission"]["pending"]
                .as_array()
                .unwrap()
                .contains(&json!(pending))
        );
    }
}

#[test]
fn relation_pin_refuses_changed_source_context_declarations_and_cargo_inputs() {
    let root = scratch("relation-mutations");
    copy_tree(&relation_root(), &root);
    assert!(relation_snapshot_matches_pin(&root));
    let pin_raw = fs::read(root.join("pin.json")).unwrap();
    let pin: Value = serde_json::from_slice(&pin_raw).unwrap();
    for path in pin["files"].as_object().unwrap().keys() {
        let target = root.join(path);
        let original = fs::read(&target).unwrap();
        fs::remove_file(&target).unwrap();
        assert!(!relation_snapshot_matches_pin(&root), "missing {path}");
        let mut changed = original.clone();
        changed.push(b'\n');
        fs::write(&target, &changed).unwrap();
        assert!(!relation_snapshot_matches_pin(&root), "changed {path}");
        let mut rehashed = pin.clone();
        rehashed["files"][path] = json!(sha256(&changed));
        fs::write(
            root.join("pin.json"),
            serde_json::to_vec(&rehashed).unwrap(),
        )
        .unwrap();
        assert!(
            !relation_snapshot_matches_pin(&root),
            "self-rehashed {path}"
        );
        fs::write(root.join("pin.json"), &pin_raw).unwrap();
        fs::write(target, original).unwrap();
    }
    let path = root.join("foundation/relations.json");
    let original = fs::read(&path).unwrap();
    let packet: Value = serde_json::from_slice(&original).unwrap();
    for mutation in 0..5 {
        let mut changed = packet.clone();
        match mutation {
            0 => changed["declarations"]
                .as_array_mut()
                .unwrap()
                .push(packet["declarations"][0].clone()),
            1 => changed["declarations"][0]["line"] = json!(0),
            2 => changed["inherited"]["context_digest"] = json!("foreign"),
            3 => changed["derivations"][0]["premises"] = json!([]),
            _ => {
                changed["declarations"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|v| v["label"] == "QuasiTotalGraphDef")
                    .unwrap()["formula"] = json!("D(f)=A")
            }
        }
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(!relation_snapshot_matches_pin(&root));
    }
    fs::write(path, original).unwrap();
    assert!(relation_snapshot_matches_pin(&root));
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let lock = fs::read(root.join("Cargo.lock")).unwrap();
    assert!(read_cargo_workspace(&workspace, &"9.9.9".parse().unwrap()).is_err());
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
    fs::remove_file(root.join("Cargo.lock")).unwrap();
    assert!(read_cargo_workspace(&workspace, &"0.1.0".parse().unwrap()).is_err());
    assert!(!root.join("Cargo.lock").exists());
    fs::write(root.join("Cargo.lock"), &lock).unwrap();
    let manifest = fs::read_to_string(root.join("foundation/Cargo.toml")).unwrap();
    fs::write(
        root.join("foundation/Cargo.toml"),
        manifest.replace("version = \"0.1.0\"", "version = \"0.2.0\""),
    )
    .unwrap();
    assert!(read_cargo_workspace(&workspace, &"0.1.0".parse().unwrap()).is_err());
    assert_eq!(fs::read(root.join("Cargo.lock")).unwrap(), lock);
    fs::write(root.join("foundation/Cargo.toml"), manifest).unwrap();
    let expected = packages(&root).keys().next().unwrap().clone();
    copy_tree(&root.join("foundation"), &root.join("foreign"));
    fs::create_dir_all(root.join("probe/src")).unwrap();
    fs::write(root.join("probe/src/lib.rs"), "").unwrap();
    fs::write(root.join("probe/src/main.miz"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['probe']\nexclude=['foundation','foreign']\nresolver='3'\n",
    )
    .unwrap();
    for (alias, target) in [
        ("first", "foundation"),
        ("renamed", "foundation"),
        ("renamed", "foreign"),
    ] {
        fs::write(root.join("probe/Cargo.toml"), format!("[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n{alias}={{package='evo_foundation',path='../{target}'}}\n")).unwrap();
        refresh_local_lock(&root);
        let resolved = packages(&root);
        let probe = resolved
            .iter()
            .find(|(key, _)| key.name == "probe")
            .unwrap()
            .1;
        assert_eq!(
            probe.dependencies[alias] == expected,
            target == "foundation"
        );
        assert!(!relation_snapshot_matches_pin(&root));
    }
    fs::remove_dir_all(root).unwrap();
}

fn relation_frontend(
    package: &CargoPackage,
) -> mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst> {
    let path = package.root.join("src/relations.miz");
    let output = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&package.root)),
        NoImports,
        MizarParserSeam,
    )
    .run(
        SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "02".repeat(32)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: package.package_id.clone(),
                module_path: ModulePath::new("relations"),
                normalized_path: normalize_source_path(&package.root, &path).unwrap(),
                edition: package.edition.clone(),
                origin: SourceOriginInput::Disk { path: path.clone() },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    output
}

#[test]
fn relation_source_reaches_locked_cargo_session_and_frontend_deterministically() {
    let root = relation_root();
    let resolved = packages(&root);
    assert_eq!(resolved, packages(&root));
    assert_eq!(resolved.len(), 1);
    let package = resolved.values().next().unwrap();
    assert!(package.dependencies.is_empty());
    assert_eq!(
        package.package_id.as_str(),
        resolved.keys().next().unwrap().source
    );
    assert_eq!(
        package
            .files
            .iter()
            .map(|f| f.source_relative_path.as_str())
            .collect::<Vec<_>>(),
        ["relations.miz", "subset.miz", "truth.miz"]
    );
    let path = package.root.join("src/relations.miz");
    let original = fs::read_to_string(&path).unwrap();
    let mut observed = Vec::new();
    for _ in 0..2 {
        let output = relation_frontend(package);
        assert_eq!(output.source.source_text.as_ref(), original);
        assert_eq!(output.source.source_hash, hash_text(&original));
        assert_eq!(output.source.package_id, package.package_id);
        assert_eq!(output.source.edition, package.edition);
        assert_eq!(
            output.source.normalized_path,
            normalize_source_path(&package.root, &path).unwrap()
        );
        assert_eq!(output.source.module_path.as_str(), "relations");
        assert_eq!(output.source.origin, SourceOrigin::Disk);
        let ast = output.ast.unwrap();
        let ranges = ast
            .token_nodes()
            .iter()
            .map(|id| {
                let range = ast.node(*id).unwrap().range;
                assert_eq!(range.source_id, output.source.source_id);
                (range.start, range.end)
            })
            .collect::<Vec<_>>();
        assert!(!ranges.is_empty());
        observed.push((output.source.source_hash, ranges));
    }
    assert_eq!(observed[0], observed[1]);
}

fn refresh_local_lock(root: &Path) {
    let output = std::process::Command::new(env!("CARGO"))
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

struct NoImports;
impl LexicalSummaryProvider for NoImports {
    fn resolve_imports(
        &self,
        _request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

#[test]
fn locked_base_and_session_bytes_are_repeated_with_official_provenance() {
    let root = fixture_root();
    assert!(snapshot_matches_pin(&root));
    let pin: Value = serde_json::from_slice(&fs::read(root.join("pin.json")).unwrap()).unwrap();
    assert_eq!(pin["files"].as_object().unwrap().len(), 8);
    let resolved = packages(&root);
    assert_eq!(resolved, packages(&root));
    assert_eq!(resolved.len(), 1);
    let (key, package) = resolved.first_key_value().unwrap();
    assert_eq!(
        (&key.name[..], key.version.to_string()),
        ("evo_foundation", "0.1.0".into())
    );
    assert_eq!(key.source, package.package_id.as_str());
    assert_eq!(package.edition.as_str(), "2025");
    assert!(package.dependencies.is_empty());
    assert_eq!(
        package
            .files
            .iter()
            .map(|f| f.source_relative_path.as_str())
            .collect::<Vec<_>>(),
        ["subset.miz", "truth.miz"]
    );
    let mut repeated = Vec::new();
    for _ in 0..2 {
        let inputs = package
            .files
            .iter()
            .map(|file| {
                let path = package.root.join(&file.normalized_path);
                (
                    DiskSourceLoader::new(&package.root),
                    SourceInput {
                        package_id: package.package_id.clone(),
                        module_path: ModulePath::new(
                            file.source_relative_path.trim_end_matches(".miz"),
                        ),
                        normalized_path: normalize_source_path(&package.root, &path).unwrap(),
                        edition: package.edition.clone(),
                        origin: SourceOriginInput::Disk { path },
                    },
                )
            })
            .collect();
        let (_, _lease, loaded) = SnapshotRegistry::new()
            .load_snapshot(
                InMemorySessionIdAllocator::new().next_request_id().unwrap(),
                (
                    WorkspaceRoot::new(root.to_str().unwrap()),
                    vec![],
                    hash_text(&fs::read_to_string(root.join("Cargo.lock")).unwrap()),
                    ToolchainInfo::new("0.1.0"),
                    hash_text(&fs::read_to_string(root.join("Cargo.toml")).unwrap()),
                ),
                inputs,
            )
            .unwrap();
        assert_eq!(loaded.len(), 2);
        for ((source, _), file) in loaded.iter().zip(&package.files) {
            let path = package.root.join(&file.normalized_path);
            let bytes = fs::read(&path).unwrap();
            assert_eq!(source.text.as_bytes(), bytes);
            assert_eq!(
                source.source_hash,
                hash_text(std::str::from_utf8(&bytes).unwrap())
            );
            assert_eq!(source.package_id, package.package_id);
            assert_eq!(
                source.normalized_path,
                normalize_source_path(&package.root, &path).unwrap()
            );
            assert_eq!(
                source.module_path.as_str(),
                file.source_relative_path.trim_end_matches(".miz")
            );
            assert_eq!(source.edition, package.edition);
            assert_eq!(source.origin, SourceOrigin::Disk);
        }
        repeated.push(
            loaded
                .into_iter()
                .map(|(s, _)| {
                    (
                        s.text,
                        s.source_hash,
                        s.package_id,
                        s.module_path,
                        s.normalized_path,
                        s.edition,
                        s.origin,
                    )
                })
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(repeated[0], repeated[1]);
}

#[test]
fn actual_clients_parse_at_the_original_package_module_and_path() {
    let root = scratch("clients");
    let resolved = packages(&root);
    let package = resolved.values().next().unwrap();
    for (module, client) in [
        (
            "subset",
            "\ntheorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;\n",
        ),
        (
            "truth",
            "\ndefinition\n  let b be Boolean;\n  terminating algorithm IdentityBool: identity_bool(b) -> Boolean\n    ensures result = b\n  do\n    return b;\n  end;\nend;\n",
        ),
    ] {
        let path = package.root.join(format!("src/{module}.miz"));
        let original = fs::read_to_string(&path).unwrap();
        let combined = format!("{original}{client}");
        let mut outputs = Vec::new();
        for text in [&original, &combined] {
            fs::write(&path, text).unwrap();
            let output = Frontend::new(
                FrontendSourceLoader::new(DiskSourceLoader::new(&package.root)),
                NoImports,
                MizarParserSeam,
            )
            .run(
                SourceUnitRequest {
                    snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                        "mizar-session-build-snapshot-v1:{}",
                        "01".repeat(32)
                    ))
                    .unwrap(),
                    input: SourceInput {
                        package_id: package.package_id.clone(),
                        module_path: ModulePath::new(module),
                        normalized_path: normalize_source_path(&package.root, &path).unwrap(),
                        edition: package.edition.clone(),
                        origin: SourceOriginInput::Disk { path: path.clone() },
                    },
                },
                &InMemorySessionIdAllocator::new(),
            )
            .unwrap();
            assert!(
                output.diagnostics.is_empty(),
                "{module} actual-client grammar: {:?}; tokens: {:?}",
                output.diagnostics,
                output.tokens
            );
            let ast = output.ast.as_ref().unwrap();
            assert_eq!(ast.source_id, output.source.source_id);
            assert!(
                ast.token_nodes()
                    .iter()
                    .all(|id| ast.node(*id).unwrap().range.source_id == output.source.source_id)
            );
            assert_eq!(output.source.source_hash, hash_text(text));
            outputs.push(output);
        }
        let (before, after) = (&outputs[0], &outputs[1]);
        assert_eq!(before.source.package_id, after.source.package_id);
        assert_eq!(before.source.module_path, after.source.module_path);
        assert_eq!(before.source.normalized_path, after.source.normalized_path);
        assert_eq!(before.source.edition, after.source.edition);
        assert_ne!(before.source.source_hash, after.source.source_hash);
        let before_ast = before.ast.as_ref().unwrap();
        let after_ast = after.ast.as_ref().unwrap();
        let before_ranges = before_ast
            .token_nodes()
            .iter()
            .map(|id| before_ast.node(*id).unwrap().range)
            .collect::<Vec<_>>();
        let after_ranges = after_ast
            .token_nodes()
            .iter()
            .map(|id| after_ast.node(*id).unwrap().range)
            .collect::<Vec<_>>();
        assert_eq!(
            before_ranges
                .iter()
                .map(|r| (r.start, r.end))
                .collect::<Vec<_>>(),
            after_ranges
                .iter()
                .filter(|r| r.start < original.len())
                .map(|r| (r.start, r.end))
                .collect::<Vec<_>>()
        );
        assert!(
            after_ranges
                .iter()
                .any(|r| r.start >= original.len() && r.end <= combined.len())
        );
        fs::write(&path, original).unwrap();
    }
    assert!(snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn golden_source_pin_refuses_missing_changed_and_stale_inputs() {
    let root = scratch("mutations");
    let pin_bytes = fs::read(root.join("pin.json")).unwrap();
    let pin: Value = serde_json::from_slice(&pin_bytes).unwrap();
    for path in pin["files"].as_object().unwrap().keys() {
        let target = root.join(path);
        let original = fs::read(&target).unwrap();
        fs::remove_file(&target).unwrap();
        assert!(!snapshot_matches_pin(&root), "missing {path}");
        let mut changed = original.clone();
        changed.push(b'\n');
        fs::write(&target, &changed).unwrap();
        assert!(!snapshot_matches_pin(&root), "changed {path}");
        let mut rehashed = pin.clone();
        rehashed["files"][path] = json!(sha256(&changed));
        fs::write(
            root.join("pin.json"),
            serde_json::to_vec(&rehashed).unwrap(),
        )
        .unwrap();
        assert!(!snapshot_matches_pin(&root), "self-rehashed {path}");
        fs::write(root.join("pin.json"), &pin_bytes).unwrap();
        fs::write(target, original).unwrap();
    }
    let path = root.join("foundation/interface.json");
    let raw = fs::read(&path).unwrap();
    let packet: Value = serde_json::from_slice(&raw).unwrap();
    for mutation in 0..4 {
        let mut changed = packet.clone();
        match mutation {
            0 => changed["declarations"]
                .as_array_mut()
                .unwrap()
                .push(packet["declarations"][0].clone()),
            1 => changed["declarations"][0]["line"] = json!(99),
            2 => changed["declarations"][0]["atoms"][0]["sign"] = json!("negative"),
            _ => changed["context"]["processor_revision"] = json!("foreign"),
        }
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(!snapshot_matches_pin(&root));
    }
    fs::write(path, raw).unwrap();
    assert!(snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn cargo_aliases_retain_identity_but_foreign_targets_and_extra_edges_do_not() {
    let root = scratch("cargo");
    copy_tree(&root.join("foundation"), &root.join("foreign"));
    fs::create_dir_all(root.join("probe/src")).unwrap();
    fs::write(root.join("probe/src/lib.rs"), "").unwrap();
    fs::write(root.join("probe/src/main.miz"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['probe']\nexclude=['foundation','foreign','extra']\nresolver='3'\n",
    )
    .unwrap();
    let header = "[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n";
    let mut baseline = None;
    for alias in ["first", "renamed"] {
        fs::write(
            root.join("probe/Cargo.toml"),
            format!("{header}{alias}={{package='evo_foundation',path='../foundation'}}\n"),
        )
        .unwrap();
        refresh_local_lock(&root);
        let resolved = packages(&root);
        let probe = resolved.iter().find(|(k, _)| k.name == "probe").unwrap().1;
        assert_eq!(probe.files.len(), 1);
        assert_eq!(probe.dependencies.len(), 1);
        let key = &probe.dependencies[alias];
        assert_eq!(resolved[key].package_id.as_str(), key.source);
        if let Some(previous) = &baseline {
            assert_eq!(previous, key);
        }
        baseline = Some(key.clone());
    }
    let baseline = baseline.unwrap();
    for version in ["0.1.0", "0.2.0"] {
        let manifest = fs::read_to_string(root.join("foundation/Cargo.toml")).unwrap();
        fs::write(
            root.join("foreign/Cargo.toml"),
            manifest.replace("version = \"0.1.0\"", &format!("version = \"{version}\"")),
        )
        .unwrap();
        fs::write(
            root.join("probe/Cargo.toml"),
            format!("{header}renamed={{package='evo_foundation',path='../foreign'}}\n"),
        )
        .unwrap();
        refresh_local_lock(&root);
        let resolved = packages(&root);
        let probe = resolved.iter().find(|(k, _)| k.name == "probe").unwrap().1;
        let key = &probe.dependencies["renamed"];
        assert_eq!(key.name, baseline.name);
        assert_eq!(key.version.to_string(), version);
        assert_ne!(key, &baseline);
        assert_ne!(key.source, baseline.source);
        assert!(!snapshot_matches_pin(&root));
    }
    fs::create_dir_all(root.join("extra/src")).unwrap();
    fs::write(root.join("extra/src/lib.rs"), "").unwrap();
    fs::write(root.join("extra/src/main.miz"), "").unwrap();
    fs::write(
        root.join("extra/Cargo.toml"),
        "[package]\nname='extra'\nversion='0.1.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write(
        root.join("foundation/Cargo.toml"),
        format!(
            "{}\n[dependencies]\nextra={{path='../extra'}}\n",
            fs::read_to_string(root.join("foundation/Cargo.toml")).unwrap()
        ),
    )
    .unwrap();
    fs::write(
        root.join("probe/Cargo.toml"),
        format!("{header}renamed={{package='evo_foundation',path='../foundation'}}\n"),
    )
    .unwrap();
    refresh_local_lock(&root);
    let resolved = packages(&root);
    let base = &resolved[&baseline];
    assert_eq!(base.dependencies.len(), 1);
    assert_eq!(base.dependencies["extra"].name, "extra");
    assert!(!snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_stale_valid_lock_and_release_mismatch_refuse_without_rewriting() {
    let root = scratch("locks");
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let path = root.join("Cargo.lock");
    let original = fs::read(&path).unwrap();
    assert_eq!(packages(&root).len(), 1);
    assert!(
        read_cargo_workspace(&workspace, &"9.9.9".parse().unwrap())
            .unwrap_err()
            .contains("requires Mizar")
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    fs::remove_file(&path).unwrap();
    assert!(read_cargo_workspace(&workspace, &"0.1.0".parse().unwrap()).is_err());
    assert!(!path.exists());
    fs::write(&path, &original).unwrap();
    let manifest = root.join("foundation/Cargo.toml");
    let text = fs::read_to_string(&manifest).unwrap();
    fs::write(
        manifest,
        text.replace("version = \"0.1.0\"", "version = \"0.2.0\""),
    )
    .unwrap();
    let error = read_cargo_workspace(&workspace, &"0.1.0".parse().unwrap()).unwrap_err();
    assert!(error.contains("cargo metadata failed"), "{error}");
    assert_eq!(fs::read(&path).unwrap(), original);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn reviewed_correspondence_keeps_tg_ordinals_boolean_and_edition_boundaries() {
    let root = scratch("correspondence");
    assert!(snapshot_matches_pin(&root));
    let path = root.join("foundation/interface.json");
    let raw = fs::read(&path).unwrap();
    let packet: Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(packet["certification_reference"]["mizar"], "8.1.15");
    assert_eq!(packet["certification_reference"]["mml"], "5.94.1493");
    assert_eq!(packet["mml_reference"]["release"], "8.1.15_5.106.1517");
    assert_eq!(
        packet["mml_reference"]["repository_revision"],
        "71bdc7d6979c9caf7163af3415418218689c31dd"
    );
    assert_eq!(
        packet["formal_reference"]["repository_revision"],
        "17616255f9ab56e7e230ecc6f3c26bc1ef07a215"
    );
    assert_eq!(
        packet["formal_reference"]["historical_mml"]["release"],
        "7.13.01_4.181.1147"
    );
    assert_eq!(packet["context"]["primitive"]["id"], "miz_core.in");
    assert_eq!(packet["context"]["primitive"]["sign"], "positive");
    assert_eq!(packet["context"]["primitive"]["operand_map"], json!([0, 1]));
    assert_eq!(packet["context"]["static_types"][0]["id"], "object");
    assert_eq!(packet["context"]["static_types"][1]["id"], "set");
    let declarations = packet["declarations"].as_array().unwrap();
    assert_eq!(
        declarations
            .iter()
            .map(|d| d["label"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "SubsetDef",
            "TruthValueDef",
            "TruthValueExists",
            "BooleanDef"
        ]
    );
    for declaration in declarations {
        let source = fs::read_to_string(root.join(declaration["path"].as_str().unwrap())).unwrap();
        let line = source
            .lines()
            .nth(declaration["line"].as_u64().unwrap() as usize - 1)
            .unwrap();
        assert_eq!(
            line.len() - line.trim_start().len(),
            declaration["column"].as_u64().unwrap() as usize - 1
        );
        assert!(line.contains(declaration["label"].as_str().unwrap()));
    }
    assert_eq!(declarations[0]["guard"], "G_set(X) and G_set(Y)");
    let atoms = &declarations[0]["atoms"];
    for (index, operand) in ["X", "Y"].iter().enumerate() {
        assert_eq!(atoms[index]["root"], "miz_core.in");
        assert_eq!(atoms[index]["sign"], "positive");
        assert_eq!(atoms[index]["operands"], json!(["x", operand]));
    }
    assert_eq!(declarations[2]["inactive_during"], json!(["truth_witness"]));
    assert_eq!(declarations[2]["activation_after"], "truth_witness");
    let derivations = packet["derivations"].as_array().unwrap();
    let by_id = |id: &str| derivations.iter().find(|n| n["id"] == id).unwrap();
    for (id, premises) in [
        ("empty_exists", json!(["existing_set", "separation"])),
        ("empty_unique", json!(["empty_exists", "extensionality"])),
        ("zero", json!(["empty_unique"])),
        ("one", json!(["singleton", "zero"])),
        (
            "boolean_pair",
            json!(["pair", "extensionality", "zero", "one"]),
        ),
        (
            "truth_witness",
            json!(["truth_attribute", "zero", "equality_logic"]),
        ),
        (
            "boolean_correspondence",
            json!(["boolean_mode", "boolean_pair", "truth_attribute"]),
        ),
    ] {
        assert_eq!(by_id(id)["premises"], premises);
    }
    assert_eq!(by_id("zero")["conclusion"], "z=e; forall x not Mem(x,z)");
    assert_eq!(
        by_id("one")["conclusion"],
        "o=s; forall x (Mem(x,o) iff x=z)"
    );
    assert_eq!(
        by_id("literal_targets")["conclusion"],
        "target false=z=0; target true=o=1; each satisfies the full object/truth guard"
    );
    // Packet ordering: each derived premise is earlier; TG/logical roots are explicit.
    let mut seen = packet["trusted_tg_reference"]["axioms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    seen.extend(["nonempty_fol", "equality_logic", "numerals_requirement"]);
    for node in derivations {
        assert!(
            node["premises"]
                .as_array()
                .unwrap()
                .iter()
                .all(|p| seen.contains(p.as_str().unwrap()))
        );
        assert!(seen.insert(node["id"].as_str().unwrap()));
    }
    assert_eq!(
        packet["formal_reference"]["forbidden_mapping"],
        "fol_false is a formula AST encoding, never Boolean false"
    );
    assert_eq!(packet["boundaries"]["proof_acceptance"], false);
    assert_eq!(
        packet["boundaries"]["independent_checked_certification"],
        false
    );
    for mutation in 0..5 {
        let mut changed = packet.clone();
        match mutation {
            0 => changed["declarations"][0]["atoms"][0]["sign"] = json!("negative"),
            1 => changed["declarations"][0]["atoms"]
                .as_array_mut()
                .unwrap()
                .swap(0, 1),
            _ => {
                let node = changed["derivations"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|n| n["id"] == "literal_targets")
                    .unwrap();
                match mutation {
                    2 => node["conclusion"] = json!("target false=o=1; target true=z=0"),
                    3 => node["premises"] = json!(["truth_attribute"]),
                    _ => node["premises"] = json!(["literal_targets"]),
                }
            }
        }
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(!snapshot_matches_pin(&root));
    }
    fs::write(path, raw).unwrap();
    assert!(snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn numeric_inventory_retains_one_owner_and_exact_declaration_coordinates() {
    let root = numeric_fixture_root();
    assert!(numeric_snapshot_matches_pin(&root));
    let packet: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/numeric-interface.json")).unwrap())
            .unwrap();
    assert_eq!(packet["ownership"]["package"], "evo_foundation");
    assert_eq!(packet["ownership"]["version"], "0.1.0");
    assert_eq!(packet["ownership"]["module"], "evo_foundation.numeric");
    assert_eq!(packet["predecessor"]["revision"], BASE_REVISION);
    assert_eq!(
        packet["predecessor"]["interface_sha256"],
        sha256(&fs::read(root.join("foundation/interface.json")).unwrap())
    );
    let inherited: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/interface.json")).unwrap()).unwrap();
    assert_eq!(
        packet["predecessor"]["context_digest"],
        inherited["context_digest"]["value"]
    );
    let source_record = &packet["source_files"][0];
    assert_eq!(packet["source_files"].as_array().unwrap().len(), 1);
    let source = fs::read_to_string(root.join(source_record["path"].as_str().unwrap())).unwrap();
    assert_eq!(source_record["bytes"], source.len());
    assert_eq!(source_record["sha256"], sha256(source.as_bytes()));
    assert_eq!(source_record["imports"], json!([]));
    assert_eq!(source_record["implicit_prelude"], json!(["miz_core"]));
    let declarations = packet["declarations"].as_array().unwrap();
    assert_eq!(
        declarations
            .iter()
            .map(|d| d["label"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "NumericPairDef",
            "NumericNatDef",
            "NumericNatExists",
            "NumericNatMode",
            "NumericSuccDef",
            "NumericNatAddDef",
            "NumericNatMulDef",
            "NumericNatSubDef",
            "NumericNatLeDef",
            "NumericIntegerDef",
            "NumericIntegerExists",
            "NumericIntegerMode",
            "NumericIntPartsDef",
            "NumericIntNegDef",
            "NumericIntAddDef",
            "NumericIntSubDef",
            "NumericIntMulDef",
            "NumericIntLeDef",
            "NumericFromNatDef",
            "NumericToNatDef",
        ]
    );
    let mut names = std::collections::BTreeSet::new();
    for declaration in declarations {
        assert!(names.insert(declaration["name"].as_str().unwrap()));
        assert_eq!(
            declaration["arity"],
            declaration["parameters"].as_array().unwrap().len()
        );
        assert!(!declaration["full_input_guard"].as_str().unwrap().is_empty());
        let line = source
            .lines()
            .nth(declaration["line"].as_u64().unwrap() as usize - 1)
            .unwrap();
        let column = declaration["column"].as_u64().unwrap() as usize - 1;
        let keyword = match declaration["kind"].as_str().unwrap() {
            "functor" => "func",
            "attribute" => "attr",
            "mode" => "mode",
            "predicate" => "pred",
            "existence_registration" => "cluster",
            other => panic!("unexpected numeric declaration kind {other}"),
        };
        assert!(line[column..].starts_with(&format!(
            "{keyword} {}:",
            declaration["label"].as_str().unwrap()
        )));
    }
}

#[test]
fn numeric_source_gate_refuses_missing_changed_and_self_rehashed_inputs() {
    let root = scratch_from(&numeric_fixture_root(), "numeric-mutations");
    assert!(numeric_snapshot_matches_pin(&root));
    let raw_pin = fs::read(root.join("pin.json")).unwrap();
    let pin: Value = serde_json::from_slice(&raw_pin).unwrap();
    for path in pin["files"].as_object().unwrap().keys() {
        let target = root.join(path);
        let original = fs::read(&target).unwrap();
        fs::remove_file(&target).unwrap();
        assert!(!numeric_snapshot_matches_pin(&root), "missing {path}");
        let mut changed = original.clone();
        changed.push(b'\n');
        fs::write(&target, &changed).unwrap();
        assert!(!numeric_snapshot_matches_pin(&root), "changed {path}");
        let mut rehashed = pin.clone();
        rehashed["files"][path] = json!(sha256(&changed));
        fs::write(
            root.join("pin.json"),
            serde_json::to_vec(&rehashed).unwrap(),
        )
        .unwrap();
        assert!(!numeric_snapshot_matches_pin(&root), "self-rehashed {path}");
        fs::write(root.join("pin.json"), &raw_pin).unwrap();
        fs::write(target, original).unwrap();
    }
    fs::remove_file(root.join("pin.json")).unwrap();
    assert!(!numeric_snapshot_matches_pin(&root));
    fs::write(root.join("pin.json"), raw_pin).unwrap();
    assert!(numeric_snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn numeric_source_gate_refuses_a_second_domain_and_incompatible_predecessor() {
    let root = scratch_from(&numeric_fixture_root(), "numeric-domain");
    assert!(numeric_snapshot_matches_pin(&root));
    let second = root.join("foundation/src/second_numeric.miz");
    fs::copy(root.join("foundation/src/numeric.miz"), &second).unwrap();
    assert!(
        !numeric_snapshot_matches_pin(&root),
        "unlisted second numeric owner"
    );
    fs::remove_file(second).unwrap();
    let pin_path = root.join("pin.json");
    let raw_pin = fs::read(&pin_path).unwrap();
    let pin: Value = serde_json::from_slice(&raw_pin).unwrap();
    for (section, field) in [
        ("source_origin", "revision"),
        ("source_origin", "package"),
        ("source_origin", "version"),
        ("predecessor", "revision"),
    ] {
        let mut changed = pin.clone();
        changed[section][field] = json!("foreign");
        fs::write(&pin_path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(!numeric_snapshot_matches_pin(&root), "{section}.{field}");
    }
    fs::write(&pin_path, raw_pin).unwrap();
    let manifest_path = root.join("foundation/Cargo.toml");
    let manifest = fs::read_to_string(&manifest_path).unwrap();
    for changed in [
        manifest.replace("version = \"0.1.0\"", "version = \"0.2.0\""),
        format!("{manifest}\n[dependencies]\nforeign = {{ path = '../foreign' }}\n"),
    ] {
        fs::write(&manifest_path, changed).unwrap();
        assert!(!numeric_snapshot_matches_pin(&root));
    }
    fs::write(manifest_path, manifest).unwrap();
    assert!(numeric_snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn numeric_mathematical_packet_keeps_exact_signed_cases_and_conversion_guards() {
    let root = numeric_fixture_root();
    assert!(numeric_snapshot_matches_pin(&root));
    let packet: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/numeric-interface.json")).unwrap())
            .unwrap();
    assert_eq!(packet["assumptions"]["new_axioms"], json!([]));
    assert_eq!(
        packet["derivations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "pair",
            "nat_characterization",
            "nat_induction",
            "nat_collection",
            "successor",
            "finite_graph_extension",
            "nat_arithmetic",
            "negative_disjointness",
            "signed_normalization",
            "integer_operations",
            "conversions",
        ]
    );
    let rows = packet["sign_examples"]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 9);
    for (row, (x, y)) in rows.iter().zip(
        [-2, 0, 3]
            .into_iter()
            .flat_map(|x| [-5, 0, 7].into_iter().map(move |y| (x, y))),
    ) {
        assert_eq!(
            row,
            &json!({"x":x,"y":y,"add":x+y,"sub":x-y,"mul":x*y,"le":x<=y})
        );
    }
    // Independently check the packet's decimal magnitude; no native execution is claimed.
    let mut digits = vec![1_u8];
    for _ in 0..130 {
        let mut carry = 0;
        for digit in &mut digits {
            let doubled = *digit * 2 + carry;
            *digit = doubled % 10;
            carry = doubled / 10;
        }
        if carry != 0 {
            digits.push(carry);
        }
    }
    let mut carry = 1;
    for digit in &mut digits {
        let sum = *digit + carry;
        *digit = sum % 10;
        carry = sum / 10;
    }
    if carry != 0 {
        digits.push(carry);
    }
    let decimal = digits
        .iter()
        .rev()
        .map(|d| char::from(b'0' + d))
        .collect::<String>();
    assert_eq!(packet["large_examples"]["magnitude_decimal"], decimal);
    let declarations = packet["declarations"].as_array().unwrap();
    let inverse = declarations
        .iter()
        .find(|d| d["label"] == "NumericToNatDef")
        .unwrap();
    assert_eq!(inverse["full_input_guard"], "Integer(z) and (Nat(z))");
    let subtraction = declarations
        .iter()
        .find(|d| d["label"] == "NumericNatSubDef")
        .unwrap();
    assert_eq!(
        subtraction["full_input_guard"],
        "Nat(a) and Nat(b) and (b = a or Mem(b,a))"
    );
    assert_eq!(
        packet["representations"]["Nat"]["validity"],
        "v>=0, with no machine maximum"
    );
    assert_eq!(
        packet["formal_reference"]["revision"],
        "17616255f9ab56e7e230ecc6f3c26bc1ef07a215"
    );
    assert_eq!(
        packet["formal_reference"]["integer_blob"],
        "3054b0443ee43fb34824deeecd255f34d8d90df7"
    );
    for key in [
        "proof_acceptance",
        "authenticated_interface",
        "coverage_credit",
        "native_available",
    ] {
        assert_eq!(packet["boundaries"][key], false, "{key}");
    }
    assert_eq!(packet["boundaries"]["additional_dependencies"], json!([]));
}

#[test]
fn numeric_source_gate_refuses_stale_coordinates_and_incompatible_representations() {
    let root = scratch_from(&numeric_fixture_root(), "numeric-correspondence");
    let path = root.join("foundation/numeric-interface.json");
    let raw = fs::read(&path).unwrap();
    let packet: Value = serde_json::from_slice(&raw).unwrap();
    let mutations = [
        (vec!["predecessor", "context_digest"], json!("foreign")),
        (
            vec!["guard_expansion", "zero"],
            json!("a fresh numeric zero"),
        ),
        (
            vec!["guard_expansion", "K"],
            json!("a second pair definition"),
        ),
        (
            vec!["representations", "Integer", "identity"],
            json!("u64 wrapping"),
        ),
        (
            vec!["representations", "Integer", "alpha"],
            json!("approximate Real"),
        ),
        (
            vec!["representations", "Nat", "validity"],
            json!("all signed values"),
        ),
        (vec!["boundaries", "native_available"], json!(true)),
    ];
    assert!(numeric_snapshot_matches_pin(&root));
    for (keys, value) in mutations {
        let mut changed = packet.clone();
        let mut target = &mut changed;
        for key in keys {
            target = &mut target[key];
        }
        *target = value;
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(!numeric_snapshot_matches_pin(&root));
    }
    for mutation in 0..4 {
        let mut changed = packet.clone();
        match mutation {
            0 => changed["declarations"]
                .as_array_mut()
                .unwrap()
                .push(packet["declarations"][0].clone()),
            1 => changed["declarations"][0]["line"] = json!(99),
            2 => changed["representations"]["operations"][2]["complete_guard"] = json!("true"),
            _ => changed["guard_expansion"]["Integer"] = json!("Nat or K(0,n), including n=0"),
        }
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(!numeric_snapshot_matches_pin(&root));
    }
    fs::write(path, raw).unwrap();
    assert!(numeric_snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}
