use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use mizar_build::planner::{CargoPackage, CargoPackageKey, read_cargo_workspace};
use mizar_codegen::nat_sequence;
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
use rug::Integer;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

// Independently fixed after comparison with the local Base Git candidate's eight blobs.
// These are content gates, not a declaration or proof acceptance algorithm.
const PIN_SHA256: &str = "b69d167954155878da22d957c543b4f783d6b02b91c2827b0b8c9ca9b19e09c5";
const BASE_REVISION: &str = "173426c29117f8e0931cf5eadb45036711a680c7";
const BASE_2026_PIN_SHA256: &str =
    "6e88a02c464f7a0d9455853f566837dd19cb975d1ffa13cb7d44a2a9f9834cce";
const BASE_2026_REVISION: &str = "28693cac0365e472edeb4df3bbafebd4080bfffb";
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

fn foundation_2026_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/x-base2026")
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

#[test]
fn processor_builtin_tg_reproduces_the_owner_approved_canonical_record() {
    use mizar_artifact::store::{canonical_json_bytes, parse_canonical_json_bytes};
    use mizar_resolve::resolved_ast::builtin_tg_interface;

    let (record, digest) = builtin_tg_interface().expect("approved processor builtin");
    let proposal = include_str!("../../../doc/design/spec_32_tg_membership.md")
        .split_once("```json\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let approved: Value = serde_json::from_str(proposal).unwrap();
    assert_eq!(
        format!("{}\n", serde_json::to_string(&approved).unwrap()),
        record
    );
    assert_eq!(record.len(), 3830);
    assert_eq!(
        sha256(record.as_bytes()),
        "4b54bff68bee5a36a2b0ab95c0666b9f5886680c6f8ebabdd2896e20def9f468"
    );
    assert_eq!(
        digest.to_lower_hex(),
        "e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335"
    );
    let parsed = parse_canonical_json_bytes(record.as_bytes(), "processor builtin TG").unwrap();
    assert_eq!(canonical_json_bytes(&parsed), record.as_bytes());
    let value: Value = serde_json::from_str(record).unwrap();
    assert_eq!(value["edition"], "2026");
    assert_eq!(value["module"], "core");
    assert_eq!(
        value["declarations"]["in"]["arguments"],
        json!(["object", "set"])
    );
    assert_eq!(value["basis"].as_object().unwrap().len(), 6);
}

#[test]
fn processor_builtin_tg_refuses_changed_semantic_record_digests() {
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_session::{Hash, domain_hasher};

    let (record, _) = builtin_tg_interface().unwrap();
    let value: Value = serde_json::from_str(record).unwrap();
    for section in [None, Some("declarations"), Some("basis")] {
        let fields = section
            .map_or(&value, |key| &value[key])
            .as_object()
            .unwrap();
        for key in fields.keys() {
            let mut changed = value.clone();
            let target = match section {
                None => &mut changed,
                Some(key) => &mut changed[key],
            };
            target[key] = Value::Null;
            let bytes = format!("{}\n", serde_json::to_string(&changed).unwrap());
            let mut hasher = domain_hasher("mizar/tg-interface/v1");
            hasher.update(bytes.as_bytes());
            let digest = Hash::from_bytes(*hasher.finalize().as_bytes());
            assert!(
                TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").is_none(),
                "changed {section:?}/{key}"
            );
        }
    }
    // Hash raw mutations: callers supply a digest, not a replacement record.
    let changed_records = [
        ("2026", "2025"),
        ("core", "ordinary"),
        ("member(x,A)", "member(A,x)"),
        (
            "\"arguments\":[\"object\",\"set\"]",
            "\"arguments\":[\"set\",\"object\"]",
        ),
        ("\"guard\":\"true\"", "\"guard\":\"false\""),
        (
            "\"pairing\":\"exists p (Pair(p,a,b))\"",
            "\"pairing\":\"false\"",
        ),
        (
            "\"edition\":\"2026\"",
            "\"edition\":\"2026\",\"edition\":\"2026\"",
        ),
    ]
    .map(|(before, after)| {
        let changed = record.replace(before, after);
        assert_ne!(changed, record);
        changed
    });
    for changed in changed_records
        .iter()
        .map(String::as_str)
        .chain(["", "{}\n", record.trim_end()])
    {
        assert_ne!(changed, record);
        let mut hasher = domain_hasher("mizar/tg-interface/v1");
        hasher.update(changed.as_bytes());
        let digest = Hash::from_bytes(*hasher.finalize().as_bytes());
        for selector in ["object", "set", "in"] {
            assert!(
                TgDeclarationIdentity::from_builtin("2026", digest, "core", selector).is_none()
            );
        }
    }
}

#[test]
fn processor_builtin_tg_is_the_target_of_historical_foundation_correspondence() {
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};

    let root = fixture_root();
    assert!(snapshot_matches_pin(&root));
    let packet: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/interface.json")).unwrap()).unwrap();
    let (record, digest) = builtin_tg_interface().unwrap();
    let builtin: Value = serde_json::from_str(record).unwrap();
    let binding =
        |selector| TgDeclarationIdentity::from_builtin("2026", digest, "core", selector).unwrap();
    assert_eq!(builtin["static"]["widening"], json!([["set", "object"]]));
    assert_eq!(
        builtin["declarations"]["in"]["kind"],
        "non-Template-predicate"
    );
    assert_eq!(builtin["declarations"]["in"]["result"], "formula");
    assert_eq!(packet["context"]["language_edition"], "2025");
    assert_ne!(packet["context"]["language_edition"], builtin["edition"]);
    assert_eq!(packet["boundaries"]["authenticated_interface"], false);
    for (index, selector) in ["object", "set"].iter().enumerate() {
        let source = packet["context"]["static_types"][index]["id"]
            .as_str()
            .unwrap();
        assert_eq!(binding(source), binding(selector));
        assert_eq!(builtin["declarations"][selector]["interpretation"], "U");
        assert_eq!(builtin["declarations"][selector]["guard"], "true");
        assert_eq!(
            packet["context"]["static_types"][index]["guard"],
            format!("G_{selector}(x)")
        );
    }
    assert_eq!(packet["context"]["primitive"]["id"], "miz_core.in");
    assert_eq!(packet["context"]["primitive"]["sign"], "positive");
    assert_eq!(packet["context"]["primitive"]["operand_map"], json!([0, 1]));
    assert_eq!(
        packet["context"]["primitive"]["parameters"],
        builtin["declarations"]["in"]["arguments"]
    );
    for (index, operand) in ["X", "Y"].iter().enumerate() {
        let atom = &packet["declarations"][0]["atoms"][index];
        assert_eq!(atom["root"], "miz_core.in");
        assert_eq!(
            binding(
                atom["root"]
                    .as_str()
                    .unwrap()
                    .strip_prefix("miz_core.")
                    .unwrap()
            ),
            binding("in")
        );
        assert_eq!(atom["sign"], "positive");
        assert_eq!(atom["operands"], json!(["x", operand]));
    }
    for declaration in packet["declarations"].as_array().unwrap() {
        // Source-defined subset, attribute, registration and Boolean are ordinary.
        assert!(
            TgDeclarationIdentity::from_builtin(
                "2026",
                digest,
                "core",
                declaration["label"].as_str().unwrap()
            )
            .is_none()
        );
    }
}

#[test]
fn edition_2026_foundation_package_reaches_the_approved_builtin() {
    use mizar_checker::{
        type_checker::TermFormulaChecker,
        typed_ast::{TypedArena, TypedNode, TypedNodeId},
    };
    use mizar_resolve::{
        declarations::DeclarationShellCollector, env::NamespacePath,
        resolved_ast::SurfaceResolvedArena, symbols::SignatureProjectionExtractor,
    };

    // Consume the exact Base-owned candidate before appending the local client.
    let root = scratch_from(&foundation_2026_root(), "edition-2026");
    assert!(snapshot_matches_pin(&root));
    let manifest = root.join("foundation/Cargo.toml");
    let original_manifest = fs::read_to_string(&manifest).unwrap();
    let resolved = packages(&root);
    assert_eq!(resolved, packages(&root));
    let (package_key, package) = resolved.first_key_value().unwrap();
    assert_eq!(package.edition.as_str(), "2026");
    let path = package.root.join("src/subset.miz");
    let original = fs::read_to_string(&path).unwrap();
    assert_eq!(
        original.as_bytes(),
        fs::read(fixture_root().join("foundation/src/subset.miz")).unwrap()
    );
    let combined = format!(
        "{original}\ntheorem FoundationClient: for X being set holds X c= X\nproof\n  let X be set;\n  thus X c= X;\nend;\n"
    );
    fs::write(&path, &combined).unwrap();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "03".repeat(32)
    ))
    .unwrap();
    let ids = InMemorySessionIdAllocator::new();
    let loader = DiskSourceLoader::new(&package.root);
    let expected = mizar_frontend::source::source_unit_from_loaded(
        mizar_session::SourceLoader::load(
            &loader,
            snapshot,
            SourceInput {
                package_id: package.package_id.clone(),
                module_path: ModulePath::new("subset"),
                normalized_path: normalize_source_path(&package.root, &path).unwrap(),
                edition: package.edition.clone(),
                origin: SourceOriginInput::Disk { path: path.clone() },
            },
            &ids,
        )
        .unwrap(),
        path.clone(),
    );
    let (output, witness) = Frontend::new(
        FrontendSourceLoader::new(loader),
        NoImports,
        MizarParserSeam,
    )
    .run_loaded_with_comment_metadata(expected.clone(), &combined)
    .unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    assert_eq!(
        format!(
            "{}.{}",
            package_key.name,
            output.source.module_path.as_str()
        ),
        "base.subset"
    );
    let witness = witness.expect("real parser evidence");
    let ast = output.ast.as_ref().unwrap();
    // The production intake binds genuine parser evidence and current disk bytes.
    let check = |context: Option<&mizar_frontend::source::SourceUnit>| -> Result<_, String> {
        let source =
            SurfaceResolvedArena::lower_edition_bound_frontend(&output, context, Some(&witness))?;
        let module = source.module().clone();
        let shells = DeclarationShellCollector::new(ast, &module).collect();
        let collected =
            SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new("subset"))
                .collect(&module);
        assert!(
            collected.diagnostics().is_empty(),
            "{:?}",
            collected.diagnostics()
        );
        let nodes = TypedArena::try_new(
            Some(TypedNodeId::new(source.arena().root().index())),
            source
                .arena()
                .iter()
                .map(|(id, node)| {
                    TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                        .with_resolved_node(id)
                        .with_children(
                            node.children()
                                .iter()
                                .map(|id| TypedNodeId::new(id.index()))
                                .collect(),
                        )
                })
                .collect(),
        )
        .unwrap();
        let (_, inferred, typed) = TermFormulaChecker::check_source_predicate_statements(
            &source,
            &collected.into_env(),
            &nodes,
        )?;
        assert!(inferred.diagnostics().is_empty());
        assert!(
            inferred
                .formulas()
                .iter()
                .all(|(_, row)| row.kind != mizar_checker::type_checker::FormulaKind::Negation)
        );
        assert_eq!(typed.module_id(), &module);
        Ok(typed)
    };
    let typed = check(Some(&expected)).expect("real 2026 Foundation path");
    let raw = SurfaceResolvedArena::lower(ast, typed.module_id()).unwrap();
    assert!(raw.source_context().is_none());
    let shells = DeclarationShellCollector::new(ast, raw.module()).collect();
    let symbols = SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new("subset"))
        .collect(raw.module())
        .into_env();
    let neutral = TypedArena::try_new(
        Some(TypedNodeId::new(raw.arena().root().index())),
        raw.arena()
            .iter()
            .map(|(id, node)| {
                TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                    .with_resolved_node(id)
                    .with_children(
                        node.children()
                            .iter()
                            .map(|id| TypedNodeId::new(id.index()))
                            .collect(),
                    )
            })
            .collect(),
    )
    .unwrap();
    assert!(
        TermFormulaChecker::check_source_predicate_statements(&raw, &symbols, &neutral).is_err()
    );
    assert_eq!(
        SurfaceResolvedArena::lower_edition_bound_frontend(&output, Some(&expected), None)
            .unwrap_err(),
        "missing source witness"
    );

    use mizar_checker::source_atomic_formula::{
        SourceAtomicEdgeRole, SourceAtomicFormulaKind, SourceAtomicTermTarget,
    };
    let atomic = typed.source_atomic_formula().unwrap();
    let atoms = atomic
        .formulas()
        .iter()
        .filter(|(_, row)| row.kind() == SourceAtomicFormulaKind::Membership)
        .collect::<Vec<_>>();
    assert_eq!(atoms.len(), 2);
    for ((id, atom), container) in atoms.into_iter().zip(["X", "Y"]) {
        assert_eq!(atom.spelling(), format!("x in {container}"));
        let operands = atomic
            .edges()
            .iter()
            .filter(|(_, edge)| edge.formula() == id)
            .map(|(_, edge)| {
                let SourceAtomicTermTarget::Primary(term) = edge.target() else {
                    panic!("primary membership operand");
                };
                (
                    edge.ordinal(),
                    edge.role(),
                    typed
                        .source_term()
                        .unwrap()
                        .terms()
                        .get(term)
                        .unwrap()
                        .spelling(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            operands,
            [
                (0, SourceAtomicEdgeRole::BuiltinLeftOperand, "x"),
                (1, SourceAtomicEdgeRole::BuiltinRightOperand, container)
            ]
        );
    }
    assert_eq!(check(None).unwrap_err(), "missing source context");
    for edition in ["2025", "", "2027"] {
        let mut changed = output.source.clone();
        changed.edition = mizar_session::Edition::new(edition);
        assert_eq!(
            check(Some(&changed)).unwrap_err(),
            "incompatible source edition"
        );
    }
    for changed in [
        {
            let mut changed = output.source.clone();
            changed.package_id = mizar_session::PackageId::new("foreign");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.module_path = ModulePath::new("foreign");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.module_path = ModulePath::new("evo_foundation.subset");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.module_path = ModulePath::new("evo_foundation.boolean");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.module_path = ModulePath::new("evo_foundation.truth");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.normalized_path =
                normalize_source_path(&package.root, &package.root.join("src/boolean.miz"))
                    .unwrap();
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.source_id = ids.next_source_id(snapshot).unwrap();
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.source_hash = hash_text("stale");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.source_text = "changed source".into();
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.line_map = mizar_session::LineMap::new(changed.source_id, "foreign");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.loading_map = Some(mizar_session::LoadingMap {
                source_id: changed.source_id,
                loaded_text_hash: changed.source_hash,
                loaded_text_len: changed.source_text.len(),
                origin: mizar_session::LoadingOrigin::DiskBytes {
                    normalized_path: changed.normalized_path.clone(),
                },
                segments: Vec::new(),
            });
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.origin = SourceOrigin::OpenBuffer { version: 1 };
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.file_path = path.with_extension("foreign");
            changed
        },
        {
            let mut changed = output.source.clone();
            changed.generated_anchor = Some(mizar_session::SourceAnchor::Range(
                mizar_session::SourceRange {
                    source_id: changed.source_id,
                    start: 0,
                    end: 1,
                },
            ));
            changed
        },
    ] {
        assert_eq!(
            check(Some(&changed)).unwrap_err(),
            "stale or foreign source context"
        );
    }
    for mutation in 0..7 {
        let mut changed = output.clone();
        match mutation {
            0 => changed.ast = None,
            1 => changed.tokens.source_id = ids.next_source_id(snapshot).unwrap(),
            2 => changed.preprocessed.source_id = ids.next_source_id(snapshot).unwrap(),
            3 => changed.preprocessed.lexical_hash = hash_text("foreign"),
            4 => changed.preprocessed.source_map.source_id = ids.next_source_id(snapshot).unwrap(),
            5 => changed.source.origin = SourceOrigin::OpenBuffer { version: 1 },
            _ => changed.source.source_hash = hash_text("foreign"),
        }
        let context = if mutation >= 5 {
            &changed.source
        } else {
            &expected
        };
        assert_eq!(
            SurfaceResolvedArena::lower_edition_bound_frontend(
                &changed,
                Some(context),
                Some(&witness)
            )
            .unwrap_err(),
            "invalid edition-bound frontend",
            "frontend mutation {mutation}"
        );
    }
    let mut foreign = expected.clone();
    foreign.module_path = ModulePath::new("foreign");
    let (_, foreign_witness) = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&package.root)),
        NoImports,
        MizarParserSeam,
    )
    .run_loaded_with_comment_metadata(foreign, &combined)
    .unwrap();
    let foreign_witness = foreign_witness.expect("real foreign-module witness");
    assert!(
        SurfaceResolvedArena::lower_edition_bound_frontend(
            &output,
            Some(&expected),
            Some(&foreign_witness)
        )
        .is_err()
    );
    let mut changed_source = expected.clone();
    changed_source.source_text = combined.replace("x in X", "x in Y").into();
    let alternative = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&package.root)),
        NoImports,
        MizarParserSeam,
    )
    .run_loaded(changed_source)
    .unwrap();
    assert!(alternative.diagnostics.is_empty());
    let mut forged = output.clone();
    forged.ast = alternative.ast;
    forged.tokens = alternative.tokens;
    assert!(
        forged.canonical_disk_bytes().is_some(),
        "structurally valid forgery"
    );
    let forged_ast = forged.ast.as_ref().unwrap();
    SurfaceResolvedArena::lower(forged_ast, typed.module_id()).unwrap();
    assert!(!witness.matches_output(&forged));
    assert!(
        SurfaceResolvedArena::lower_edition_bound_frontend(
            &forged,
            Some(&expected),
            Some(&witness)
        )
        .is_err()
    );
    let mut coherent_change = output.source.clone();
    coherent_change.source_text = combined.replace("x in X", "x in Y").into();
    coherent_change.source_hash = hash_text(&coherent_change.source_text);
    fs::write(&path, coherent_change.source_text.as_bytes()).unwrap();
    assert_eq!(
        check(Some(&coherent_change)).unwrap_err(),
        "stale or foreign source context"
    );
    assert_eq!(
        check(Some(&output.source)).unwrap_err(),
        "stale or foreign source context"
    );
    fs::write(&manifest, original_manifest.replace("\"2026\"", "\"2027\"")).unwrap();
    assert!(
        read_cargo_workspace(
            &WorkspaceRoot::new(root.to_str().unwrap()),
            &"0.1.0".parse().unwrap()
        )
        .unwrap_err()
        .contains("unsupported Mizar edition: 2027")
    );
    assert!(snapshot_matches_pin(&fixture_root()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn edition_bound_frontend_handles_theorem_algorithm_and_recovery() {
    use mizar_resolve::resolved_ast::{ModuleId, SurfaceResolvedArena};
    use mizar_session::SourceLoader;

    let root = scratch("edition-bound-clients");
    let manifest = root.join("foundation/Cargo.toml");
    let original = fs::read_to_string(&manifest).unwrap();
    fs::write(&manifest, original.replace("\"2025\"", "\"2026\"")).unwrap();
    let resolved = packages(&root);
    let package = resolved.values().next().unwrap();
    let path = package.root.join("src/subset.miz");
    let ids = InMemorySessionIdAllocator::new();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "04".repeat(32)
    ))
    .unwrap();
    let loader = DiskSourceLoader::new(&package.root);
    let input = SourceInput {
        package_id: package.package_id.clone(),
        module_path: ModulePath::new("subset"),
        normalized_path: normalize_source_path(&package.root, &path).unwrap(),
        edition: package.edition.clone(),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let frontend = Frontend::new(
        FrontendSourceLoader::new(loader.clone()),
        NoImports,
        MizarParserSeam,
    );
    for text in [
        include_str!(
            "../../../tests/miz/pass/theorems/pass_formula_statement_iterative_equality_001.miz"
        ),
        include_str!(
            "../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz"
        ),
    ] {
        fs::write(&path, text).unwrap();
        let mut previous = None;
        for _ in 0..2 {
            let expected = mizar_frontend::source::source_unit_from_loaded(
                loader.load(snapshot, input.clone(), &ids).unwrap(),
                path.clone(),
            );
            let (output, witness) = frontend
                .run_loaded_with_comment_metadata(expected.clone(), text)
                .unwrap();
            let source = SurfaceResolvedArena::lower_edition_bound_frontend(
                &output,
                Some(&expected),
                witness.as_ref(),
            )
            .expect("genuine edition-bound client");
            let module = ModuleId::new(package.package_id.clone(), input.module_path.clone());
            let ast = output.ast.as_ref().unwrap();
            source.validate_against(ast, &module).unwrap();
            assert_eq!(source.source_context(), Some(&expected));
            assert!(
                SurfaceResolvedArena::lower(ast, &module)
                    .unwrap()
                    .source_context()
                    .is_none()
            );
            let portable = (source.module().clone(), ast.canonical_bytes().unwrap());
            if let Some(previous) = previous.replace(portable.clone()) {
                assert_eq!(portable, previous, "fresh reload changed stable input");
            }
        }
    }
    fs::write(&path, "theorem Broken: for x being object holds x = ;").unwrap();
    let expected = mizar_frontend::source::source_unit_from_loaded(
        loader.load(snapshot, input, &ids).unwrap(),
        path,
    );
    let (mut recovered, witness) = frontend
        .run_loaded_with_comment_metadata(
            expected.clone(),
            "theorem Broken: for x being object holds x = ;",
        )
        .unwrap();
    assert!(!recovered.diagnostics.is_empty());
    assert!(
        SurfaceResolvedArena::lower_edition_bound_frontend(
            &recovered,
            Some(&expected),
            witness.as_ref()
        )
        .is_err()
    );
    recovered.diagnostics.clear();
    assert!(
        recovered
            .ast
            .as_ref()
            .unwrap()
            .node_views()
            .any(|node| node.is_recovered())
    );
    assert!(
        SurfaceResolvedArena::lower_edition_bound_frontend(
            &recovered,
            Some(&expected),
            witness.as_ref()
        )
        .is_err()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn processor_builtin_tg_does_not_upgrade_stale_foundation_context_or_source() {
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};

    let root = scratch("builtin-tg-context");
    assert!(snapshot_matches_pin(&root));
    let path = root.join("foundation/interface.json");
    let raw = fs::read(&path).unwrap();
    let packet: Value = serde_json::from_slice(&raw).unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    assert!(
        TgDeclarationIdentity::from_builtin(
            packet["context"]["language_edition"].as_str().unwrap(),
            digest,
            "core",
            "in"
        )
        .is_none()
    );
    assert!(
        packet["context"]["authority"]
            .as_str()
            .unwrap()
            .contains("pending")
    );
    for changed in [
        ("/context/language_edition", json!("2026")),
        ("/context/authority", json!("approved")),
        ("/context/primitive/sign", json!("negative")),
        ("/context/primitive/operand_map", json!([1, 0])),
        ("/declarations/0/guard", json!("true")),
        ("/declarations/1/guard", json!("true")),
        ("/declarations/3/guard", json!("G_object(x)")),
    ] {
        let mut modified = packet.clone();
        *modified.pointer_mut(changed.0).unwrap() = changed.1;
        fs::write(&path, serde_json::to_vec(&modified).unwrap()).unwrap();
        assert!(!snapshot_matches_pin(&root), "changed {}", changed.0);
    }
    fs::write(path, raw).unwrap();
    let source = root.join(packet["declarations"][0]["path"].as_str().unwrap());
    fs::write(source, "changed source").unwrap();
    assert!(!snapshot_matches_pin(&root));
    fs::remove_dir_all(root).unwrap();
}

fn snapshot_matches_pin(root: &Path) -> bool {
    let Ok(raw) = fs::read(root.join("pin.json")) else {
        return false;
    };
    let revision = match sha256(&raw).as_str() {
        PIN_SHA256 => BASE_REVISION,
        BASE_2026_PIN_SHA256 => BASE_2026_REVISION,
        _ => return false,
    };
    let pin: Value = serde_json::from_slice(&raw).unwrap();
    let expected_sources = match revision {
        BASE_REVISION => ["lib.rs", "subset.miz", "truth.miz"],
        BASE_2026_REVISION => ["boolean.miz", "lib.rs", "subset.miz"],
        _ => return false,
    };
    let Ok(entries) = fs::read_dir(root.join("foundation/src")) else {
        return false;
    };
    let mut sources = entries
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<Vec<_>, _>>();
    let Ok(sources) = &mut sources else {
        return false;
    };
    sources.sort();
    pin["source_origin"]["revision"] == revision
        && sources.iter().map(String::as_str).collect::<Vec<_>>() == expected_sources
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
    for root in [fixture_root(), foundation_2026_root()] {
        assert!(snapshot_matches_pin(&root));
        let pin: Value = serde_json::from_slice(&fs::read(root.join("pin.json")).unwrap()).unwrap();
        assert_eq!(pin["files"].as_object().unwrap().len(), 8);
        let packet: Value =
            serde_json::from_slice(&fs::read(root.join("foundation/interface.json")).unwrap())
                .unwrap();
        for file in packet["source_files"].as_array().unwrap() {
            let bytes = fs::read(root.join(file["path"].as_str().unwrap())).unwrap();
            assert_eq!(file["bytes"], bytes.len());
            assert_eq!(file["sha256"], sha256(&bytes));
        }
        let resolved = packages(&root);
        assert_eq!(resolved, packages(&root));
        assert_eq!(resolved.len(), 1);
        let (key, package) = resolved.first_key_value().unwrap();
        assert_eq!(
            (&key.name[..], key.version.to_string()),
            (
                if package.edition.as_str() == "2026" {
                    "base"
                } else {
                    "evo_foundation"
                },
                "0.1.0".into()
            )
        );
        assert_eq!(key.source, package.package_id.as_str());
        assert_eq!(package.edition.as_str(), pin["toolchain"]["mizar_edition"]);
        assert!(package.dependencies.is_empty());
        assert_eq!(
            package
                .files
                .iter()
                .map(|f| f.source_relative_path.as_str())
                .collect::<Vec<_>>(),
            if package.edition.as_str() == "2026" {
                ["boolean.miz", "subset.miz"]
            } else {
                ["subset.miz", "truth.miz"]
            }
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
}

#[test]
fn actual_clients_parse_at_the_original_package_module_and_path() {
    for source in [fixture_root(), foundation_2026_root()] {
        let root = scratch_from(&source, "clients");
        let resolved = packages(&root);
        let (package_key, package) = resolved.first_key_value().unwrap();
        let boolean_module = if package.edition.as_str() == "2026" {
            "boolean"
        } else {
            "truth"
        };
        for (module, client) in [
            (
                "subset",
                "\ntheorem SubsetTrans: for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z by SubsetDef;\n",
            ),
            (
                boolean_module,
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
                assert_eq!(output.source.package_id, package.package_id);
                assert_eq!(output.source.module_path.as_str(), module);
                assert_eq!(
                    format!(
                        "{}.{}",
                        package_key.name,
                        output.source.module_path.as_str()
                    ),
                    format!(
                        "{}.{}",
                        if package.edition.as_str() == "2026" {
                            "base"
                        } else {
                            "evo_foundation"
                        },
                        module
                    )
                );
                assert_eq!(
                    output.source.normalized_path,
                    normalize_source_path(&package.root, &path).unwrap()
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
}

#[test]
fn golden_source_pin_refuses_missing_changed_and_stale_inputs() {
    for source in [fixture_root(), foundation_2026_root()] {
        let root = scratch_from(&source, "mutations");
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
        if source == foundation_2026_root() {
            let mut stale_binding = packet.clone();
            stale_binding["context"]["primitive"]["id"] = json!("miz_core.in");
            fs::write(&path, serde_json::to_vec(&stale_binding).unwrap()).unwrap();
            assert!(!snapshot_matches_pin(&root), "stale miz_core binding");

            for (declaration, module, source_path) in [
                (0, "evo_foundation.subset", "foundation/src/subset.miz"),
                (1, "evo_foundation.boolean", "foundation/src/boolean.miz"),
                (1, "evo_foundation.truth", "foundation/src/truth.miz"),
            ] {
                let mut stale_module = packet.clone();
                stale_module["declarations"][declaration]["module"] = json!(module);
                stale_module["declarations"][declaration]["path"] = json!(source_path);
                fs::write(&path, serde_json::to_vec(&stale_module).unwrap()).unwrap();
                assert!(
                    !snapshot_matches_pin(&root),
                    "stale declaration identity {module}"
                );
            }
            fs::write(&path, &raw).unwrap();
            fs::copy(
                root.join("foundation/src/boolean.miz"),
                root.join("foundation/src/truth.miz"),
            )
            .unwrap();
            assert!(!snapshot_matches_pin(&root), "duplicate legacy source");
            fs::remove_file(root.join("foundation/src/truth.miz")).unwrap();
        }
        fs::write(path, raw).unwrap();
        assert!(snapshot_matches_pin(&root));
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn cargo_aliases_retain_identity_but_foreign_targets_and_extra_edges_do_not() {
    for source in [fixture_root(), foundation_2026_root()] {
        let root = scratch_from(&source, "cargo");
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
        let package_name = if source == foundation_2026_root() {
            "base"
        } else {
            "evo_foundation"
        };
        let mut baseline = None;
        for alias in ["first", "renamed"] {
            fs::write(
                root.join("probe/Cargo.toml"),
                format!("{header}{alias}={{package='{package_name}',path='../foundation'}}\n"),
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
                format!("{header}renamed={{package='{package_name}',path='../foreign'}}\n"),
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
            format!("{header}renamed={{package='{package_name}',path='../foundation'}}\n"),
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
}

#[test]
fn missing_stale_valid_lock_and_release_mismatch_refuse_without_rewriting() {
    for source in [fixture_root(), foundation_2026_root()] {
        let root = scratch_from(&source, "locks");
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
}

#[test]
fn reviewed_correspondence_keeps_tg_ordinals_boolean_and_edition_boundaries() {
    for source in [fixture_root(), foundation_2026_root()] {
        let root = scratch_from(&source, "correspondence");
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
        if packet["context"]["language_edition"] == "2026" {
            let (record, digest) = mizar_resolve::resolved_ast::builtin_tg_interface().unwrap();
            assert_eq!(
                packet["context"]["processor_revision"],
                "761b768a974c0d52bd921b927223c433830cca92"
            );
            assert_eq!(packet["context"]["implicit_prelude"], json!(["core"]));
            assert_eq!(
                packet["processor_builtin"]["interface_digest"],
                digest.to_lower_hex()
            );
            assert_eq!(
                packet["processor_builtin"]["record_sha256"],
                sha256(record.as_bytes())
            );
            assert_eq!(
                packet["processor_builtin"]["selectors"],
                json!(["object", "set", "in"])
            );
            assert_eq!(packet["processor_builtin"]["module"], "core");
            assert_eq!(
                packet["processor_builtin"]["approval"],
                "https://github.com/aabaa/mizar-evo/pull/59#issuecomment-7694594562"
            );
            assert_eq!(
                packet["basis_correspondence"]["basis_map"]
                    .as_object()
                    .unwrap()
                    .len(),
                6
            );
            let historical: Value = serde_json::from_slice(
                &fs::read(fixture_root().join("foundation/interface.json")).unwrap(),
            )
            .unwrap();
            let mut expected_declarations = historical["declarations"].clone();
            expected_declarations[0]["atoms"][0]["root"] = json!("core.in");
            expected_declarations[0]["atoms"][1]["root"] = json!("core.in");
            expected_declarations[0]["module"] = json!("base.subset");
            for index in 1..=3 {
                expected_declarations[index]["module"] = json!("base.boolean");
                expected_declarations[index]["path"] = json!("foundation/src/boolean.miz");
            }
            assert_eq!(packet["declarations"], expected_declarations);

            let mut expected_derivations = historical["derivations"].clone();
            expected_derivations[16]["derivation"] = json!(
                "Original SubsetDef is conservative predicate expansion. Both body atoms resolve positively to core.in in written order (x,A),(x,B). The domain guards persist; no truth attribute, registration or literal is involved."
            );
            assert_eq!(packet["derivations"], expected_derivations);
            assert_eq!(
                packet["certification_reference"],
                historical["certification_reference"]
            );
            let mut expected_mml_reference = historical["mml_reference"].clone();
            expected_mml_reference["root_mapping"]["modern_HIDDEN"] = json!(
                "object/set static IDs and positive object x set membership correspond mathematically to context core.in, without allocating Processor IDs"
            );
            assert_eq!(packet["mml_reference"], expected_mml_reference);
            assert_eq!(packet["formal_reference"], historical["formal_reference"]);
        }
        assert_eq!(
            packet["context"]["primitive"]["id"],
            if packet["context"]["language_edition"] == "2026" {
                "core.in"
            } else {
                "miz_core.in"
            }
        );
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
            let source =
                fs::read_to_string(root.join(declaration["path"].as_str().unwrap())).unwrap();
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
            assert_eq!(
                atoms[index]["root"],
                if packet["context"]["language_edition"] == "2026" {
                    "core.in"
                } else {
                    "miz_core.in"
                }
            );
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

// X-DATA uses lexical summaries collected from the actual inherited modules.
struct FiniteImports(Vec<mizar_lexer::ModuleLexicalSummary>);

impl LexicalSummaryProvider for FiniteImports {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        let imports = request
            .import_stubs
            .iter()
            .enumerate()
            .map(|(stub_ordinal, stub)| {
                let module_id = mizar_lexer::ModuleId::new(stub.path.spelling.to_string());
                assert!(self.0.iter().any(|summary| summary.module_id == module_id));
                mizar_frontend::lexical_env::ResolvedImportEntry {
                    stub_ordinal,
                    stub_span: stub.span,
                    import: mizar_lexer::ResolvedImport { module_id },
                }
            })
            .collect();
        Ok(ResolvedImports {
            imports,
            summaries: self.0.clone(),
            diagnostics: Vec::new(),
        })
    }
}

fn finite_root() -> PathBuf {
    fixture_root().parent().unwrap().join("x-data")
}

fn finite_imports(root: &Path) -> FiniteImports {
    FiniteImports(
        ["numeric", "relations", "subset", "truth"]
            .into_iter()
            .map(|name| {
                let source =
                    fs::read_to_string(root.join(format!("foundation/src/{name}.miz"))).unwrap();
                let module = mizar_lexer::ModuleId::new(format!("evo_foundation.{name}"));
                let local = mizar_lexer::collect_local_lexical_declarations(
                    &mizar_lexer::scan_raw(&source).unwrap(),
                    module.clone(),
                );
                mizar_lexer::ModuleLexicalSummary::from_exported_symbols(
                    module,
                    local
                        .user_symbols
                        .into_iter()
                        .map(|symbol| mizar_lexer::ExportedSymbolShape {
                            spelling: symbol.spelling,
                            symbol_id: symbol.symbol_id,
                            source_module: symbol.source_module,
                            export_rank: symbol.export_rank,
                            kind: symbol.kind,
                            arity: symbol.arity,
                            operator: symbol.operator,
                        })
                        .collect(),
                )
                .unwrap()
            })
            .collect(),
    )
}

#[test]
fn finite_combined_sources_reach_locked_cargo_session_and_real_imports() {
    let root = finite_root();
    for predecessor in [relation_root(), numeric_fixture_root()] {
        let pin: Value =
            serde_json::from_slice(&fs::read(predecessor.join("pin.json")).unwrap()).unwrap();
        for path in pin["files"].as_object().unwrap().keys() {
            assert_eq!(
                fs::read(root.join(path)).unwrap(),
                fs::read(predecessor.join(path)).unwrap(),
                "inherited {path}"
            );
        }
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
            .map(|file| file.source_relative_path.as_str())
            .collect::<Vec<_>>(),
        [
            "finite.miz",
            "numeric.miz",
            "relations.miz",
            "subset.miz",
            "truth.miz"
        ]
    );
    let mut repeated = Vec::new();
    for _ in 0..2 {
        let mut loaded = Vec::new();
        for file in &package.files {
            let path = package.root.join(&file.normalized_path);
            let module = file.source_relative_path.trim_end_matches(".miz");
            let output = Frontend::new(
                FrontendSourceLoader::new(DiskSourceLoader::new(&package.root)),
                finite_imports(&root),
                MizarParserSeam,
            )
            .run(
                SourceUnitRequest {
                    snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                        "mizar-session-build-snapshot-v1:{}",
                        "03".repeat(32)
                    ))
                    .unwrap(),
                    input: SourceInput {
                        package_id: package.package_id.clone(),
                        module_path: ModulePath::new(format!("evo_foundation.{module}")),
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
            assert_eq!(output.source.package_id, package.package_id);
            assert_eq!(
                output.source.module_path.as_str(),
                format!("evo_foundation.{module}")
            );
            assert_eq!(output.source.origin, SourceOrigin::Disk);
            let ast = output.ast.as_ref().unwrap();
            assert_eq!(ast.source_id, output.source.source_id);
            assert!(ast.token_nodes().iter().all(|id| {
                let range = ast.node(*id).unwrap().range;
                range.source_id == output.source.source_id
                    && range.end <= output.source.source_text.len()
            }));
            if module == "finite" {
                assert_eq!(output.preprocessed.import_stubs.len(), 2);
                assert!(
                    output
                        .tokens
                        .tokens
                        .iter()
                        .any(|token| token.text.as_ref() == "Nat")
                );
            }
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

// Filled from the reviewed Base commit and its exact transported manifest.
const FINITE_REVISION: &str = "34f59e1bc38fc75ecb254069abfc86c12578d6de";
const FINITE_PIN_SHA256: &str = "8b968f14b17f8601ba6279b5e47960e6cd3c94a27bcb36c63dfb9cb485aa2c50";

fn finite_packet(root: &Path) -> Value {
    serde_json::from_slice(&fs::read(root.join("foundation/finite-interface.json")).unwrap())
        .unwrap()
}

fn finite_statement<'a>(packet: &'a Value, label: &str) -> &'a str {
    packet["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|declaration| declaration["label"] == label)
        .unwrap()["statement"]
        .as_str()
        .unwrap()
}

fn finite_snapshot_matches_pin(root: &Path) -> bool {
    let Ok(raw) = fs::read(root.join("pin.json")) else {
        return false;
    };
    if sha256(&raw) != FINITE_PIN_SHA256 {
        return false;
    }
    let pin: Value = serde_json::from_slice(&raw).unwrap();
    pin["source_origin"]["revision"] == FINITE_REVISION
        && pin["source_origin"]["package"] == "evo_foundation"
        && pin["source_origin"]["version"] == "0.1.0"
        && pin["files"]
            .as_object()
            .unwrap()
            .iter()
            .all(|(path, digest)| {
                fs::read(root.join(path))
                    .is_ok_and(|bytes| sha256(&bytes) == digest.as_str().unwrap())
            })
        && fs::read_dir(root.join("foundation/src")).is_ok_and(|entries| {
            let mut modules = entries
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|name| name.ends_with(".miz"))
                .collect::<Vec<_>>();
            modules.sort();
            modules
                == [
                    "finite.miz",
                    "numeric.miz",
                    "relations.miz",
                    "subset.miz",
                    "truth.miz",
                ]
        })
}

#[test]
fn finite_packet_has_unique_coordinates_closed_dependencies_and_inherited_identity() {
    let root = finite_root();
    assert!(finite_snapshot_matches_pin(&root));
    let packet = finite_packet(&root);
    assert_eq!(packet["ownership"]["package"], "evo_foundation");
    assert_eq!(packet["ownership"]["version"], "0.1.0");
    assert_eq!(packet["ownership"]["module"], "evo_foundation.finite");
    for (name, predecessor) in [
        ("x-rel", relation_root()),
        ("x-num", numeric_fixture_root()),
    ] {
        let raw = fs::read(predecessor.join("pin.json")).unwrap();
        let old: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(packet["predecessors"][name]["pin_sha256"], sha256(&raw));
        assert_eq!(
            packet["predecessors"][name]["revision"],
            old["source_origin"]["revision"]
        );
        assert_eq!(packet["predecessors"][name]["files"], old["files"]);
    }
    let source = fs::read_to_string(root.join("foundation/src/finite.miz")).unwrap();
    assert_eq!(packet["source_files"][0]["bytes"], source.len());
    assert_eq!(
        packet["source_files"][0]["sha256"],
        sha256(source.as_bytes())
    );
    let mut labels = std::collections::BTreeSet::new();
    let mut names = std::collections::BTreeSet::new();
    for declaration in packet["declarations"].as_array().unwrap() {
        let label = declaration["label"].as_str().unwrap();
        assert!(labels.insert(label));
        assert!(names.insert(declaration["name"].as_str().unwrap()));
        assert_eq!(declaration["module"], "evo_foundation.finite");
        assert_eq!(declaration["path"], "foundation/src/finite.miz");
        let line = source
            .lines()
            .nth(declaration["line"].as_u64().unwrap() as usize - 1)
            .unwrap();
        assert_eq!(declaration["column"], 3);
        assert_eq!(line.trim(), declaration["source_head"].as_str().unwrap());
        assert!(source.contains(declaration["statement"].as_str().unwrap()));
        let parameters = declaration["parameters"].as_array().unwrap();
        let signature = declaration["source_head"]
            .as_str()
            .unwrap()
            .split_once(": ")
            .unwrap()
            .1;
        let arguments = signature
            .strip_prefix(declaration["name"].as_str().unwrap())
            .unwrap();
        let arguments = if let Some(arguments) = arguments.strip_prefix('(') {
            arguments.split_once(')').unwrap().0
        } else {
            ""
        };
        assert_eq!(
            parameters
                .iter()
                .map(|p| p["name"].as_str().unwrap())
                .collect::<Vec<_>>()
                .join(","),
            arguments
        );
        let context = format!(
            "{} {}",
            declaration["statement"].as_str().unwrap(),
            parameters
                .iter()
                .map(|p| p["type"].as_str().unwrap())
                .collect::<Vec<_>>()
                .join(" ")
        );
        let tokens: std::collections::BTreeSet<_> = context
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .collect();
        let dependencies = declaration["dependencies"].as_array().unwrap();
        for (id, imported) in packet["imported_declarations"].as_object().unwrap() {
            assert_eq!(
                dependencies.iter().any(|d| d == id),
                tokens.contains(imported["name"].as_str().unwrap()),
                "exact imported dependency {label}: {id}"
            );
        }
        let expected_guard = parameters
            .iter()
            .map(|parameter| {
                let name = parameter["name"].as_str().unwrap();
                let typ = parameter["type"].as_str().unwrap();
                if matches!(typ, "set" | "object") {
                    format!("G_{typ}({name})")
                } else {
                    format!("{typ}({name})")
                }
            })
            .collect::<Vec<_>>()
            .join(" & ");
        assert_eq!(
            declaration["input_guard"],
            if expected_guard.is_empty() {
                "true"
            } else {
                &expected_guard
            }
        );
        if declaration["kind"] == "func" {
            assert_eq!(declaration["result_guard"], "G_set(it)");
        }
        let prefix = &source[..source
            .find(declaration["source_head"].as_str().unwrap())
            .unwrap()];
        let block = prefix.rsplit_once("definition").unwrap().1;
        for parameter in parameters {
            assert!(block.contains(parameter["name"].as_str().unwrap()));
            assert!(block.contains(&format!("be {};", parameter["type"].as_str().unwrap())));
        }
        for dependency in declaration["dependencies"].as_array().unwrap() {
            let dependency = dependency.as_str().unwrap();
            assert!(
                labels.contains(dependency)
                    || packet["imported_declarations"].get(dependency).is_some()
                    || packet["core_dependencies"].get(dependency).is_some(),
                "dependency before use: {label}: {dependency}"
            );
            assert_ne!(dependency, label);
        }
    }
    for (id, imported) in packet["imported_declarations"].as_object().unwrap() {
        let source = fs::read_to_string(root.join(imported["path"].as_str().unwrap())).unwrap();
        let line = source
            .lines()
            .nth(imported["line"].as_u64().unwrap() as usize - 1)
            .unwrap();
        let label = imported["label"].as_str().unwrap();
        assert!(id.ends_with(&format!("#{label}")));
        assert!(line.contains(&format!(" {label}:")));
        assert_eq!(imported["column"], 3);
        let owner_file = if id.starts_with("evo_foundation.numeric#") {
            "numeric-interface.json"
        } else {
            "relations.json"
        };
        let owner: Value =
            serde_json::from_slice(&fs::read(root.join("foundation").join(owner_file)).unwrap())
                .unwrap();
        let declaration = owner["declarations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["label"] == label)
            .unwrap();
        let name = declaration
            .get("name")
            .or_else(|| declaration.get("head"))
            .unwrap()
            .as_str()
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        assert_eq!(imported["name"], name);
    }
    for dependency in packet["core_dependencies"].as_object().unwrap().values() {
        let inventory: Value = serde_json::from_slice(
            &fs::read(root.join(dependency["path"].as_str().unwrap())).unwrap(),
        )
        .unwrap();
        assert!(
            inventory
                .pointer(dependency["pointer"].as_str().unwrap())
                .is_some()
        );
    }
    let mut constructed = std::collections::BTreeSet::new();
    // This is a dependency order check, not a proof of the pending recipes.
    for name in [
        "bounds",
        "pairs_tuples",
        "sequences",
        "sets_maps",
        "sums",
        "unicode",
        "strings",
    ] {
        let recipe = &packet["derivations"][name];
        for dependency in recipe["depends_on"].as_array().unwrap() {
            let dependency = dependency.as_str().unwrap();
            assert!(dependency.starts_with("inherited:") || constructed.contains(dependency));
        }
        assert!(!recipe["construction"].as_str().unwrap().is_empty());
        constructed.insert(name);
    }
    assert!(
        finite_statement(&packet, "FinitePairCorrespondence")
            .contains("numeric_pair(a,b) = ordered_pair(a,b)")
    );
    assert!(source.contains("let a, b be set;"));
    assert!(
        packet["derivations"]["pairs_tuples"]["construction"]
            .as_str()
            .unwrap()
            .contains("only a set-guarded correspondence")
    );
    assert_eq!(packet["admission"]["new_axioms"], json!([]));
    assert_eq!(packet["admission"]["credit"], json!([]));
}

#[test]
fn finite_graph_guards_cover_empty_lengths_slices_tuples_sums_and_exact_keys() {
    let root = finite_root();
    let packet = finite_packet(&root);
    for (label, fragments) in [
        (
            "FiniteSequenceDef",
            vec![
                "f is relation_graph",
                "f is single_valued",
                "graph_domain(f) = n",
                "x in A",
            ],
        ),
        ("FiniteArrayDef", vec!["finite_sequence(f,A,n)"]),
        ("FiniteIndexDef", vec!["finite_sequence(f,A,n) & i in n"]),
        (
            "FiniteSliceDef",
            vec![
                "numeric_nat_le(lo,hi)",
                "numeric_nat_le(hi,n)",
                "finite_sequence(g,A,numeric_nat_sub(hi,lo))",
                "ordered_pair(numeric_nat_add(lo,i),x) in f",
            ],
        ),
        ("FiniteSetDef", vec!["ex n being Nat", "graph_range(f) = S"]),
        (
            "FiniteMapDef",
            vec![
                "finite_set(K)",
                "f is single_valued",
                "graph_domain(f) = K",
                "x in A",
            ],
        ),
        (
            "FiniteOptionDef",
            vec!["z = finite_none or", "x in A & z = finite_some(x)"],
        ),
        (
            "FiniteResultDef",
            vec!["x in A & z = finite_ok(x)", "y in B & z = finite_err(y)"],
        ),
    ] {
        for fragment in fragments {
            assert!(
                finite_statement(&packet, label).contains(fragment),
                "{label}: {fragment}"
            );
        }
    }
    // Independent finite graph examples inspect guard meaning, not source admission.
    let sequence = |graph: &[(usize, usize)], carrier: &[usize], n: usize| {
        (0..n).all(|i| graph.iter().any(|&(j, _)| i == j))
            && graph.iter().all(|&(i, x)| {
                i < n && carrier.contains(&x) && graph.iter().all(|&(j, y)| i != j || x == y)
            })
    };
    for (graph, carrier, n, valid) in [
        (vec![], vec![], 0, true),
        (vec![], vec![], 1, false),
        (vec![(0, 7), (1, 8)], vec![7, 8], 2, true),
        (vec![(0, 7), (2, 8)], vec![7, 8], 3, false),
        (vec![(0, 7), (2, 8)], vec![7, 8], 2, false),
        (vec![(0, 7), (0, 7)], vec![7], 1, true),
        (vec![(0, 7), (0, 8)], vec![7, 8], 1, false),
    ] {
        assert_eq!(sequence(&graph, &carrier, n), valid);
    }
    let f = [(0, 7), (1, 8), (2, 9)];
    for (lo, hi, valid) in [
        (0, 0, true),
        (0, 3, true),
        (1, 3, true),
        (3, 3, true),
        (2, 1, false),
        (0, 4, false),
    ] {
        assert_eq!(lo <= hi && hi <= f.len(), valid);
        if valid {
            let translated: Vec<_> = f
                .iter()
                .filter(|&&(i, _)| lo <= i && i < hi)
                .map(|&(i, x)| (i - lo, x))
                .collect();
            assert!(sequence(&translated, &[7, 8, 9], hi - lo));
        }
    }
    for arity in 2..=12 {
        let mut expected = format!("ordered_pair(a{},a{})", arity - 2, arity - 1);
        for i in (0..arity - 2).rev() {
            expected = format!("ordered_pair(a{i},{expected})");
        }
        assert!(finite_statement(&packet, &format!("FiniteTuple{arity}Def")).ends_with(&expected));
    }
    for (label, expected) in [
        ("FiniteNoneDef", "ordered_pair(0,0)"),
        ("FiniteSomeDef", "ordered_pair(1,x)"),
        ("FiniteOkDef", "ordered_pair(0,x)"),
        ("FiniteErrDef", "ordered_pair(1,x)"),
    ] {
        assert!(finite_statement(&packet, label).ends_with(expected));
    }
    assert!(
        packet["derivations"]["sums"]["construction"]
            .as_str()
            .unwrap()
            .contains("inhabited iff A or B is nonempty")
    );
    assert!(
        packet["derivations"]["sequences"]["construction"]
            .as_str()
            .unwrap()
            .contains("positive, evaluation at zero forces A nonempty")
    );
    let scratch = scratch_from(&root, "finite-guards");
    for (from, to) in [
        ("f is single_valued &", ""),
        ("graph_domain(f) = K", "graph_domain(f) = A"),
        ("numeric_nat_le(hi,n)", "numeric_nat_le(n,hi)"),
        (
            "numeric_pair(a,b) = ordered_pair(a,b)",
            "numeric_pair(a,b) = ordered_pair(b,a)",
        ),
    ] {
        let source = fs::read_to_string(root.join("foundation/src/finite.miz")).unwrap();
        assert!(source.contains(from));
        fs::write(
            scratch.join("foundation/src/finite.miz"),
            source.replace(from, to),
        )
        .unwrap();
        assert!(!finite_snapshot_matches_pin(&scratch));
    }
    fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn finite_nat_sequence_preserves_exact_borrowed_values_and_prefixes() {
    let zero = Integer::from(0);
    assert_eq!(nat_sequence::len(&[]).unwrap(), zero);
    assert_eq!(nat_sequence::last_index(&[]).unwrap(), None);
    assert_eq!(nat_sequence::get(&[], &zero).unwrap(), None);

    let large: Integer = (Integer::from(1) << 130_u32) + 1;
    let original = nat_sequence::append(Vec::new(), large.clone()).unwrap();
    let saved = nat_sequence::get(&original, &zero).unwrap().unwrap();
    let pair = nat_sequence::append(original.clone(), zero.clone()).unwrap();
    let result = nat_sequence::append(pair, large.clone()).unwrap();
    assert_eq!(saved, &large);
    assert_eq!(nat_sequence::len(&original).unwrap(), 1);
    assert_eq!(nat_sequence::len(&result).unwrap(), 3);
    assert_eq!(nat_sequence::last_index(&result).unwrap(), Some(2.into()));
    assert_eq!(nat_sequence::get(&result, &zero).unwrap(), Some(saved));
    assert_eq!(nat_sequence::get(&result, &1.into()).unwrap(), Some(&zero));
    assert_eq!(nat_sequence::get(&result, &2.into()).unwrap(), Some(&large));
    // Truncation would incorrectly return the stored zero at index 1.
    assert_eq!(nat_sequence::get(&result, &large).unwrap(), None);
}

#[test]
fn finite_nat_sequence_refuses_invalid_inputs_before_lookup() {
    let zero = Integer::from(0);
    let negative = Integer::from(-1);
    assert!(nat_sequence::append(Vec::new(), negative.clone()).is_err());
    assert!(nat_sequence::get(&[], &negative).is_err());
    let invalid = vec![zero.clone(), negative];
    assert!(nat_sequence::len(&invalid).is_err());
    assert!(nat_sequence::last_index(&invalid).is_err());
    assert!(nat_sequence::get(&invalid, &zero).is_err());
    assert!(nat_sequence::get(&invalid, &2.into()).is_err());
    assert_eq!(
        nat_sequence::get(&invalid, &(-1).into()),
        Err("negative Nat element")
    );
    assert!(nat_sequence::append(invalid, zero).is_err());
}

#[test]
fn validated_nat_sequence_rejects_invalid_storage_and_keeps_failed_updates_atomic() {
    use nat_sequence::Validated;

    assert!(Validated::try_from(vec![0.into(), 1.into(), (-1).into()]).is_err());
    let large: Integer = (Integer::from(1) << 130_u32) + 1;
    let original = Validated::try_from(vec![large.clone(), 0.into()]).unwrap();
    let saved = original.get(&0.into()).unwrap().unwrap();
    let mut copy = original.clone();
    assert_eq!(copy.get(&(-1).into()), Err("negative Nat index"));
    assert_eq!(copy.get(&large).unwrap(), None);
    assert_eq!(copy.append((-1).into()), Err("negative Nat element"));
    assert_eq!(copy.len(), 2);
    assert_eq!(copy.get(&2.into()).unwrap(), None);
    copy.append(large.clone()).unwrap();
    assert_eq!(copy.get(&0.into()).unwrap(), Some(saved));
    assert_eq!(copy.get(&1.into()).unwrap(), Some(&Integer::from(0)));
    assert_eq!(copy.get(&2.into()).unwrap(), Some(&large));
    assert_eq!(original.len(), 2);
    assert_eq!(original.get(&2.into()).unwrap(), None);
    assert_eq!(saved, &large);
}

#[test]
fn base_aliases_preserve_the_two_foundation_owners() {
    let root = scratch_from(&foundation_2026_root(), "a-map");
    let historical = root.join("historical");
    copy_tree(&finite_root(), &historical);
    assert!(snapshot_matches_pin(&root));
    assert!(finite_snapshot_matches_pin(&historical));
    let current = packages(&root);
    let previous = packages(&historical);
    let (base, active) = current.first_key_value().unwrap();
    let (foundation, legacy) = previous.first_key_value().unwrap();
    assert_eq!(base.name, "base");
    assert_eq!(foundation.name, "evo_foundation");
    assert_eq!(active.edition.as_str(), "2026");
    assert_eq!(legacy.edition.as_str(), "2025");
    assert_eq!(base.version, foundation.version);
    assert_ne!(base.source, foundation.source);

    // Compare source correspondence only. Equal bodies do not transfer ownership.
    let packet = |package: &CargoPackage, file: &str| -> Value {
        serde_json::from_slice(&fs::read(package.root.join(file)).unwrap()).unwrap()
    };
    let before = packet(legacy, "interface.json");
    let after = packet(active, "interface.json");
    assert_eq!(before["context"]["primitive"]["id"], "miz_core.in");
    assert_eq!(after["context"]["primitive"]["id"], "core.in");
    for (from, to) in [("subset", "subset"), ("truth", "boolean")] {
        assert_eq!(
            fs::read(legacy.root.join(format!("src/{from}.miz"))).unwrap(),
            fs::read(active.root.join(format!("src/{to}.miz"))).unwrap()
        );
    }
    let mut expected = before["declarations"].clone();
    let rows = expected.as_array_mut().unwrap();
    assert_eq!(rows.len(), 4);
    for row in rows {
        let (from, to) = match row["label"].as_str().unwrap() {
            "SubsetDef" => {
                for atom in row["atoms"].as_array_mut().unwrap() {
                    assert_eq!(atom["root"], "miz_core.in");
                    atom["root"] = json!("core.in");
                }
                ("subset", "subset")
            }
            "TruthValueDef" | "TruthValueExists" | "BooleanDef" => ("truth", "boolean"),
            label => panic!("unexpected inherited declaration {label}"),
        };
        assert_eq!(row["module"], format!("{}.{from}", foundation.name));
        assert_eq!(row["path"], format!("foundation/src/{from}.miz"));
        row["module"] = Value::String(format!("{}.{to}", base.name));
        row["path"] = Value::String(format!("foundation/src/{to}.miz"));
    }
    assert_eq!(after["declarations"], expected);

    // The representation inventories for Nat, sequences and options are historical.
    for module in ["numeric", "finite"] {
        let file = format!("{module}-interface.json");
        let inventory = packet(legacy, &file);
        let owner = format!("{}.{module}", foundation.name);
        assert_eq!(inventory["ownership"]["module"], owner);
        assert_eq!(
            inventory["ownership"]["version"],
            foundation.version.to_string()
        );
        assert!(!active.root.join(file).try_exists().unwrap());
    }

    let probe = root.join("probe");
    fs::create_dir_all(probe.join("src")).unwrap();
    fs::write(probe.join("src/lib.rs"), "").unwrap();
    fs::write(probe.join("src/main.miz"), "").unwrap();
    for (now, old) in [("base", "evo_foundation"), ("evo_foundation", "base")] {
        fs::write(
            probe.join("Cargo.toml"),
            format!(
                "[workspace]\n[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n\
                 [dependencies]\n{now}={{package='base',path='../foundation'}}\n\
                 {old}={{package='evo_foundation',path='../historical/foundation'}}\n"
            ),
        )
        .unwrap();
        refresh_local_lock(&probe);
        let graph = packages(&probe);
        let client = graph.values().find(|p| p.workspace_member).unwrap();
        for (alias, key, owner) in [(now, base, active), (old, foundation, legacy)] {
            assert_eq!(&client.dependencies[alias], key);
            let package = &graph[key];
            assert_eq!(package.package_id, owner.package_id);
            assert_eq!(package.edition, owner.edition);
            assert_eq!(package.files, owner.files);
            for file in ["relations.miz", "numeric.miz", "finite.miz"] {
                assert_eq!(
                    package.files.iter().any(|f| f.source_relative_path == file),
                    alias == old,
                    "{alias} / {file}"
                );
            }
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn finite_sequence_append_preserves_present_zero() {
    // Compare the machine-sized reference with the exact Rust operations.
    // The X-DATA source pin supplies no executable Algorithm binding.
    let root = finite_root();
    assert!(finite_snapshot_matches_pin(&root));
    let numeric: Value =
        serde_json::from_slice(&fs::read(root.join("foundation/numeric-interface.json")).unwrap())
            .unwrap();
    assert_eq!(numeric["boundaries"]["native_available"], false);
    assert!(
        numeric["representations"]["Nat"]["identity"]
            .as_str()
            .unwrap()
            .contains("rug::Integer/GMP")
    );
    assert_eq!(
        numeric["representations"]["Nat"]["validity"],
        "v>=0, with no machine maximum"
    );
    let packet = finite_packet(&root);
    let representations = packet["representations"].as_array().unwrap();
    for (declaration, rust) in [
        ("FiniteSequenceDef", "Vec<T>"),
        ("FiniteOptionDef", "Option<T>"),
    ] {
        assert!(
            representations
                .iter()
                .any(|r| r["declaration"] == declaration && r["rust"] == rust)
        );
    }

    fn append<T>(mut values: Vec<T>, value: T) -> Vec<T> {
        values.push(value);
        values
    }

    fn observe(values: &[usize], i: usize) -> (usize, usize, Option<usize>) {
        let n = values.len();
        let last = n.saturating_sub(1); // Formal defaults to zero on empty.
        (n, last, values.get(i).copied())
    }

    let empty = Vec::new();
    assert_eq!(observe(&empty, 0), (0, 0, None));
    let one = append(empty, 0);
    let (n, last, at_zero) = observe(&one, 0);
    let (_, _, at_one) = observe(&one, 1);
    assert_eq!((n, last, at_zero, at_one), (1, 0, Some(0), None));
    // pc_get alone loses the distinction made by lib_at.
    assert_eq!((at_zero.unwrap_or(0), at_one.unwrap_or(0)), (0, 0));

    let duplicate = append(one.clone(), 0);
    let distinct = append(append(Vec::new(), 7), 0);
    // Compare against explicit ordinal graphs over {0, 7}. The lookup
    // oracle uses the graph keys and X-DATA's None/Some ordered pairs.
    for (values, graph) in [
        (&one, &[(0, 0)][..]),
        (&duplicate, &[(0, 0), (1, 0)]),
        (&distinct, &[(0, 7), (1, 0)]),
    ] {
        assert_eq!(
            values.iter().copied().enumerate().collect::<Vec<_>>(),
            graph
        );
        let mut exact = Vec::new();
        let mut checked = nat_sequence::Validated::try_from(Vec::new()).unwrap();
        assert!(checked.is_empty());
        assert_eq!(checked.len(), 0);
        assert_eq!(checked.last_index(), None);
        assert_eq!(checked.get(&0.into()).unwrap(), None);
        for &element in values {
            checked.append(Integer::from(element)).unwrap();
            exact = nat_sequence::append(exact, Integer::from(element)).unwrap();
        }
        assert!(!checked.is_empty());
        assert_eq!(checked.len(), graph.len());
        assert_eq!(
            checked.last_index(),
            graph.last().map(|&(i, _)| Integer::from(i))
        );
        assert_eq!(nat_sequence::len(&exact).unwrap(), graph.len());
        assert_eq!(
            nat_sequence::last_index(&exact).unwrap(),
            graph.last().map(|&(i, _)| Integer::from(i))
        );
        for i in (0..=graph.len()).chain([usize::MAX]) {
            let (n, last, value) = observe(values, i);
            assert_eq!((n, last), (graph.len(), graph.last().unwrap().0));
            assert_eq!(
                checked.get(&Integer::from(i)).unwrap(),
                value.map(Integer::from).as_ref()
            );
            assert_eq!(
                nat_sequence::get(&exact, &Integer::from(i)).unwrap(),
                value.map(Integer::from).as_ref()
            );
            let tag_and_payload = value.map_or((0, 0), |x| (1, x));
            match graph.iter().find(|&&(key, _)| key == i) {
                Some(&(_, x)) => assert_eq!(tag_and_payload, (1, x)),
                None => assert_eq!(tag_and_payload, (0, 0)),
            }
        }
    }
}

#[test]
fn finite_representation_inventory_preserves_unicode_and_utf8_byte_contracts() {
    let root = finite_root();
    let packet = finite_packet(&root);
    let representations = packet["representations"].as_array().unwrap();
    assert_eq!(representations.len(), 22);
    let mut families = std::collections::BTreeSet::new();
    for representation in representations {
        assert!(families.insert(representation["family"].as_str().unwrap()));
        for field in [
            "rust",
            "validity",
            "interpretation",
            "operations",
            "provider_obligation",
        ] {
            assert!(!representation[field].as_str().unwrap().is_empty());
        }
        finite_statement(&packet, representation["declaration"].as_str().unwrap());
    }
    for family in [
        "Option",
        "Result",
        "Array",
        "Seq",
        "OrderedSet",
        "HashSet",
        "OrderedMap",
        "HashMap",
        "Byte",
        "Character",
        "String",
    ] {
        assert!(families.contains(family));
    }
    for n in 2..=12 {
        assert!(families.contains(format!("Tuple{n}").as_str()));
    }
    assert!(finite_statement(&packet, "FiniteByteDef").contains("x in 256"));
    let scalar = finite_statement(&packet, "FiniteScalarDef");
    for guard in [
        "x in 1114112",
        "numeric_nat_le(55296,x)",
        "x in 57344",
        "not",
    ] {
        assert!(scalar.contains(guard));
    }
    for (code, valid) in [
        (0, true),
        (0xd7ff, true),
        (0xd800, false),
        (0xdfff, false),
        (0xe000, true),
        (0x10ffff, true),
        (0x110000, false),
    ] {
        assert_eq!(char::from_u32(code).is_some(), valid);
    }
    let utf8 = finite_statement(&packet, "FiniteUtf8ScalarDef");
    for guard in [
        "finite_scalar(c)",
        "c in 128",
        "numeric_nat_le(128,c)",
        "c in 2048",
        "numeric_nat_le(2048,c)",
        "c in 65536",
        "numeric_nat_le(65536,c)",
        "c in 1114112",
        "d1 in 64",
        "numeric_nat_add(192,d0)",
        "numeric_nat_add(224,d0)",
        "numeric_nat_add(240,d0)",
    ] {
        assert!(utf8.contains(guard), "{guard}");
    }
    let text = "Aé𝄞";
    assert_eq!(text.as_bytes(), &[0x41, 0xc3, 0xa9, 0xf0, 0x9d, 0x84, 0x9e]);
    assert_eq!(text.len(), 7);
    assert_eq!(text.chars().count(), 3);
    for (lo, hi, expected) in [
        (0, 0, Some("")),
        (1, 3, Some("é")),
        (3, 7, Some("𝄞")),
        (1, 7, Some("é𝄞")),
        (2, 3, None),
        (3, 6, None),
        (7, 8, None),
    ] {
        assert_eq!(text.get(lo..hi), expected);
    }
    assert!(
        finite_statement(&packet, "FiniteStringBoundaryDef").contains("lo in graph_range(offsets)")
    );
    assert_eq!(
        finite_statement(&packet, "FiniteStringByteSliceDef")
            .matches("finite_string_boundary")
            .count(),
        2
    );
    let string = representations
        .iter()
        .find(|r| r["family"] == "String")
        .unwrap();
    assert!(
        string["operations"]
            .as_str()
            .unwrap()
            .contains("len counts encoded bytes")
    );
    let scratch = scratch_from(&root, "finite-representation");
    for family in ["Option", "Result", "Array", "Byte", "Character", "String"] {
        let mut changed = packet.clone();
        let row = changed["representations"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|r| r["family"] == family)
            .unwrap();
        row["validity"] = json!("all host values without validation");
        fs::write(
            scratch.join("foundation/finite-interface.json"),
            serde_json::to_vec(&changed).unwrap(),
        )
        .unwrap();
        assert!(!finite_snapshot_matches_pin(&scratch));
    }
    fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn finite_trait_and_value_obligations_refuse_weakened_or_ambient_records() {
    let root = finite_root();
    let packet = finite_packet(&root);
    for (field, fragments) in [
        ("Eq", vec!["agrees with mathematical equality"]),
        (
            "Hash",
            vec![
                "equal keys have equal hashes",
                "explicit seed/state",
                "no ambient entropy",
            ],
        ),
        ("Ord", vec!["total order consistent with equality"]),
        (
            "Clone",
            vec!["mathematical value", "independence of subsequent updates"],
        ),
        (
            "borrows",
            vec![
                "read-only borrows remain stable",
                "returned values outlive local storage",
            ],
        ),
        (
            "updates",
            vec![
                "old nested values",
                "pre-state reads",
                "no mandatory deep copies",
            ],
        ),
        ("equality", vec!["extensional", "hides traversal"]),
    ] {
        for fragment in fragments {
            assert!(
                packet["value_obligations"][field]
                    .as_str()
                    .unwrap()
                    .contains(fragment)
            );
        }
        let scratch = scratch_from(&root, "finite-obligation");
        let mut changed = packet.clone();
        changed["value_obligations"][field] = json!("Rust trait checking alone suffices");
        let bytes = serde_json::to_vec(&changed).unwrap();
        fs::write(scratch.join("foundation/finite-interface.json"), &bytes).unwrap();
        let mut pin: Value =
            serde_json::from_slice(&fs::read(scratch.join("pin.json")).unwrap()).unwrap();
        pin["files"]["foundation/finite-interface.json"] = json!(sha256(&bytes));
        fs::write(scratch.join("pin.json"), serde_json::to_vec(&pin).unwrap()).unwrap();
        assert!(!finite_snapshot_matches_pin(&scratch));
        fs::remove_dir_all(scratch).unwrap();
    }
    for family in ["HashSet", "HashMap"] {
        let row = packet["representations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["family"] == family)
            .unwrap();
        assert!(
            row["validity"]
                .as_str()
                .unwrap()
                .contains("deterministic hasher or explicit boundary seed/state")
        );
    }
}

#[test]
fn finite_pin_refuses_missing_changed_rehashed_identity_and_duplicate_owners() {
    let root = finite_root();
    assert!(finite_snapshot_matches_pin(&root));
    let scratch = scratch_from(&root, "finite-tamper");
    let pin_raw = fs::read(root.join("pin.json")).unwrap();
    let pin: Value = serde_json::from_slice(&pin_raw).unwrap();
    for path in pin["files"].as_object().unwrap().keys() {
        let original = fs::read(root.join(path)).unwrap();
        fs::remove_file(scratch.join(path)).unwrap();
        assert!(!finite_snapshot_matches_pin(&scratch), "missing {path}");
        let mut changed = original.clone();
        changed.push(b'\n');
        fs::write(scratch.join(path), &changed).unwrap();
        assert!(!finite_snapshot_matches_pin(&scratch), "changed {path}");
        let mut rehashed = pin.clone();
        rehashed["files"][path] = json!(sha256(&changed));
        fs::write(
            scratch.join("pin.json"),
            serde_json::to_vec(&rehashed).unwrap(),
        )
        .unwrap();
        assert!(
            !finite_snapshot_matches_pin(&scratch),
            "self-rehashed {path}"
        );
        fs::write(scratch.join("pin.json"), &pin_raw).unwrap();
        fs::write(scratch.join(path), original).unwrap();
    }
    let packet = finite_packet(&root);
    for mutation in 0..5 {
        let mut changed = packet.clone();
        match mutation {
            0 => changed["declarations"][0]["line"] = json!(999),
            1 => changed["predecessors"]["x-rel"]["revision"] = json!(NUMERIC_REVISION),
            2 => changed["predecessors"]["x-num"]["revision"] = json!(RELATION_REVISION),
            3 => changed["ownership"]["version"] = json!("0.2.0"),
            _ => changed["declarations"]
                .as_array_mut()
                .unwrap()
                .push(packet["declarations"][0].clone()),
        }
        fs::write(
            scratch.join("foundation/finite-interface.json"),
            serde_json::to_vec(&changed).unwrap(),
        )
        .unwrap();
        assert!(!finite_snapshot_matches_pin(&scratch));
    }
    fs::write(
        scratch.join("foundation/finite-interface.json"),
        fs::read(root.join("foundation/finite-interface.json")).unwrap(),
    )
    .unwrap();
    fs::copy(
        scratch.join("foundation/src/finite.miz"),
        scratch.join("foundation/src/duplicate.miz"),
    )
    .unwrap();
    assert!(!finite_snapshot_matches_pin(&scratch));
    fs::remove_file(scratch.join("foundation/src/duplicate.miz")).unwrap();
    assert!(finite_snapshot_matches_pin(&scratch));
    fs::create_dir_all(scratch.join("probe/src")).unwrap();
    fs::write(scratch.join("probe/src/lib.rs"), "").unwrap();
    fs::write(scratch.join("probe/src/main.miz"), "").unwrap();
    fs::write(
        scratch.join("Cargo.toml"),
        "[workspace]\nmembers=['probe']\nexclude=['foundation']\nresolver='3'\n",
    )
    .unwrap();
    let mut identity = None;
    for alias in ["finite_first", "finite_renamed"] {
        fs::write(scratch.join("probe/Cargo.toml"),format!("[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n{alias}={{package='evo_foundation',path='../foundation'}}\n")).unwrap();
        refresh_local_lock(&scratch);
        let resolved = packages(&scratch);
        let probe = resolved
            .iter()
            .find(|(key, _)| key.name == "probe")
            .unwrap()
            .1;
        let key = probe.dependencies[alias].clone();
        assert_eq!(key.name, "evo_foundation");
        assert_eq!(resolved[&key].package_id.as_str(), key.source);
        if let Some(previous) = &identity {
            assert_eq!(previous, &key);
        }
        identity = Some(key);
        assert!(!finite_snapshot_matches_pin(&scratch));
    }
    fs::remove_dir_all(scratch).unwrap();
}

#[path = "foundation_pin/m_seq.rs"]
mod m_seq;
