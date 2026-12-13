use std::path::{Path, PathBuf};

pub(crate) fn snapshot_id(ordinal: usize) -> mizar_session::BuildSnapshotId {
    mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{:064x}",
        ordinal + 1,
    ))
    .unwrap()
}

pub(crate) fn source_candidate_profile(
    name: &str,
    format: mizar_atp::problem::ConcreteFormat,
) -> mizar_atp::problem::LogicProfile {
    use mizar_atp::problem::*;
    LogicProfile::try_new(
        name,
        if format == ConcreteFormat::Tptp {
            LogicFragment::Fof
        } else {
            LogicFragment::SmtLibUninterpreted
        },
        EqualitySupport::Supported,
        QuantifierPolicy::FirstOrder,
        SoftTypeStrategy::GuardPredicates,
        NativePropertySupport::Unsupported,
        [format].into_iter().collect(),
    )
    .unwrap()
}

// Caller-owned envelope coordinates exercise structure only; acceptance and witness
// bytes below come from the original source projectors, not an enclosing producer.
pub(crate) fn builtin_enclosing_fixture(
    multiple: bool,
) -> (
    mizar_artifact::verified_artifact::VerifiedArtifact,
    Vec<Vec<u8>>,
) {
    use mizar_artifact::{
        module_summary::{ModuleSummaryIdentity, SourceRangeSummary},
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::SchemaVersion,
        verified_artifact::{
            BuildProvenance, ObligationMetadata, ObligationStatus, VerifiedArtifact,
        },
    };
    use mizar_proof::{
        policy::VerifierPolicy,
        selection::ProofWinnerClass,
        status::{
            project_source_registration_candidate_witness,
            project_source_registration_discharge_witness,
        },
    };
    use mizar_vc::vc_ir::VcStatus;
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(
        if multiple {
            "tests/miz/fail/overload/fail_advanced_semantics_overload_ambiguous_candidates_001.miz"
        } else {
            "tests/miz/pass/types/pass_type_elaboration_argument_attribute_widening_001.miz"
        },
    ))
    .unwrap();
    let (source, nodes, symbols) = {
        use mizar_checker::typed_ast::{TypedArena, TypedNode, TypedNodeId};
        use mizar_frontend::{
            lexical_env::*,
            orchestration::Frontend,
            parsing::MizarParserSeam,
            source::{FrontendSourceLoader, SourceUnitRequest},
        };
        use mizar_resolve::{
            declarations::DeclarationShellCollector,
            env::NamespacePath,
            resolved_ast::{ModuleId, SurfaceResolvedArena},
            symbols::SignatureProjectionExtractor,
        };
        use mizar_session::{
            DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId,
            SourceInput, SourceOriginInput,
        };
        // These two immutable registration fixtures have no imports. This returns exactly
        // ParseOnlyImportProvider's response for an empty request, and rejects scope drift.
        struct FixtureImports;
        impl LexicalSummaryProvider for FixtureImports {
            fn resolve_imports(
                &self,
                request: &LexicalEnvironmentRequest<'_>,
            ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
                assert!(request.import_stubs.is_empty());
                Ok(ResolvedImports {
                    imports: Vec::new(),
                    summaries: Vec::new(),
                    diagnostics: Vec::new(),
                })
            }
        }
        let temporary = std::process::Command::new("mktemp")
            .arg("-d")
            .output()
            .unwrap();
        assert!(temporary.status.success());
        let root = PathBuf::from(String::from_utf8(temporary.stdout).unwrap().trim());
        std::fs::create_dir(root.join("src")).unwrap();
        let path = root.join("src/formula_mutation.miz");
        std::fs::write(&path, &text).unwrap();
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
            FixtureImports,
            MizarParserSeam,
        )
        .run(
            SourceUnitRequest {
                snapshot: snapshot_id(5800),
                input: SourceInput {
                    package_id: PackageId::new("formula-mutation"),
                    module_path: ModulePath::new("formula_mutation"),
                    normalized_path: mizar_session::normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Disk { path: path.clone() },
                },
            },
            &InMemorySessionIdAllocator::new(),
        )
        .unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root.join("src")).unwrap();
        std::fs::remove_dir(root).unwrap();
        assert!(output.diagnostics.is_empty());
        let ast = output.ast.unwrap();
        let module = ModuleId::new(
            PackageId::new("mizar-test-corpus"),
            ModulePath::new(if multiple {
                "tests.miz.fail.overload.fail_advanced_semantics_overload_ambiguous_candidates_001"
            } else {
                "tests.miz.pass.types.pass_type_elaboration_argument_attribute_widening_001"
            }),
        );
        let shells = DeclarationShellCollector::new(&ast, &module).collect();
        let symbols = SignatureProjectionExtractor::new(
            &ast,
            &shells,
            NamespacePath::new(module.path().as_str()),
        )
        .collect(&module);
        assert!(symbols.diagnostics().is_empty());
        let source = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        assert!(
            !source
                .arena()
                .iter()
                .any(|(_, node)| node.origin().is_recovered())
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
                                .map(|child| TypedNodeId::new(child.index()))
                                .collect(),
                        )
                })
                .collect(),
        )
        .unwrap();
        (source, nodes, symbols.into_env())
    };
    let before = (source.clone(), nodes.clone(), symbols.clone());
    let checked =
        mizar_checker::registration_resolution::check_source_existential_registration_proof(
            &source, &nodes, &symbols,
        )
        .unwrap();
    let core = mizar_core::elaborator::lower_source_existential_registration(&checked).unwrap();
    let open = mizar_vc::generator::generate_source_existential_registration(
        &core,
        snapshot_id(0),
        &mizar_vc::vc_ir::GenerationSchemaVersion::new("source-existential-registration-v1"),
        &mizar_vc::vc_ir::VcSchemaVersion::new("vc-v1"),
    )
    .unwrap();
    let discharge = mizar_vc::discharge::try_discharge(mizar_vc::discharge::DischargeInput {
        vc_set: &open,
        policy: &mizar_vc::discharge::DischargePolicy::default(),
    })
    .unwrap();
    let vcs = discharge.vc_set();
    let policy = VerifierPolicy::development();
    let mut references = Vec::new();
    let mut payloads = Vec::new();
    for vc in vcs.vcs() {
        let (selection, reference, bytes) = match vc.status {
            VcStatus::Discharged { .. } => {
                let result = project_source_registration_discharge_witness(
                    &source,
                    &nodes,
                    &symbols,
                    snapshot_id(0),
                    vc.id,
                    &policy,
                )
                .unwrap();
                assert_eq!(
                    result.0.selected_class(),
                    ProofWinnerClass::DischargedBuiltin
                );
                result
            }
            VcStatus::NeedsAtp => {
                let format = mizar_atp::problem::ConcreteFormat::Tptp;
                let result = project_source_registration_candidate_witness(
                    &source,
                    &nodes,
                    &symbols,
                    snapshot_id(0),
                    vc.id,
                    (source_candidate_profile("enclosing-source", format), format),
                    &policy,
                )
                .unwrap();
                assert_eq!(result.0.selected_class(), ProofWinnerClass::KernelVerified);
                result
            }
            _ => panic!("unexpected source obligation"),
        };
        assert!(selection.selected_candidate_id().is_some());
        assert!(!bytes.is_empty());
        references.push(reference);
        payloads.push(bytes);
    }
    assert_eq!(references.len(), if multiple { 6 } else { 2 });
    assert_eq!((source, nodes, symbols), before);
    let fingerprint = references[0].obligation_fingerprint.clone();
    let obligations = references
        .iter()
        .map(|w| ObligationMetadata {
            obligation_id: w.obligation_id.clone(),
            obligation_anchor: None,
            owner_origin_id: None,
            source_range: SourceRangeSummary {
                start_byte: 0,
                end_byte: text.len() as u64,
            },
            obligation_kind: "structural-container".into(),
            statement_summary: "source witness reference".into(),
            obligation_fingerprint: w.obligation_fingerprint.clone(),
            vc_fingerprint: fingerprint.clone(),
            local_context_fingerprint: fingerprint.clone(),
            dependency_slice_fingerprint: fingerprint.clone(),
            verifier_policy_fingerprint: w.kernel_acceptance.verifier_policy_fingerprint.clone(),
            status: ObligationStatus::Accepted,
            accepted_witness_obligation_id: Some(w.obligation_id.clone()),
            deterministic_discharge_hash: None,
            diagnostic_ref: None,
        })
        .collect();
    let mut artifact = VerifiedArtifact {
        schema_version: SchemaVersion::new(2, 0),
        module: ModuleSummaryIdentity {
            package_id: "enclosing-fixture".into(),
            package_version: None,
            lockfile_identity: None,
            module_path: "source".into(),
            language_edition: "2026".into(),
        },
        source_file: "src/source.miz".into(),
        source_hash: mizar_session::hash_text(&text),
        verified_at: None,
        interface_hash: mizar_session::hash_text("unrefreshed interface"),
        implementation_hash: mizar_session::hash_text("unrefreshed implementation"),
        exports: Vec::new(),
        statements: Vec::new(),
        expressions: Vec::new(),
        obligations,
        proof_witnesses: references,
        diagnostics: Vec::new(),
        provenance: BuildProvenance {
            captured_source: None,
            toolchain: "structural-test".into(),
            language_edition: "2026".into(),
            lockfile_hash: ArtifactHashRef::new(
                ArtifactHashClass::Artifact,
                "fixture/lock",
                SchemaVersion::new(1, 0),
                mizar_session::hash_text("lock"),
            ),
            verifier_config_hash: fingerprint,
            dependency_artifact_hashes: Vec::new(),
            cache_key: None,
        },
    };
    artifact.refresh_hashes().unwrap();
    (artifact, payloads)
}
