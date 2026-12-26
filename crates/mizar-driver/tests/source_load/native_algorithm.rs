use super::*;

const CURRENT_CALLER_SOURCE: &str = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object ensures result = b do return child(b); end; end;";

fn current_caller_lower(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    policy: &mizar_proof::policy::VerifierPolicy,
) -> Result<bool, String> {
    current_caller_products(ast, |source, typed, env, core, request| {
        mizar_proof::status::accept_source_unary_caller_ensures(
            source, typed, env, core, request, policy,
        )
    })
}

fn current_caller_products<T>(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    consume: impl FnOnce(
        &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        &mizar_checker::typed_ast::TypedAst,
        &mizar_resolve::env::SymbolEnv,
        &mizar_core::core_ir::CoreIr,
        &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<T, String>,
) -> Result<T, String> {
    use mizar_checker::typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNode, TypedNodeId};
    let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
    let (source, env) = mizar_resolve::symbols::source_theorem_module_original_inputs(ast, &module)
        .unwrap()
        .unwrap();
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
    let mut typed = TypedAst::try_new(TypedAstParts {
        source_id: source.source_id(),
        module_id: source.module().clone(),
        resolved_root: Some(source.arena().root()),
        source_context: None,
        source_type: None,
        source_attribute: None,
        nodes,
        contexts: Default::default(),
        types: Default::default(),
        facts: Default::default(),
        coercions: Default::default(),
        initial_obligations: Default::default(),
        diagnostics: Default::default(),
    })
    .unwrap();
    typed.install_source_nodes(&source).unwrap();
    let checked =
        mizar_checker::type_checker::check_source_unary_child_call(&source, &env, &typed)?;
    let (core, request) = mizar_core::elaborator::lower_source_unary_child_call(&checked)?;
    consume(&source, &typed, &env, &core, &request)
}

fn current_caller_capture(
    fixture: &Fixture,
    ids: &InMemorySessionIdAllocator,
    snapshots: &SnapshotRegistry<InMemorySessionIdAllocator>,
    open: bool,
) -> (
    mizar_driver::request::BuildSession,
    Option<FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>>,
) {
    let (mut draft, submit) = fixture.submit_request(vec![], vec![]);
    draft.source_inputs.versions.clear();
    let input = SourceInput {
        package_id: fixture.version.package_id.clone(),
        module_path: fixture.version.module_path.clone(),
        normalized_path: fixture.version.normalized_path.clone(),
        edition: fixture.version.edition.clone(),
        origin: if open {
            SourceOriginInput::OpenBuffer {
                uri: format!(
                    "file://{}",
                    fixture.root.join("alpha/src/main.miz").display()
                ),
                expected_version: 7,
                actual_version: 7,
                text: std::sync::Arc::from(std::str::from_utf8(&fixture.bytes).unwrap()),
            }
        } else {
            SourceOriginInput::Disk {
                path: "src/main.miz".into(),
            }
        },
    };
    let session = draft
        .capture_sources(
            ids,
            snapshots,
            vec![(DiskSourceLoader::new(fixture.root.join("alpha")), input)],
        )
        .unwrap();
    let snapshot = session.captured().snapshot().id;
    let unit = WorkUnit::Module {
        module: mizar_build::module_index::ModuleId::new(
            PackageId::new("alpha"),
            ModulePath::new("main"),
        ),
    };
    let owner = publisher(snapshot, usize::MAX, &unit);
    allow_frontend(&owner, &unit);
    let mut builder = PhaseRegistryBuilder::new();
    builder.register_source_load();
    builder.register_frontend(vec![]);
    let submission = CompilerDriver::new(builder.build().unwrap())
        .with_output_publisher(owner.clone())
        .submit_captured(session.clone(), ids, snapshots, submit, Default::default())
        .unwrap();
    let Some(handle) = submission
        .scheduler_run
        .as_ref()
        .unwrap()
        .phase_results
        .values()
        .flatten()
        .flat_map(|result| &result.output_refs)
        .find(|handle| handle.output_kind() == &OutputKind::new("FrontendOutput"))
    else {
        return (session, None);
    };
    let typed = owner
        .storage()
        .typed_handle::<FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>>(
            handle,
            &OutputKind::new("FrontendOutput"),
        )
        .unwrap();
    let output = owner.storage().get(&typed).unwrap();
    (session, Some((*output).clone()))
}

fn current_caller_file(
    fixture: &Fixture,
    session: &mizar_driver::request::BuildSession,
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    role: u8,
) -> (
    mizar_proof::witness_store::ProofWitnessDraft,
    mizar_artifact::store::PublishedArtifactRead,
    mizar_artifact::proof_witness::ProofWitnessRef,
) {
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus, ProofWitnessRef},
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{
            PublishedArtifactPath, PublishedArtifactReadOptions, SchemaVersion,
            artifact_hash_domain, read_published_artifact, write_published_artifact,
        },
    };
    let produce: fn(&_, &_, &_, &_, &_, &_, &_, &_) -> _ = if role == 4 {
        mizar_proof::status::produce_source_unary_caller_ensures_e2_witness_draft
    } else if role == 3 {
        mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_witness_draft
    } else if role == 2 {
        mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_witness_draft
    } else if role == 1 {
        mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_witness_draft
    } else {
        mizar_proof::status::produce_source_unary_caller_ensures_e4_witness_draft
    };
    let draft = current_caller_products(ast, |source, typed, env, core, request| {
        produce(
            source,
            typed,
            env,
            core,
            request,
            &mizar_proof::policy::VerifierPolicy::development(),
            session.captured().snapshot(),
            "proof-witnesses/caller.json",
        )
        .map(|(_, _, draft)| draft)
    })
    .unwrap();
    let path = PublishedArtifactPath::new(draft.witness_path()).unwrap();
    let family = if role == 4 {
        "mizar-proof/source-unary-caller-ensures-e2-witness-file"
    } else if role == 3 {
        "mizar-proof/source-unary-caller-ensures-e1-inhabitation-witness-file"
    } else if role == 2 {
        "mizar-proof/source-unary-caller-ensures-e1-single-valuedness-witness-file"
    } else if role == 1 {
        "mizar-proof/source-unary-caller-ensures-e1-typing-witness-file"
    } else {
        "mizar-proof/source-unary-caller-ensures-e4-witness-file"
    };
    let domain = artifact_hash_domain(family, SchemaVersion::new(1, 0));
    let root = fixture.root.join("caller-files");
    let value = if role == 4 {
        draft.source_unary_caller_ensures_e2_file_value()
    } else if role == 3 {
        draft.source_unary_caller_ensures_e1_inhabitation_file_value()
    } else if role == 2 {
        draft.source_unary_caller_ensures_e1_single_valuedness_file_value()
    } else if role == 1 {
        draft.source_unary_caller_ensures_e1_typing_file_value()
    } else {
        draft.source_unary_caller_ensures_e4_file_value()
    }
    .unwrap();
    let written = write_published_artifact(&root, &path, &value, &domain, &[]).unwrap();
    let read = read_published_artifact(
        &root,
        &path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&domain),
            hash_excluded_paths: &[],
            expected_artifact_hash: Some(written.artifact_hash),
        },
    )
    .unwrap();
    let reference = ProofWitnessRef {
        schema_version: SchemaVersion::new(3, 0),
        obligation_id: draft.obligation_id().into(),
        obligation_fingerprint: draft.obligation_fingerprint().clone(),
        proof_status: ProofStatus::DischargedBuiltin,
        evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence,
        witness_path: path.as_str().into(),
        witness_artifact_hash: ArtifactHashRef::new(
            ArtifactHashClass::Artifact,
            family,
            SchemaVersion::new(1, 0),
            written.artifact_hash,
        ),
        kernel_acceptance: draft.kernel_acceptance().clone(),
    };
    (draft, read, reference)
}

#[test]
fn current_caller_file_genuine_disk_open_staging_is_pure() {
    use mizar_proof::status::{ArtifactStatusPublication, CurrentArtifactObligationStatus};
    let policy = mizar_proof::policy::VerifierPolicy::development();
    for role in [0, 1, 2, 3, 4] {
        let produce: fn(&_, &_, &_, &_, &_, &_, &_, &_) -> _ = if role == 4 {
            mizar_proof::status::produce_source_unary_caller_ensures_e2_witness_draft
        } else if role == 3 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_witness_draft
        } else if role == 2 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_witness_draft
        } else if role == 1 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_witness_draft
        } else {
            mizar_proof::status::produce_source_unary_caller_ensures_e4_witness_draft
        };
        let stage: fn(_, &_, &_) -> _ = if role == 4 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e2_file
        } else if role == 3 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_inhabitation_file
        } else if role == 2 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_single_valuedness_file
        } else if role == 1 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_typing_file
        } else {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e4_file
        };
        let consume: fn(&_, &_, _, &_, &_, &_) -> _ = if role == 4 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status
        } else if role == 3 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status
        } else if role == 2 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status
        } else if role == 1 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status
        } else {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status
        };
        for open in [false, true] {
            let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
            let ids = InMemorySessionIdAllocator::new();
            let snapshots = SnapshotRegistry::new();
            let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, open);
            let output = output.unwrap();
            let (draft, read, reference) =
                current_caller_file(&fixture, &session, output.ast.as_ref().unwrap(), role);
            let expected = stage(draft.clone(), &read, &reference).unwrap();
            let (projection, slice, fresh_draft) = current_caller_products(
                output.ast.as_ref().unwrap(),
                |source, typed, env, core, request| {
                    produce(
                        source,
                        typed,
                        env,
                        core,
                        request,
                        &policy,
                        session.captured().snapshot(),
                        read.path.as_str(),
                    )
                },
            )
            .unwrap();
            assert_eq!(fresh_draft, draft);
            assert_eq!(slice.status(), &mizar_vc::vc_ir::VcStatus::Open);
            assert_eq!(
                slice.completeness(),
                mizar_vc::dependency_slice::DependencySliceCompleteness::IncompleteUncacheable
            );
            assert!(!slice.unknowns().is_empty());
            assert!(slice.requires_cache_miss());
            assert!(!projection.reuse_metadata().cache_reuse_predicate_complete());
            assert_eq!(projection.accepted_witness_obligation_id(), None);
            assert_eq!(projection.artifact_publication().gap(), Some(mizar_proof::status::ArtifactPublicationGap::DischargedBuiltinWitnessUnsupported));
            let before = (
                session.clone(),
                output.clone(),
                draft.clone(),
                read.clone(),
                reference.clone(),
            );
            fixture.write(b"changed after capture; invalid source");
            for _ in 0..2 {
                let (status, actual_slice, staged) = consume(
                    &session,
                    &snapshots,
                    output.source.source_id,
                    &policy,
                    &read,
                    &reference,
                )
                .unwrap();
                assert_eq!(
                    (
                        status.vc(),
                        status.obligation_id(),
                        status.selected_class(),
                        status.projected_status(),
                        status.trusted_used_axioms(),
                        status.diagnostic_refs(),
                        status.explanation_ref(),
                        status.reuse_metadata(),
                    ),
                    (
                        projection.vc(),
                        projection.obligation_id(),
                        projection.selected_class(),
                        projection.projected_status(),
                        projection.trusted_used_axioms(),
                        projection.diagnostic_refs(),
                        projection.explanation_ref(),
                        projection.reuse_metadata(),
                    )
                );
                assert_eq!(
                    status.artifact_publication(),
                    ArtifactStatusPublication::Publishable(
                        CurrentArtifactObligationStatus::Accepted
                    )
                );
                assert_eq!(
                    status.accepted_witness_obligation_id(),
                    Some(projection.obligation_id())
                );
                assert_eq!(actual_slice, slice);
                assert_eq!(staged, expected);
                if role == 0 {
                    let actual = session
                        .consume_current_source_unary_caller_ensures_e4_witness_file(
                            &snapshots,
                            output.source.source_id,
                            &policy,
                            &read,
                            &reference,
                        )
                        .unwrap();
                    assert_eq!(actual, expected);
                }
                assert_eq!(
                    session.check_current_source_unary_caller_ensures(
                        &snapshots,
                        output.source.source_id,
                        &policy,
                    ),
                    Ok(true)
                );
            }
            assert_eq!((session, output, draft, read, reference), before);
        }
    }
}

#[test]
fn current_caller_file_rejects_coherently_rehashed_arbitrary_wire() {
    use mizar_artifact::store::{SchemaVersion, artifact_hash_domain};
    use mizar_proof::witness_store::ProofWitnessDraft;
    let policy = mizar_proof::policy::VerifierPolicy::development();
    for role in [0, 1, 2, 3, 4] {
        let consume: fn(&_, &_, _, &_, &_, &_) -> _ = if role == 4 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status
        } else if role == 3 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status
        } else if role == 2 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status
        } else if role == 1 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status
        } else {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status
        };
        let stage: fn(_, &_, &_) -> _ = if role == 4 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e2_file
        } else if role == 3 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_inhabitation_file
        } else if role == 2 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_single_valuedness_file
        } else if role == 1 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_typing_file
        } else {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e4_file
        };
        let produce: fn(&_, &_, &_, &_, &_, &_, &_, &_) -> _ = if role == 4 {
            mizar_proof::status::produce_source_unary_caller_ensures_e2_witness_draft
        } else if role == 3 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_witness_draft
        } else if role == 2 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_witness_draft
        } else if role == 1 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_witness_draft
        } else {
            mizar_proof::status::produce_source_unary_caller_ensures_e4_witness_draft
        };
        let recover: fn(&_, &_) -> _ = if role == 4 {
            mizar_proof::witness_store::read_source_unary_caller_ensures_e2_witness_file
        } else if role == 3 {
            mizar_proof::witness_store::read_source_unary_caller_ensures_e1_inhabitation_witness_file
        } else if role == 2 {
            mizar_proof::witness_store::read_source_unary_caller_ensures_e1_single_valuedness_witness_file
        } else if role == 1 {
            mizar_proof::witness_store::read_source_unary_caller_ensures_e1_typing_witness_file
        } else {
            mizar_proof::witness_store::read_source_unary_caller_ensures_e4_witness_file
        };
        let trusted: fn(&_, &_, &_, &_, &_, &_) -> _ = if role == 4 {
            mizar_proof::status::produce_source_unary_caller_ensures_e2_trusted_metadata_with_wire
        } else if role == 3 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_trusted_metadata_with_wire
        } else if role == 2 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_trusted_metadata_with_wire
        } else if role == 1 {
            mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_trusted_metadata_with_wire
        } else {
            mizar_proof::status::produce_source_unary_caller_ensures_e4_trusted_metadata_with_wire
        };
        let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
        let output = output.unwrap();
        let ast = output.ast.as_ref().unwrap();
        let (draft, read, reference) = current_caller_file(&fixture, &session, ast, role);
        let mut arbitrary = read.clone();
        let CanonicalJson::Object(fields) = &mut arbitrary.value else {
            unreachable!()
        };
        fields.insert("payload_bytes_hex".into(), CanonicalJson::string("00"));
        let domain = artifact_hash_domain(
            if role == 4 {
                "mizar-proof/source-unary-caller-ensures-e2-witness-file"
            } else if role == 3 {
                "mizar-proof/source-unary-caller-ensures-e1-inhabitation-witness-file"
            } else if role == 2 {
                "mizar-proof/source-unary-caller-ensures-e1-single-valuedness-witness-file"
            } else if role == 1 {
                "mizar-proof/source-unary-caller-ensures-e1-typing-witness-file"
            } else {
                "mizar-proof/source-unary-caller-ensures-e4-witness-file"
            },
            SchemaVersion::new(1, 0),
        );
        arbitrary.artifact_hash = Some(domain.hash(&arbitrary.value, &[]));
        let mut expected = reference.clone();
        expected.witness_artifact_hash.digest = arbitrary.artifact_hash.unwrap();
        assert_eq!(recover(&arbitrary, &expected), Ok(vec![0]));
        let supplied = current_caller_products(ast, |source, typed, env, core, request| {
            let (projection, _, _) = produce(
                source,
                typed,
                env,
                core,
                request,
                &policy,
                session.captured().snapshot(),
                draft.witness_path(),
            )?;
            let (trusted, _) = trusted(source, typed, env, core, request, &policy)?;
            ProofWitnessDraft::new(
                draft.obligation_id(),
                draft.obligation_anchor().clone(),
                draft.obligation_fingerprint().clone(),
                &projection,
                trusted,
                draft.payload_schema().clone(),
                vec![0],
                draft.witness_path(),
                draft.provenance().clone(),
            )
            .map_err(|error| error.to_string())
        })
        .unwrap();
        assert_eq!(
            stage(supplied, &arbitrary, &expected)
                .unwrap()
                .artifact_reference_candidate(),
            Some(&expected)
        );
        let mismatch = if role == 4 {
            "source unary caller ensures E2 witness file staging mismatch"
        } else if role == 3 {
            "source unary caller ensures E1 inhabitation witness file staging mismatch"
        } else if role == 2 {
            "source unary caller ensures E1 single-valuedness witness file staging mismatch"
        } else if role == 1 {
            "source unary caller ensures E1 typing witness file staging mismatch"
        } else {
            "source unary caller ensures E4 witness file staging mismatch"
        };
        assert_eq!(
            stage(draft.clone(), &arbitrary, &expected).unwrap_err(),
            mismatch
        );
        assert_eq!(
            consume(
                &session,
                &snapshots,
                output.source.source_id,
                &policy,
                &arbitrary,
                &expected,
            )
            .unwrap_err(),
            mismatch
        );
        assert_eq!(
            consume(
                &session,
                &snapshots,
                output.source.source_id,
                &policy,
                &read,
                &reference,
            )
            .map(|(_, _, staged)| staged),
            stage(draft, &read, &reference)
        );
    }
}

#[test]
fn current_caller_file_preserves_fresh_policy_file_ref_path_precedence() {
    use mizar_artifact::store::PublishedArtifactPath;
    for role in [0, 1, 2, 3, 4] {
        let consume: fn(&_, &_, _, &_, &_, &_) -> _ = if role == 4 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status
        } else if role == 3 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status
        } else if role == 2 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status
        } else if role == 1 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status
        } else {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status
        };
        let stage: fn(_, &_, &_) -> _ = if role == 4 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e2_file
        } else if role == 3 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_inhabitation_file
        } else if role == 2 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_single_valuedness_file
        } else if role == 1 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_typing_file
        } else {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e4_file
        };
        let fresh_consume: fn(&_, &_, &_, &_, &_, &_, &_, &_, &_) -> _ = if role == 4 {
            mizar_proof::status::consume_source_unary_caller_ensures_e2_witness_file_status
        } else if role == 3 {
            mizar_proof::status::consume_source_unary_caller_ensures_e1_inhabitation_witness_file_status
        } else if role == 2 {
            mizar_proof::status::consume_source_unary_caller_ensures_e1_single_valuedness_witness_file_status
        } else if role == 1 {
            mizar_proof::status::consume_source_unary_caller_ensures_e1_typing_witness_file_status
        } else {
            mizar_proof::status::consume_source_unary_caller_ensures_e4_witness_file_status
        };
        let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
        let output = output.unwrap();
        let (draft, read, reference) =
            current_caller_file(&fixture, &session, output.ast.as_ref().unwrap(), role);
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let staged = stage(draft, &read, &reference).unwrap();
        let mut malformed = read.clone();
        malformed.value = CanonicalJson::Null;
        let mut foreign_ref = reference.clone();
        foreign_ref.obligation_id = "foreign".into();
        let mut moved = read.clone();
        moved.path = PublishedArtifactPath::new("proof-witnesses/foreign.json").unwrap();
        let mut invalid_path = malformed.clone();
        invalid_path.path = PublishedArtifactPath::new("invalid").unwrap();
        for selected_policy in [
            policy.clone(),
            policy.clone().with_kernel_evidence_formats([]),
            policy
                .clone()
                .with_checker_schema_version(policy.checker_schema_version() + 1),
        ] {
            for (received, expected) in [
                (&read, &reference),
                (&malformed, &reference),
                (&read, &foreign_ref),
                (&moved, &reference),
                (&invalid_path, &reference),
            ] {
                let fresh = current_caller_products(
                    output.ast.as_ref().unwrap(),
                    |source, typed, env, core, request| {
                        fresh_consume(
                            source,
                            typed,
                            env,
                            core,
                            request,
                            &selected_policy,
                            session.captured().snapshot(),
                            received,
                            expected,
                        )
                        .map(|(_, _, staged)| staged)
                    },
                );
                if received == &read && expected == &reference && selected_policy == policy {
                    assert_eq!(fresh, Ok(staged.clone()));
                } else {
                    assert!(fresh.is_err());
                }
                assert_eq!(
                    consume(
                        &session,
                        &snapshots,
                        output.source.source_id,
                        &selected_policy,
                        received,
                        expected,
                    )
                    .map(|(_, _, staged)| staged),
                    fresh
                );
                let mut stale = session.request().snapshot_input();
                stale.verifier_config_hash = hash(99);
                snapshots
                    .create_snapshot(session.request().id, stale)
                    .unwrap();
                assert_eq!(
                    consume(
                        &session,
                        &snapshots,
                        output.source.source_id,
                        &selected_policy,
                        received,
                        expected,
                    ),
                    Err("algorithms.driver.current_capture_required".into())
                );
                snapshots
                    .create_snapshot(session.request().id, session.request().snapshot_input())
                    .unwrap();
                assert_eq!(
                    consume(
                        &session,
                        &snapshots,
                        output.source.source_id,
                        &policy,
                        &read,
                        &reference,
                    )
                    .map(|(_, _, staged)| staged),
                    Ok(staged.clone())
                );
            }
        }
    }
}

#[test]
fn driver_current_caller_ensures_stored_captures_are_pure() {
    for ((consume, lower), role) in [
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, _, &_, _, &_, &_, &_) -> _,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, &_, _, &_, &_, &_) -> _,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e2_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status,
        ),
    ]
    .into_iter()
    .zip(0u8..)
    {
        let policy = mizar_proof::policy::VerifierPolicy::development();
        for open in [false, true] {
            let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
            let ids = InMemorySessionIdAllocator::new();
            let snapshots = SnapshotRegistry::new();
            let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, open);
            let output = output.unwrap();
            assert!(output.diagnostics.is_empty());
            let expected = current_caller_lower(output.ast.as_ref().unwrap(), &policy);
            assert_eq!(expected, Ok(true));
            let mut driver = CompilerDriver::new(PhaseRegistryBuilder::new().build().unwrap());
            let (_, submit) = fixture.submit_request(vec![], vec![]);
            let submission = driver
                .submit_captured(
                    session.clone(),
                    &ids,
                    &snapshots,
                    submit,
                    Default::default(),
                )
                .unwrap();
            assert_eq!(
                submission.status,
                DriverSubmissionStatus::BlockedByMissingPhaseServices
            );
            let (_, read, reference) =
                current_caller_file(&fixture, &session, output.ast.as_ref().unwrap(), role);
            let before = driver.session(session.id()).unwrap().clone();
            let expected_status = lower(
                    &before,
                    &snapshots,
                    output.source.source_id,
                    &policy,
                    &read,
                    &reference,
                )
                .unwrap();
            assert_eq!(expected_status.1.status(), &mizar_vc::vc_ir::VcStatus::Open);
            assert_eq!(
                expected_status.1.completeness(),
                mizar_vc::dependency_slice::DependencySliceCompleteness::IncompleteUncacheable
            );
            assert!(!expected_status.1.unknowns().is_empty());
            assert!(expected_status.1.requires_cache_miss());
            assert!(
                !expected_status
                    .0
                    .reuse_metadata()
                    .cache_reuse_predicate_complete()
            );
            assert_eq!(
                consume(
                    &driver,
                    session.id(),
                    &snapshots,
                    output.source.source_id,
                    &policy,
                    &read,
                    &reference,
                ),
                Ok(expected_status.clone())
            );
            let file_before = (read.clone(), reference.clone());
            fixture.write(b"changed after capture; invalid source");
            for _ in 0..2 {
                assert_eq!(
                    driver.check_current_source_unary_caller_ensures(
                        session.id(),
                        &snapshots,
                        output.source.source_id,
                        &policy
                    ),
                    expected
                );
                assert_eq!(
                    consume(
                        &driver,
                        session.id(),
                        &snapshots,
                        output.source.source_id,
                        &policy,
                        &read,
                        &reference,
                    ),
                    Ok(expected_status.clone())
                );
            }
            assert_eq!((read, reference), file_before);
            assert_eq!(driver.session(session.id()), Some(&before));
            assert_eq!(before.captured(), session.captured());
        }
    }
}

#[test]
fn driver_current_caller_ensures_selects_only_stored_sessions() {
    for ((consume, lower), role) in [
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, _, &_, _, &_, &_, &_) -> _,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, &_, _, &_, &_, &_) -> _,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e2_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status,
        ),
    ]
    .into_iter()
    .zip(0u8..)
    {
        let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut session, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
        let output = output.unwrap();
        let source = output.source.source_id;
        let (_, read, reference) =
            current_caller_file(&fixture, &session, output.ast.as_ref().unwrap(), role);
        let mut malformed = read.clone();
        malformed.value = CanonicalJson::Null;
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let denied = policy.clone().with_kernel_evidence_formats([]);
        let mut driver = CompilerDriver::new(PhaseRegistryBuilder::new().build().unwrap());
        let (_, submit) = fixture.submit_request(vec![], vec![]);
        driver
            .submit_captured(
                session.clone(),
                &ids,
                &snapshots,
                submit,
                Default::default(),
            )
            .unwrap();
        let before = driver.session(session.id()).unwrap().clone();
        let unknown = ids.next_session_id().unwrap();
        assert!(driver.session(unknown).is_none());
        assert_eq!(
            driver.check_current_source_unary_caller_ensures(unknown, &snapshots, source, &policy),
            Err("algorithms.driver.unknown_session".into())
        );
        let mut foreign = ids
            .next_source_id(session.captured().snapshot().id)
            .unwrap();
        if foreign == source {
            foreign = ids
                .next_source_id(session.captured().snapshot().id)
                .unwrap();
        }
        assert_ne!(foreign, source);
        assert_eq!(
            driver.check_current_source_unary_caller_ensures(
                session.id(),
                &snapshots,
                foreign,
                &policy
            ),
            Err("algorithms.driver.source_not_captured".into())
        );
        for (selected, requested, error) in [
            (unknown, source, "algorithms.driver.unknown_session"),
            (
                session.id(),
                foreign,
                "algorithms.driver.source_not_captured",
            ),
        ] {
            assert_eq!(
                consume(
                    &driver, selected, &snapshots, requested, &denied, &malformed, &reference
                ),
                Err(error.into())
            );
        }
        let expected = lower(
            &before, &snapshots, source, &policy, &read, &reference,
        );
        assert!(expected.is_ok());
        let mut cloned = session.clone();
        assert!(session.cancel());
        assert!(cloned.finish(BuildSessionOutcome::Superseded));
        for changed in [session, cloned] {
            assert_eq!(
                changed.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
                Err("algorithms.driver.current_capture_required".into())
            );
            assert_eq!(
                driver.check_current_source_unary_caller_ensures(
                    changed.id(),
                    &snapshots,
                    source,
                    &policy
                ),
                Ok(true)
            );
            assert_eq!(
                lower(
                    &changed, &snapshots, source, &denied, &malformed, &reference,
                ),
                Err("algorithms.driver.current_capture_required".into())
            );
            assert_eq!(
                consume(
                    &driver,
                    changed.id(),
                    &snapshots,
                    source,
                    &policy,
                    &read,
                    &reference
                ),
                expected
            );
        }
        assert_eq!(driver.session(before.id()), Some(&before));
    }
}

#[test]
fn driver_current_caller_ensures_refuses_older_lane_generations() {
    for ((consume, lower), role) in [
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, _, &_, _, &_, &_, &_) -> _,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, &_, _, &_, &_, &_) -> _,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e2_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status,
        ),
    ]
    .into_iter()
    .zip(0u8..)
    {
        let policy = mizar_proof::policy::VerifierPolicy::development();
        for same_snapshot in [false, true] {
            let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
            let ids = InMemorySessionIdAllocator::new();
            let snapshots = SnapshotRegistry::new();
            let (old, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
            let output = output.unwrap();
            let source = output.source.source_id;
            let (_, read, reference) =
                current_caller_file(&fixture, &old, output.ast.as_ref().unwrap(), role);
            let mut driver = CompilerDriver::new(PhaseRegistryBuilder::new().build().unwrap());
            let (_, submit) = fixture.submit_request(vec![], vec![]);
            driver
                .submit_captured(old.clone(), &ids, &snapshots, submit, Default::default())
                .unwrap();
            let (mut draft, submit) = fixture.submit_request(vec![], vec![]);
            draft.generation = BuildRequestGeneration::new(1);
            let newer = if same_snapshot {
                draft.source_inputs = old.request().source_inputs.clone();
                driver
                    .submit(draft, &ids, &snapshots, submit, Default::default())
                    .unwrap()
            } else {
                draft.source_inputs.versions.clear();
                draft.verifier_config = VerifierConfigInput::new(hash(3));
                let (loader, _, input) = &old.captured().native_sources().unwrap()[0];
                let newer = draft
                    .capture_sources(&ids, &snapshots, vec![(loader.clone(), input.clone())])
                    .unwrap();
                driver
                    .submit_captured(newer, &ids, &snapshots, submit, Default::default())
                    .unwrap()
            };
            assert_eq!(
                newer.publication_decision,
                mizar_driver::request::PublicationDecision::Current
            );
            let newer_output = (!same_snapshot).then(|| {
                let inputs = SourceLoadInputs {
                    captured: Some(newer.session.captured()),
                    snapshot: newer.session.captured().snapshot(),
                    build_plan: newer.build_plan.as_ref().unwrap(),
                    module_index: newer.module_index.as_ref().unwrap(),
                    allocator: &ids,
                };
                let (_, loaded, input) = &newer.session.captured().native_sources().unwrap()[0];
                mizar_frontend::orchestration::Frontend::new(
                    mizar_frontend::source::FrontendSourceLoader::new(DiskSourceLoader::new(
                        fixture.root.join("alpha"),
                    )),
                    inputs.dependency_lexical_provider(&[]),
                    MizarParserSeam,
                )
                .run_loaded(mizar_frontend::source::source_unit_from_loaded(
                    loaded.clone(),
                    mizar_frontend::source::diagnostic_file_path(input),
                ))
                .unwrap()
            });
            let newer = newer.session;
            assert_eq!(
                newer.captured().snapshot().id == old.captured().snapshot().id,
                same_snapshot
            );
            assert!(snapshots.is_current_for_request(old.captured().snapshot().id, old.request().id));
            assert_eq!(
                driver
                    .session(old.id())
                    .unwrap()
                    .check_current_source_unary_caller_ensures(&snapshots, source, &policy),
                Ok(true)
            );
            assert!(
                lower(
                        driver.session(old.id()).unwrap(), &snapshots, source, &policy, &read, &reference,
                    )
                    .is_ok()
            );
            assert_eq!(
                consume(
                    &driver,
                    old.id(),
                    &snapshots,
                    source,
                    &policy,
                    &read,
                    &reference
                ),
                Err("algorithms.driver.current_session_required".into())
            );
            assert_eq!(
                driver.check_current_source_unary_caller_ensures(old.id(), &snapshots, source, &policy),
                Err("algorithms.driver.current_session_required".into())
            );
            assert_eq!(
                driver.check_current_source_unary_caller_ensures(
                    newer.id(),
                    &snapshots,
                    newer.request().source_inputs.versions[0].source_id,
                    &policy
                ),
                if same_snapshot {
                    Err("algorithms.driver.native_capture_required".into())
                } else {
                    Ok(true)
                }
            );
            let (new_read, new_reference) = if same_snapshot {
                (read, reference)
            } else {
                let (_, read, reference) = current_caller_file(
                    &fixture,
                    &newer,
                    newer_output.as_ref().unwrap().ast.as_ref().unwrap(),
                    role,
                );
                (read, reference)
            };
            let source = newer.request().source_inputs.versions[0].source_id;
            let expected = lower(
                    driver.session(newer.id()).unwrap(), &snapshots,
                    source,
                    &policy,
                    &new_read,
                    &new_reference,
                );
            if same_snapshot {
                assert_eq!(
                    expected,
                    Err("algorithms.driver.native_capture_required".into())
                );
            } else {
                assert!(expected.is_ok());
            }
            assert_eq!(
                consume(
                    &driver,
                    newer.id(),
                    &snapshots,
                    source,
                    &policy,
                    &new_read,
                    &new_reference
                ),
                expected
            );
        }
    }
}

#[test]
fn driver_current_caller_ensures_preserves_policy_and_registry_precedence() {
    for ((consume, lower), role) in [
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, _, &_, _, &_, &_, &_) -> _,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, &_, _, &_, &_, &_) -> _,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e2_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status,
        ),
    ]
    .into_iter()
    .zip(0u8..)
    {
        let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, true);
        let output = output.unwrap();
        let source = output.source.source_id;
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let mut driver = CompilerDriver::new(PhaseRegistryBuilder::new().build().unwrap());
        let (_, submit) = fixture.submit_request(vec![], vec![]);
        driver
            .submit_captured(
                session.clone(),
                &ids,
                &snapshots,
                submit,
                Default::default(),
            )
            .unwrap();
        let (_, read, reference) =
            current_caller_file(&fixture, &session, output.ast.as_ref().unwrap(), role);
        let mut malformed = read.clone();
        malformed.value = CanonicalJson::Null;
        let mut foreign_ref = reference.clone();
        foreign_ref.obligation_id = "foreign".into();
        let mut moved = read.clone();
        moved.path =
            mizar_artifact::store::PublishedArtifactPath::new("proof-witnesses/foreign.json").unwrap();
        let mut invalid_path = malformed.clone();
        invalid_path.path = mizar_artifact::store::PublishedArtifactPath::new("invalid").unwrap();
        for requested in [
            policy.clone(),
            policy.clone().with_kernel_evidence_formats([]),
            policy
                .clone()
                .with_checker_schema_version(policy.checker_schema_version() + 1),
        ] {
            let expected = current_caller_lower(output.ast.as_ref().unwrap(), &requested);
            if requested != policy {
                assert_eq!(
                    expected,
                    Err("algorithm.proof.unary_caller_e1_typing_policy_rejected".into())
                );
            }
            assert_eq!(
                driver.check_current_source_unary_caller_ensures(
                    session.id(),
                    &snapshots,
                    source,
                    &requested
                ),
                expected
            );
            for (received, expected_ref) in [
                (&read, &reference),
                (&malformed, &reference),
                (&read, &foreign_ref),
                (&moved, &reference),
                (&invalid_path, &reference),
            ] {
                let expected = lower(
                        driver.session(session.id()).unwrap(), &snapshots,
                        source,
                        &requested,
                        received,
                        expected_ref,
                    );
                assert_eq!(
                    expected.is_ok(),
                    requested == policy && received == &read && expected_ref == &reference
                );
                assert_eq!(
                    consume(
                        &driver,
                        session.id(),
                        &snapshots,
                        source,
                        &requested,
                        received,
                        expected_ref
                    ),
                    expected
                );
                let mut replaced = session.request().snapshot_input();
                replaced.verifier_config_hash = hash(99);
                snapshots
                    .create_snapshot(session.request().id, replaced)
                    .unwrap();
                assert_eq!(
                    driver.check_current_source_unary_caller_ensures(
                        session.id(),
                        &snapshots,
                        source,
                        &requested
                    ),
                    Err("algorithms.driver.current_session_required".into())
                );
                assert_eq!(
                    consume(
                        &driver,
                        session.id(),
                        &snapshots,
                        source,
                        &requested,
                        received,
                        expected_ref
                    ),
                    Err("algorithms.driver.current_session_required".into())
                );
                snapshots
                    .create_snapshot(session.request().id, session.request().snapshot_input())
                    .unwrap();
                assert_eq!(
                    consume(
                        &driver,
                        session.id(),
                        &snapshots,
                        source,
                        &requested,
                        received,
                        expected_ref
                    ),
                    expected
                );
            }
            assert_eq!(
                driver.check_current_source_unary_caller_ensures(
                    session.id(),
                    &snapshots,
                    source,
                    &policy
                ),
                Ok(true)
            );
        }
    }
}

#[test]
fn driver_current_caller_ensures_preserves_current_source_error() {
    for ((consume, lower), role) in [
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, _, &_, _, &_, &_, &_) -> _,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status as fn(&_, &_, _, &_, &_, &_) -> _,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status,
        ),
        (
            CompilerDriver::consume_current_source_unary_caller_ensures_e2_witness_file_status,
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status,
        ),
    ]
    .into_iter()
    .zip(0u8..)
    {
        let original = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let original_ids = InMemorySessionIdAllocator::new();
        let original_snapshots = SnapshotRegistry::new();
        let (original_session, original_output) =
            current_caller_capture(&original, &original_ids, &original_snapshots, false);
        let (_, mut malformed, reference) = current_caller_file(
            &original,
            &original_session,
            original_output.unwrap().ast.as_ref().unwrap(),
            role,
        );
        malformed.value = CanonicalJson::Null;
        let text = CURRENT_CALLER_SOURCE.replace("result = b", "b = result");
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
        let output = output.unwrap();
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let expected = current_caller_lower(output.ast.as_ref().unwrap(), &policy);
        assert!(expected.is_err());
        let mut driver = CompilerDriver::new(PhaseRegistryBuilder::new().build().unwrap());
        let (_, submit) = fixture.submit_request(vec![], vec![]);
        driver
            .submit_captured(
                session.clone(),
                &ids,
                &snapshots,
                submit,
                Default::default(),
            )
            .unwrap();
        assert_eq!(
            driver.check_current_source_unary_caller_ensures(
                session.id(),
                &snapshots,
                output.source.source_id,
                &policy
            ),
            expected
        );
        let lower = lower(
            &session, &snapshots,
            output.source.source_id,
            &policy,
            &malformed,
            &reference,
        );
        let expected = expected.unwrap_err();
        assert_eq!(lower, Err(expected.clone()));
        assert_eq!(
            consume(
                &driver, session.id(),
                &snapshots,
                output.source.source_id,
                &policy,
                &malformed,
                &reference,
            ),
            Err(expected)
        );
    }
}

#[test]
fn current_caller_ensures_captured_variants_are_pure_and_do_not_reload() {
    let policy = mizar_proof::policy::VerifierPolicy::development();
    for text in [
        CURRENT_CALLER_SOURCE.to_owned(),
        CURRENT_CALLER_SOURCE.replace("definition let b", ":: capture trivia\ndefinition let b"),
        CURRENT_CALLER_SOURCE
            .replace("child", "inner")
            .replace("caller", "outer")
            .replace("let a be", "let formal be")
            .replace("(a)", "(formal)")
            .replace("return a;", "return formal;")
            .replace("let b be", "let actual be")
            .replace("(b)", "(actual)")
            .replace("= b", "= actual"),
        CURRENT_CALLER_SOURCE.replace("algorithm", "terminating algorithm"),
    ] {
        for open in [false, true] {
            let fixture = Fixture::new(text.as_bytes());
            let ids = InMemorySessionIdAllocator::new();
            let snapshots = SnapshotRegistry::new();
            let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, open);
            let output = output.unwrap();
            assert!(output.diagnostics.is_empty());
            let expected = current_caller_lower(output.ast.as_ref().unwrap(), &policy);
            assert_eq!(expected, Ok(true));
            let before = (session.clone(), output.clone());
            fixture.write(b"changed after capture; invalid source");
            for _ in 0..2 {
                assert_eq!(
                    session.check_current_source_unary_caller_ensures(
                        &snapshots,
                        output.source.source_id,
                        &policy
                    ),
                    expected
                );
            }
            assert_eq!((session, output), before);
        }
    }
}

#[test]
fn current_caller_ensures_requires_original_native_capture_and_recovers() {
    for role in [0, 1, 2, 3, 4] {
        let consume: fn(&_, &_, _, &_, &_, &_) -> _ = if role == 4 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status
        } else if role == 3 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status
        } else if role == 2 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status
        } else if role == 1 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status
        } else {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status
        };
        let stage: fn(_, &_, &_) -> _ = if role == 4 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e2_file
        } else if role == 3 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_inhabitation_file
        } else if role == 2 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_single_valuedness_file
        } else if role == 1 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_typing_file
        } else {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e4_file
        };
        let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, true);
        let output = output.unwrap();
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let source = output.source.source_id;
        let expected = current_caller_lower(output.ast.as_ref().unwrap(), &policy);
        let (draft_file, read, reference) =
            current_caller_file(&fixture, &session, output.ast.as_ref().unwrap(), role);
        let staged = stage(draft_file, &read, &reference).unwrap();
        let mut malformed = read.clone();
        malformed.value = CanonicalJson::Null;
        let denied = policy.clone().with_kernel_evidence_formats([]);
        let (draft, _) = fixture.submit_request(vec![], vec![]);
        let non_native = draft
            .allocate(&ids)
            .unwrap()
            .capture_snapshot(&snapshots)
            .unwrap();
        assert_eq!(
            non_native.check_current_source_unary_caller_ensures(
                &snapshots,
                non_native.request().source_inputs.versions[0].source_id,
                &policy
            ),
            Err("algorithms.driver.native_capture_required".into())
        );
        assert_eq!(
            consume(
                &non_native,
                &snapshots,
                source,
                &denied,
                &malformed,
                &reference,
            ),
            Err("algorithms.driver.native_capture_required".into())
        );
        snapshots
            .create_snapshot(session.request().id, session.request().snapshot_input())
            .unwrap();
        let mut foreign = ids
            .next_source_id(session.captured().snapshot().id)
            .unwrap();
        if foreign == source {
            foreign = ids
                .next_source_id(session.captured().snapshot().id)
                .unwrap();
        }
        assert_eq!(
            session.check_current_source_unary_caller_ensures(&snapshots, foreign, &policy),
            Err("algorithms.driver.source_not_captured".into())
        );
        assert_eq!(
            consume(
                &session, &snapshots, foreign, &denied, &malformed, &reference,
            ),
            Err("algorithms.driver.source_not_captured".into())
        );
        let (loader, _, input) = &session.captured().native_sources().unwrap()[0];
        for replace_raw in [false, true] {
            let mut replacement = input.clone();
            if let SourceOriginInput::OpenBuffer {
                expected_version,
                actual_version,
                text,
                ..
            } = &mut replacement.origin
            {
                if replace_raw {
                    *text = std::sync::Arc::from(format!("\u{feff}{CURRENT_CALLER_SOURCE}"));
                } else {
                    *expected_version = 8;
                    *actual_version = 8;
                }
            }
            let original = session.request().snapshot_input();
            let (replaced, _, loaded) = snapshots
                .load_snapshot(
                    session.request().id,
                    (
                        original.workspace_root.clone(),
                        original.dependency_artifacts.clone(),
                        original.lockfile_hash,
                        original.toolchain.clone(),
                        original.verifier_config_hash,
                    ),
                    vec![(loader.clone(), replacement)],
                )
                .unwrap();
            assert_eq!(replaced.id, session.captured().snapshot().id);
            assert_ne!(loaded[0].0.source_id, source);
            assert_ne!(replaced.source_versions, original.source_versions);
            assert_eq!(
                session.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
                Err("algorithms.driver.current_capture_required".into())
            );
            assert_eq!(
                consume(
                    &session, &snapshots, source, &denied, &malformed, &reference,
                ),
                Err("algorithms.driver.current_capture_required".into())
            );
            snapshots
                .create_snapshot(session.request().id, original)
                .unwrap();
            assert_eq!(
                session.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
                expected
            );
            assert_eq!(
                consume(&session, &snapshots, source, &policy, &read, &reference,)
                    .map(|(_, _, staged)| staged),
                Ok(staged.clone())
            );
        }
    }
}

#[test]
fn current_caller_ensures_checks_complete_snapshot_and_lifecycle() {
    for role in [0, 1, 2, 3, 4] {
        let consume: fn(&_, &_, _, &_, &_, &_) -> _ = if role == 4 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status
        } else if role == 3 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status
        } else if role == 2 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status
        } else if role == 1 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status
        } else {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status
        };
        let stage: fn(_, &_, &_) -> _ = if role == 4 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e2_file
        } else if role == 3 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_inhabitation_file
        } else if role == 2 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_single_valuedness_file
        } else if role == 1 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_typing_file
        } else {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e4_file
        };
        let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
        let output = output.unwrap();
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let source = output.source.source_id;
        let expected = current_caller_lower(output.ast.as_ref().unwrap(), &policy);
        let (draft, read, reference) =
            current_caller_file(&fixture, &session, output.ast.as_ref().unwrap(), role);
        let staged = stage(draft, &read, &reference).unwrap();
        let mut malformed = read.clone();
        malformed.value = CanonicalJson::Null;
        let denied = policy.clone().with_kernel_evidence_formats([]);
        let original = session.request().snapshot_input();
        fs::write(
            fixture.root.join("alpha/src/other.miz"),
            CURRENT_CALLER_SOURCE,
        )
        .unwrap();
        for field in 0..13 {
            let mut changed = original.clone();
            let version = &mut changed.source_versions[0];
            match field {
                0 => {
                    version.source_id = ids
                        .next_source_id(session.captured().snapshot().id)
                        .unwrap();
                    if version.source_id == source {
                        version.source_id = ids
                            .next_source_id(session.captured().snapshot().id)
                            .unwrap();
                    }
                }
                1 => version.package_id = PackageId::new("other"),
                2 => version.module_path = ModulePath::new("other"),
                3 => {
                    version.normalized_path =
                        normalize_path(&fixture.root.join("alpha"), Path::new("src/other.miz"))
                            .unwrap()
                }
                4 => version.source_hash = hash(91),
                5 => version.edition = Edition::new("2026"),
                6 => version.origin = SourceOrigin::OpenBuffer { version: 9 },
                7 => {
                    changed.workspace_root =
                        WorkspaceRoot::new(fixture.root.join("other").to_string_lossy())
                }
                8 => changed
                    .dependency_artifacts
                    .push(DependencyArtifactRef::new("other", hash(92))),
                9 => changed.lockfile_hash = hash(93),
                10 => changed.toolchain = ToolchainInfo::new("other"),
                11 => changed.verifier_config_hash = hash(94),
                _ => changed.source_versions.clear(),
            }
            snapshots
                .create_snapshot(session.request().id, changed)
                .unwrap();
            assert_eq!(
                session.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
                Err("algorithms.driver.current_capture_required".into()),
                "field {field}"
            );
            assert_eq!(
                consume(
                    &session, &snapshots, source, &denied, &malformed, &reference,
                ),
                Err("algorithms.driver.current_capture_required".into()),
                "field {field}"
            );
            snapshots
                .create_snapshot(session.request().id, original.clone())
                .unwrap();
            assert_eq!(
                session.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
                expected
            );
            assert_eq!(
                consume(&session, &snapshots, source, &policy, &read, &reference,)
                    .map(|(_, _, staged)| staged),
                Ok(staged.clone())
            );
        }
        for outcome in [
            None,
            Some(BuildSessionOutcome::Cancelled),
            Some(BuildSessionOutcome::Superseded),
        ] {
            let mut stopped = session.clone();
            assert!(if let Some(outcome) = outcome {
                stopped.finish(outcome)
            } else {
                stopped.cancel()
            });
            assert_eq!(
                stopped.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
                Err("algorithms.driver.current_capture_required".into())
            );
            assert_eq!(
                consume(
                    &stopped, &snapshots, source, &denied, &malformed, &reference,
                ),
                Err("algorithms.driver.current_capture_required".into())
            );
        }
        assert_eq!(
            session.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
            expected
        );
    }
}

#[test]
fn current_caller_ensures_preserves_policy_errors_and_stale_precedence() {
    let fixture = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
    let output = output.unwrap();
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let source = output.source.source_id;
    let ast = output.ast.as_ref().unwrap();
    for denied in [
        policy.clone().with_kernel_evidence_formats([]),
        policy
            .clone()
            .with_checker_schema_version(policy.checker_schema_version() + 1),
    ] {
        let expected = current_caller_lower(ast, &denied);
        assert_eq!(
            expected,
            Err("algorithm.proof.unary_caller_e1_typing_policy_rejected".into())
        );
        assert_eq!(
            session.check_current_source_unary_caller_ensures(&snapshots, source, &denied),
            expected
        );
        assert_eq!(
            session.check_current_source_unary_caller_ensures(&snapshots, source, &policy),
            Ok(true)
        );
        let mut stale = session.request().snapshot_input();
        stale.verifier_config_hash = hash(99);
        snapshots
            .create_snapshot(session.request().id, stale)
            .unwrap();
        assert_eq!(
            session.check_current_source_unary_caller_ensures(&snapshots, source, &denied),
            Err("algorithms.driver.current_capture_required".into())
        );
        snapshots
            .create_snapshot(session.request().id, session.request().snapshot_input())
            .unwrap();
    }
}

#[test]
fn current_caller_ensures_preserves_source_refusals_and_rejects_imports() {
    for role in [0, 1, 2, 3, 4] {
        let consume: fn(&_, &_, _, &_, &_, &_) -> _ = if role == 4 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status
        } else if role == 3 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status
        } else if role == 2 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status
        } else if role == 1 {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status
        } else {
            mizar_driver::request::BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status
        };
        let stage: fn(_, &_, &_) -> _ = if role == 4 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e2_file
        } else if role == 3 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_inhabitation_file
        } else if role == 2 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_single_valuedness_file
        } else if role == 1 {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e1_typing_file
        } else {
            mizar_proof::witness_store::ProofWitnessDraft::stage_source_unary_caller_ensures_e4_file
        };
        let policy = mizar_proof::policy::VerifierPolicy::development();
        let original = Fixture::new(CURRENT_CALLER_SOURCE.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (original_session, output) = current_caller_capture(&original, &ids, &snapshots, false);
        let output = output.unwrap();
        let (draft, read, reference) = current_caller_file(
            &original,
            &original_session,
            output.ast.as_ref().unwrap(),
            role,
        );
        let staged = stage(draft, &read, &reference).unwrap();
        let mut malformed = read.clone();
        malformed.value = CanonicalJson::Null;
        for text in [
            CURRENT_CALLER_SOURCE.replace("result = b", "b = result"),
            CURRENT_CALLER_SOURCE.replace(" ensures result = b", ""),
            CURRENT_CALLER_SOURCE.replace("return child(b)", "return b"),
            "definition algorithm broken( -> object".into(),
            format!("import alpha.other; {CURRENT_CALLER_SOURCE}"),
        ] {
            let fixture = Fixture::new(text.as_bytes());
            let ids = InMemorySessionIdAllocator::new();
            let snapshots = SnapshotRegistry::new();
            let (session, output) = current_caller_capture(&fixture, &ids, &snapshots, false);
            let actual = session.check_current_source_unary_caller_ensures(
                &snapshots,
                session.request().source_inputs.versions[0].source_id,
                &policy,
            );
            let fresh = if role == 4 && !text.starts_with("import") {
                if let Some(ast) = output.as_ref().and_then(|output| output.ast.as_ref()) {
                    current_caller_products(ast, |source, typed, env, core, request| {
                        mizar_proof::status::produce_source_unary_caller_ensures_e2_witness_draft(
                            source,
                            typed,
                            env,
                            core,
                            request,
                            &policy,
                            session.captured().snapshot(),
                            read.path.as_str(),
                        )
                        .map(|_| true)
                    })
                } else {
                    actual.clone()
                }
            } else {
                actual.clone()
            };
            assert_eq!(
                consume(
                    &session,
                    &snapshots,
                    session.request().source_inputs.versions[0].source_id,
                    &policy,
                    &malformed,
                    &reference,
                )
                .unwrap_err(),
                fresh.unwrap_err()
            );
            if text.starts_with("import") {
                assert_eq!(actual, Err("algorithms.driver.imports_unsupported".into()));
            } else if text.contains("broken") {
                assert_eq!(actual, Err("algorithms.driver.lexing_diagnostics".into()));
            } else {
                let output = output.unwrap();
                let expected = current_caller_lower(output.ast.as_ref().unwrap(), &policy);
                assert!(expected.is_err());
                assert_eq!(actual, expected);
            }
        }
        assert_eq!(
            consume(
                &original_session,
                &snapshots,
                output.source.source_id,
                &policy,
                &read,
                &reference,
            )
            .map(|(_, _, staged)| staged),
            Ok(staged)
        );
    }
}

#[test]
fn native_algorithm_core_storage_replays_genuine_outputs() {
    use mizar_checker::typed_ast::{TypedArena, TypedNode, TypedNodeId};
    use mizar_core::{
        control_flow::{
            ControlFlowObligationSiteKind, build_control_flow_ir, build_obligation_seed_handoff,
        },
        core_ir::{
            CoreAlgorithmStmtKind, CoreFormulaKind, ObligationSeedKind, ObligationSeedStatus,
        },
    };
    use mizar_driver::{
        native_algorithm_core_from_storage_bytes, native_algorithm_core_storage_bytes,
    };
    for text in [
        include_str!(
            "../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz"
        ),
        include_str!(
            "../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_var_const_assert_001.miz"
        ),
        include_str!(
            "../../../../tests/miz/fail/algorithms/fail_proof_verification_algorithm_ensures_unprovable_001.miz"
        ),
        "definition\n :: alpha/trivia control\n let b be object;\n algorithm loopalgo(b) -> object ensures result = b do\n var y := b;\n while not y = b do invariant y = y; y := b; end;\n return y; end; end;\n",
    ] {
        for open in [false, true] {
            for threshold in [usize::MAX, 0] {
                let fixture = Fixture::new(text.as_bytes());
                let ids = InMemorySessionIdAllocator::new();
                let snapshots = SnapshotRegistry::new();
                let (mut draft, submit) = fixture.submit_request(vec![], vec![]);
                draft.source_inputs.versions.clear();
                let descriptor = SourceInput {
                    package_id: fixture.version.package_id.clone(),
                    module_path: fixture.version.module_path.clone(),
                    normalized_path: fixture.version.normalized_path.clone(),
                    edition: fixture.version.edition.clone(),
                    origin: if open {
                        SourceOriginInput::OpenBuffer {
                            uri: format!(
                                "file://{}",
                                fixture.root.join("alpha/src/main.miz").display()
                            ),
                            expected_version: 7,
                            actual_version: 7,
                            text: std::sync::Arc::from(text),
                        }
                    } else {
                        SourceOriginInput::Disk {
                            path: "src/main.miz".into(),
                        }
                    },
                };
                if open {
                    fixture.write(&[0xff]);
                }
                let session = draft
                    .capture_sources(
                        &ids,
                        &snapshots,
                        vec![(
                            DiskSourceLoader::new(fixture.root.join("alpha")),
                            descriptor.clone(),
                        )],
                    )
                    .unwrap();
                let snapshot = session.captured().snapshot().id;
                let module = mizar_build::module_index::ModuleId::new(
                    PackageId::new("alpha"),
                    ModulePath::new("main"),
                );
                let unit = WorkUnit::Module {
                    module: module.clone(),
                };
                let owner = publisher(snapshot, threshold, &unit);
                allow_frontend(&owner, &unit);
                let mut builder = PhaseRegistryBuilder::new();
                builder.register_source_load();
                builder.register_frontend(vec![]);
                let submission = CompilerDriver::new(builder.build().unwrap())
                    .with_output_publisher(owner.clone())
                    .submit_captured(session, &ids, &snapshots, submit, Default::default())
                    .unwrap();
                let (inputs, _) = native_disk_lookup_context(&submission, &ids);
                let parent = submission
                    .scheduler_run
                    .as_ref()
                    .unwrap()
                    .phase_results
                    .values()
                    .flatten()
                    .flat_map(|result| &result.output_refs)
                    .find(|handle| handle.output_kind() == &OutputKind::new("FrontendOutput"))
                    .unwrap();
                assert_eq!(
                    parent.placement() == &StoragePlacement::Resident,
                    threshold != 0
                );
                let (_, loaded, captured_input) =
                    &inputs.captured.unwrap().native_sources().unwrap()[0];
                let source = mizar_frontend::source::source_unit_from_loaded(
                    loaded.clone(),
                    mizar_frontend::source::diagnostic_file_path(captured_input),
                );
                assert_eq!(source.source_text.as_ref(), text);
                let output = mizar_frontend::orchestration::Frontend::new(
                    mizar_frontend::source::FrontendSourceLoader::new(DiskSourceLoader::new(
                        fixture.root.join("alpha"),
                    )),
                    inputs.dependency_lexical_provider(&[]),
                    MizarParserSeam,
                )
                .run_loaded(source)
                .unwrap();
                assert!(output.diagnostics.is_empty());
                let typed = owner
                    .storage()
                    .typed_handle::<FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>>(
                        parent,
                        &OutputKind::new("FrontendOutput"),
                    )
                    .unwrap();
                assert_eq!(*owner.storage().get(&typed).unwrap(), output);
                let ast = output.ast.as_ref().unwrap();
                let resolver_module =
                    ResolverModuleId::new(module.package.clone(), module.path.clone());
                let (arena, env) = mizar_resolve::symbols::source_theorem_module_original_inputs(
                    ast,
                    &resolver_module,
                )
                .unwrap()
                .unwrap();
                let neutral = TypedArena::try_new(
                    Some(TypedNodeId::new(arena.arena().root().index())),
                    arena
                        .arena()
                        .iter()
                        .map(|(id, node)| {
                            TypedNode::new(
                                format!("{:?}", node.kind()),
                                node.origin().anchor().clone(),
                            )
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
                let check = mizar_checker::type_checker::check_source_algorithm_types(
                    &arena, &neutral, &env,
                )
                .unwrap();
                let expected = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
                let expected_flow = build_control_flow_ir(&expected);
                let expected_handoff = build_obligation_seed_handoff(&expected, &expected_flow);
                assert_eq!(expected.source_id(), loaded.source_id);
                assert_eq!(
                    expected.module_id(),
                    &ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"))
                );
                assert_eq!(expected.items().len(), 1);
                assert_eq!(expected.algorithms().len(), 1);
                assert!(!expected.algorithm_statements().is_empty());
                assert!(expected.proofs().is_empty());
                let choice = text.contains("return the set");
                assert_eq!(
                    expected.obligation_seeds().iter().any(|(_, seed)| seed.kind
                        == ObligationSeedKind::GeneratedNonEmptiness
                        && seed.status == ObligationSeedStatus::Active),
                    choice
                );
                assert!(expected.diagnostics().is_empty());
                let (_, algorithm) = expected.algorithms().iter().next().unwrap();
                assert_eq!(algorithm.params.len(), 1);
                assert_eq!(algorithm.contracts.ensures.len(), 1);
                assert!(!algorithm.statements.is_empty());
                assert_eq!(expected_flow.flows.len(), 1);
                assert!(!expected_handoff.entries.is_empty());
                assert!(expected_handoff.entries.iter().all(|(_, entry)| matches!(
                    entry.seed.status,
                    ObligationSeedStatus::Active | ObligationSeedStatus::Deferred
                )));
                assert!(
                    expected_handoff
                        .entries
                        .iter()
                        .any(|(_, entry)| entry.seed.kind
                            == ObligationSeedKind::AlgorithmTermination
                            && entry.seed.status == ObligationSeedStatus::Deferred
                            && entry.flow_site.as_ref().is_some_and(|site| site.kind
                                == ControlFlowObligationSiteKind::PartialTermination))
                );
                let (_, flow) = expected_flow.flows.iter().next().unwrap();
                assert!(!flow.blocks.is_empty());
                assert!(
                    flow.blocks
                        .iter()
                        .any(|(_, block)| !block.statements.is_empty())
                );
                assert!(flow.diagnostics.is_empty());
                if text.contains("while") {
                    let (_, statement) = expected
                        .algorithm_statements()
                        .iter()
                        .find(|(_, statement)| {
                            matches!(statement.kind, CoreAlgorithmStmtKind::While { .. })
                        })
                        .unwrap();
                    let CoreAlgorithmStmtKind::While {
                        condition,
                        invariants,
                        decreasing,
                        body,
                    } = &statement.kind
                    else {
                        unreachable!()
                    };
                    let CoreFormulaKind::Not(equality) =
                        expected.formulas().get(*condition).unwrap().kind
                    else {
                        panic!("while guard must retain negation")
                    };
                    assert!(matches!(
                        expected.formulas().get(equality).unwrap().kind,
                        CoreFormulaKind::Equals { .. }
                    ));
                    assert_eq!(invariants.len(), 1);
                    assert!(matches!(
                        expected.formulas().get(invariants[0]).unwrap().kind,
                        CoreFormulaKind::Equals { .. }
                    ));
                    assert!(decreasing.is_empty());
                    assert_eq!(body.len(), 1);
                    assert!(matches!(
                        expected.algorithm_statements().get(body[0]).unwrap().kind,
                        CoreAlgorithmStmtKind::AssignLocal { .. }
                    ));
                    assert_eq!(flow.loops.len(), 1);
                    assert!(expected_handoff.entries.iter().any(|(_, entry)| {
                        entry.flow_site.as_ref().is_some_and(|site| {
                            site.kind == ControlFlowObligationSiteKind::LoopInvariant
                        })
                    }));
                } else if text.contains("assert") {
                    assert!(flow.loops.is_empty());
                    assert!(
                        expected
                            .algorithm_statements()
                            .iter()
                            .any(|(_, statement)| matches!(
                                statement.kind,
                                CoreAlgorithmStmtKind::Assert { .. }
                            ))
                    );
                    assert!(expected.algorithm_statements().iter().any(|(_, statement)| matches!(&statement.kind, CoreAlgorithmStmtKind::Let { binder, .. } if binder.role.as_str() == "local:const")));
                }
                let syntax = ast.canonical_bytes().unwrap();
                let domain = b"mizar-driver/native-algorithm-core-storage/v1\0";
                let mut bytes = domain.to_vec();
                for field in [b"alpha".as_slice(), b"main".as_slice(), syntax.as_slice()] {
                    bytes.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
                    bytes.extend_from_slice(field);
                }
                let foreign_fixture = Fixture::new(text.as_bytes());
                let (_, _, foreign_adapter, foreign_handle, _) =
                    native_disk_frontend_record_submission(
                        &foreign_fixture,
                        &ids,
                        &snapshots,
                        threshold,
                    );
                let foreign_output = foreign_adapter
                    .publisher()
                    .storage()
                    .get(&foreign_handle)
                    .unwrap();
                let foreign_ast = foreign_output.ast.as_ref().unwrap();
                let foreign_core = genuine_algorithm_core(foreign_ast, &resolver_module);
                assert_ne!(foreign_core.source_id(), ast.source_id);
                // Explicit interpretation rebinding does not authenticate the other capture.
                let rebound = <MizarParserSeam as ParserSeam>::Ast::from_canonical_bytes(
                    &syntax,
                    foreign_core.source_id(),
                )
                .unwrap();
                let (rebound_arena, rebound_env) =
                    mizar_resolve::symbols::source_theorem_module_original_inputs(
                        &rebound,
                        &resolver_module,
                    )
                    .unwrap()
                    .unwrap();
                let rebound_neutral = TypedArena::try_new(
                    Some(TypedNodeId::new(rebound_arena.arena().root().index())),
                    rebound_arena
                        .arena()
                        .iter()
                        .map(|(id, node)| {
                            TypedNode::new(
                                format!("{:?}", node.kind()),
                                node.origin().anchor().clone(),
                            )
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
                let rebound_check = mizar_checker::type_checker::check_source_algorithm_types(
                    &rebound_arena,
                    &rebound_neutral,
                    &rebound_env,
                )
                .unwrap();
                let rebound_expected =
                    mizar_core::elaborator::lower_source_algorithms(&rebound_check).unwrap();
                assert_eq!(rebound_expected, foreign_core);
                assert_eq!(
                    native_algorithm_core_storage_bytes(ast, &resolver_module, &foreign_core),
                    Ok(None)
                );
                let version = &inputs.snapshot.source_versions[0];
                assert_eq!(loaded.source_id, version.source_id);
                assert_eq!(loaded.source_hash, version.source_hash);
                assert_eq!(loaded.source_hash, mizar_session::source::hash_text(text));
                assert_eq!(loaded.origin, version.origin);
                assert_eq!(
                    matches!(loaded.origin, SourceOrigin::OpenBuffer { .. }),
                    open
                );
                let codec_before = (
                    ast.clone(),
                    resolver_module.clone(),
                    expected.clone(),
                    bytes.clone(),
                );
                for stage in 0..3 {
                    if stage == 1 {
                        fixture.write(b"open theorem Changed: 0 = 1;\n");
                    } else if stage == 2 {
                        fs::remove_file(fixture.root.join("alpha/src/main.miz")).unwrap();
                    }
                    for _ in 0..2 {
                        let stored =
                            native_algorithm_core_storage_bytes(ast, &resolver_module, &expected)
                                .unwrap()
                                .unwrap();
                        assert_eq!(stored, bytes);
                        let mut remaining = stored.strip_prefix(domain).unwrap();
                        for field in [b"alpha".as_slice(), b"main".as_slice(), syntax.as_slice()] {
                            let length = usize::try_from(u64::from_le_bytes(
                                remaining[..8].try_into().unwrap(),
                            ))
                            .unwrap();
                            remaining = &remaining[8..];
                            assert_eq!(&remaining[..length], field);
                            remaining = &remaining[length..];
                        }
                        assert!(remaining.is_empty());
                        let actual = native_algorithm_core_from_storage_bytes(
                            &stored,
                            ast.source_id,
                            &resolver_module,
                        )
                        .unwrap()
                        .unwrap();
                        assert_eq!(
                            actual, expected,
                            "open={open} threshold={threshold} stage={stage}"
                        );
                        assert_eq!(
                            native_algorithm_core_from_storage_bytes(
                                &stored,
                                foreign_core.source_id(),
                                &resolver_module
                            ),
                            Ok(Some(rebound_expected.clone()))
                        );
                        let flow = build_control_flow_ir(&actual);
                        assert_eq!(flow, expected_flow);
                        assert_eq!(
                            build_obligation_seed_handoff(&actual, &flow),
                            expected_handoff
                        );
                    }
                    assert_eq!(*owner.storage().get(&typed).unwrap(), output);
                }
                assert_eq!(captured_input, &descriptor);
                assert_eq!(
                    (ast.clone(), resolver_module, expected, bytes),
                    codec_before
                );
            }
        }
    }
}

#[test]
fn native_algorithm_core_storage_isolates_non_unary_arities() {
    use mizar_driver::{
        native_algorithm_core_from_storage_bytes, native_algorithm_core_storage_bytes,
    };
    let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    for (text, arity) in [
        (
            "definition let x be object; algorithm project(x) -> object do return x; end; end;",
            1,
        ),
        (
            "definition let x be set; algorithm project(x) -> set do return x; end; end;",
            1,
        ),
        (
            "definition let x,y be object; algorithm project(x,y) -> object do return x; end; end;",
            2,
        ),
        (
            "definition algorithm project() -> object do return 0; end; end;",
            0,
        ),
    ] {
        let fixture = Fixture::new(text.as_bytes());
        let (_, _, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let output = adapter.publisher().storage().get(&handle).unwrap();
        let ast = output.ast.as_ref().unwrap();
        let core = genuine_algorithm_core(ast, &module);
        assert_eq!(
            core.algorithms().iter().next().unwrap().1.params.len(),
            arity
        );
        let syntax = ast.canonical_bytes().unwrap();
        let mut v1 = b"mizar-driver/native-algorithm-core-storage/v1\0".to_vec();
        for field in [b"alpha".as_slice(), b"main", &syntax] {
            v1.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            v1.extend_from_slice(field);
        }
        let mut v2 = v1.clone();
        v2[b"mizar-driver/native-algorithm-core-storage/v".len()] = b'2';
        let (expected, rejected) = if arity == 1 { (v1, v2) } else { (v2, v1) };
        assert_eq!(
            native_algorithm_core_from_storage_bytes(&rejected, ast.source_id, &module),
            Ok(None)
        );
        let saved = native_algorithm_core_storage_bytes(ast, &module, &core)
            .unwrap()
            .unwrap();
        assert_eq!(saved, expected);
        assert_eq!(
            native_algorithm_core_from_storage_bytes(&saved, ast.source_id, &module),
            Ok(Some(core))
        );
    }
}

#[test]
fn native_algorithm_core_storage_isolates_conditional_clauses() {
    use mizar_driver::{
        native_algorithm_core_from_storage_bytes, native_algorithm_core_storage_bytes,
        native_algorithm_vc_from_storage_bytes, native_algorithm_vc_storage_bytes,
        native_algorithm_vc_v2_from_storage_bytes,
    };
    use mizar_vc::{
        generator::{
            ALGORITHM_GENERATION_V2, ALGORITHM_VC_V2, generate_source_algorithm_postconditions,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion, VcStatus},
    };
    let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let frame = |prefix: &[u8], fields: [&[u8]; 3]| {
        let mut bytes = prefix.to_vec();
        for field in fields {
            bytes.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(field);
        }
        bytes
    };
    for (text, clauses) in [
        (
            "definition let x be object; algorithm project(x) -> object ensures result = x do if x = x do return x; else return x; end; end; end;",
            1,
        ),
        (
            "definition let x be object; algorithm project(x) -> object ensures result = x ensures result = x do if x = x do return x; else return x; end; end; end;",
            2,
        ),
    ] {
        let fixture = Fixture::new(text.as_bytes());
        let (_, submission, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let (_, source) = native_disk_lookup_context(&submission, &ids);
        let output = adapter.publisher().storage().get(&handle).unwrap();
        let ast = output.ast.as_ref().unwrap();
        let core = genuine_algorithm_core(ast, &module);
        let syntax = ast.canonical_bytes().unwrap();
        let fields = [b"alpha".as_slice(), b"main", &syntax];
        let v1 = frame(b"mizar-driver/native-algorithm-core-storage/v1\0", fields);
        let v2 = frame(b"mizar-driver/native-algorithm-core-storage/v2\0", fields);
        let (expected, rejected) = if clauses == 1 { (&v1, &v2) } else { (&v2, &v1) };
        assert_eq!(
            native_algorithm_core_from_storage_bytes(rejected, ast.source_id, &module),
            Ok(None)
        );
        let loaded = native_algorithm_core_from_storage_bytes(expected, ast.source_id, &module)
            .unwrap()
            .unwrap();
        assert_eq!(loaded, core);
        assert_eq!(
            native_algorithm_core_storage_bytes(ast, &module, &loaded)
                .unwrap()
                .as_ref(),
            Some(expected)
        );

        let generation = GenerationSchemaVersion::new(ALGORITHM_GENERATION_V2);
        let schema = VcSchemaVersion::new(ALGORITHM_VC_V2);
        let vcs =
            generate_source_algorithm_postconditions(&core, source.snapshot, &generation, &schema)
                .unwrap();
        assert_eq!(vcs.vcs().len(), 2 * clauses);
        assert!(vcs.vcs().iter().all(|vc| vc.status == VcStatus::Open));
        let save = native_algorithm_vc_storage_bytes(
            ast,
            &module,
            &core,
            &vcs,
            source.snapshot,
            &generation,
        )
        .unwrap()
        .unwrap();
        let envelope = |inner: &[u8]| {
            frame(
                b"mizar-driver/native-algorithm-vc-storage/v2\0",
                [
                    ALGORITHM_GENERATION_V2.as_bytes(),
                    ALGORITHM_VC_V2.as_bytes(),
                    inner,
                ],
            )
        };
        assert_eq!(save, envelope(expected));
        assert_eq!(
            native_algorithm_vc_v2_from_storage_bytes(&save, ast, &module, source.snapshot),
            Ok(Some(vcs))
        );
        assert_eq!(
            native_algorithm_vc_v2_from_storage_bytes(
                &envelope(rejected),
                ast,
                &module,
                source.snapshot
            ),
            Ok(None)
        );
        if clauses == 2 {
            for inner in [&v1, &v2] {
                let legacy = frame(
                    b"mizar-driver/native-algorithm-vc-storage/v1\0",
                    [b"legacy", b"legacy", inner],
                );
                assert_eq!(
                    native_algorithm_vc_from_storage_bytes(
                        &legacy,
                        ast.source_id,
                        &module,
                        source.snapshot
                    ),
                    Ok(None)
                );
            }
        }
    }
}

#[test]
fn native_algorithm_core_storage_preserves_refusals() {
    use mizar_checker::typed_ast::{TypedArena, TypedNode, TypedNodeId};
    use mizar_driver::{
        native_algorithm_core_from_storage_bytes, native_algorithm_core_storage_bytes,
    };
    let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let valid = Fixture::new(include_bytes!(
        "../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz"
    ));
    let (_, submission, adapter, handle, _) =
        native_disk_frontend_record_submission(&valid, &ids, &snapshots, 0);
    let (_, _source_input) = native_disk_lookup_context(&submission, &ids);
    let owner = adapter.publisher();
    let retained = owner.storage().get(&handle).unwrap();
    let ast = retained.ast.as_ref().unwrap();
    let core = genuine_algorithm_core(ast, &module);
    let domain = b"mizar-driver/native-algorithm-core-storage/v1\0";
    for (text, case) in [
        (
            "definition let a be object; algorithm unsupported(a) -> object do return 0; end; end;",
            "unsupported-algorithm",
        ),
        (
            "definition let x be object; algorithm project(x) -> object ensures result = x ensures result = x do return x; end; end;",
            "two-linear-clauses",
        ),
        (
            "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;",
            "ordinary-theorem",
        ),
        (
            include_str!(
                "../../../../tests/miz/fail/resolve/fail_resolve_duplicate_theorem_symbol_001.miz"
            ),
            "original-none",
        ),
    ] {
        let fixture = Fixture::new(text.as_bytes());
        let (_, _, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let output = adapter.publisher().storage().get(&handle).unwrap();
        assert!(output.diagnostics.is_empty());
        let ast = output.ast.as_ref().unwrap();
        let original =
            mizar_resolve::symbols::source_theorem_module_original_inputs(ast, &module).unwrap();
        let expected = match original {
            None => {
                assert_eq!(case, "original-none");
                Ok(None)
            }
            Some((arena, env)) => {
                assert_ne!(case, "original-none");
                let neutral = TypedArena::try_new(
                    Some(TypedNodeId::new(arena.arena().root().index())),
                    arena
                        .arena()
                        .iter()
                        .map(|(id, node)| {
                            TypedNode::new(
                                format!("{:?}", node.kind()),
                                node.origin().anchor().clone(),
                            )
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
                let lower = mizar_checker::type_checker::check_source_algorithm_types(
                    &arena, &neutral, &env,
                )
                .and_then(|check| mizar_core::elaborator::lower_source_algorithms(&check));
                assert_eq!(
                    lower.as_ref().unwrap_err(),
                    "algorithms.unsupported_source_types"
                );
                lower.map(Some)
            }
        };
        let syntax = ast.canonical_bytes().unwrap();
        let mut bytes = domain.to_vec();
        for field in [b"alpha".as_slice(), b"main".as_slice(), syntax.as_slice()] {
            bytes.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(field);
        }
        let before = (ast.clone(), module.clone(), core.clone(), bytes.clone());
        assert_eq!(
            native_algorithm_core_from_storage_bytes(&bytes, ast.source_id, &module),
            expected,
            "{case}"
        );
        assert_eq!(
            native_algorithm_core_storage_bytes(ast, &module, &core),
            expected.map(|_| None::<Vec<u8>>),
            "{case}"
        );
        assert_eq!((ast.clone(), module.clone(), core.clone(), bytes), before);
    }
    let output = owner.storage().get(&handle).unwrap();
    let ast = output.ast.as_ref().unwrap();
    let syntax = ast.canonical_bytes().unwrap();
    let mut bytes = domain.to_vec();
    for field in [b"alpha".as_slice(), b"main".as_slice(), syntax.as_slice()] {
        bytes.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(field);
    }
    let mut corruptions = vec![
        Vec::new(),
        bytes[..domain.len() + 3].to_vec(),
        bytes[..bytes.len() - 1].to_vec(),
    ];
    let mut bad_domain = bytes.clone();
    bad_domain[0] = b'x';
    corruptions.push(bad_domain);
    let mut bad_version = bytes.clone();
    bad_version[domain.len() - 2] = b'2';
    corruptions.push(bad_version);
    let mut bad_length = bytes.clone();
    bad_length[domain.len()..domain.len() + 8].copy_from_slice(&u64::MAX.to_le_bytes());
    corruptions.push(bad_length);
    let mut trailing = bytes.clone();
    trailing.push(0);
    corruptions.push(trailing);
    let mut bad_syntax = bytes.clone();
    bad_syntax[bytes.len() - syntax.len()] = b'!';
    corruptions.push(bad_syntax);
    let mut oversized = bytes.clone();
    oversized.resize(32 * 1024 * 1024 + 1, 0);
    corruptions.push(oversized);
    for malformed in corruptions {
        assert_eq!(
            native_algorithm_core_from_storage_bytes(&malformed, ast.source_id, &module),
            Ok(None)
        );
    }
    for wrong_module in [
        ResolverModuleId::new(PackageId::new("foreign"), ModulePath::new("main")),
        ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("other")),
    ] {
        assert_eq!(
            native_algorithm_core_from_storage_bytes(&bytes, ast.source_id, &wrong_module),
            Ok(None)
        );
    }
}

#[test]
fn native_algorithm_vc_storage_replays_genuine_graphs() {
    use mizar_driver::{
        native_algorithm_core_from_storage_bytes, native_algorithm_core_storage_bytes,
        native_algorithm_vc_from_storage_bytes, native_algorithm_vc_storage_bytes,
    };
    use mizar_vc::vc_ir::{
        GenerationSchemaVersion, SeedVcMapping, VcKind, VcSchemaVersion, VcStatus,
    };
    for (text, obligation, open) in [
        (
            include_str!(
                "../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz"
            ),
            "while",
            false,
        ),
        (
            include_str!(
                "../../../../tests/miz/fail/algorithms/fail_proof_verification_algorithm_ensures_unprovable_001.miz"
            ),
            "pick",
            true,
        ),
        (
            "definition let a be object; algorithm plain(a) -> object do return a; end; end;",
            "empty",
            true,
        ),
    ] {
        let threshold = if open { 0 } else { usize::MAX };
        let (gs, schema_text) = if obligation == "pick" {
            (" \nraw algorithm\t", "")
        } else {
            ("driver-native-algorithm", "driver-native-vc")
        };
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (mut draft, submit) = fixture.submit_request(vec![], vec![]);
        draft.source_inputs.versions.clear();
        let descriptor = SourceInput {
            package_id: fixture.version.package_id.clone(),
            module_path: fixture.version.module_path.clone(),
            normalized_path: fixture.version.normalized_path.clone(),
            edition: fixture.version.edition.clone(),
            origin: if open {
                SourceOriginInput::OpenBuffer {
                    uri: format!(
                        "file://{}",
                        fixture.root.join("alpha/src/main.miz").display()
                    ),
                    expected_version: 7,
                    actual_version: 7,
                    text: std::sync::Arc::from(text),
                }
            } else {
                SourceOriginInput::Disk {
                    path: "src/main.miz".into(),
                }
            },
        };
        if open {
            fixture.write(&[0xff]);
        }
        let session = draft
            .capture_sources(
                &ids,
                &snapshots,
                vec![(
                    DiskSourceLoader::new(fixture.root.join("alpha")),
                    descriptor,
                )],
            )
            .unwrap();
        let snapshot = session.captured().snapshot().id;
        let unit = WorkUnit::Module {
            module: mizar_build::module_index::ModuleId::new(
                PackageId::new("alpha"),
                ModulePath::new("main"),
            ),
        };
        let owner = publisher(snapshot, threshold, &unit);
        allow_frontend(&owner, &unit);
        let mut builder = PhaseRegistryBuilder::new();
        builder.register_source_load();
        builder.register_frontend(vec![]);
        let submission = CompilerDriver::new(builder.build().unwrap())
            .with_output_publisher(owner.clone())
            .submit_captured(session, &ids, &snapshots, submit, Default::default())
            .unwrap();
        let (inputs, source_input) = native_disk_lookup_context(&submission, &ids);
        let parent = submission
            .scheduler_run
            .as_ref()
            .unwrap()
            .phase_results
            .values()
            .flatten()
            .flat_map(|result| &result.output_refs)
            .find(|handle| handle.output_kind() == &OutputKind::new("FrontendOutput"))
            .unwrap();
        assert_eq!(parent.placement() == &StoragePlacement::Resident, !open);
        let input = PhaseInput::new(
            unit,
            PhaseDispatchInputBundle::new(
                snapshot,
                source_input.identities().input_hash(),
                vec![],
                vec![
                    SealedParentOutputHandle::from_published_output(
                        &owner,
                        snapshot,
                        parent.clone(),
                    )
                    .unwrap(),
                ],
            )
            .unwrap(),
        );
        let typed = owner
            .storage()
            .typed_handle::<FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>>(
                parent,
                &OutputKind::new("FrontendOutput"),
            )
            .unwrap();
        let retained = owner.storage().get(&typed).unwrap();
        let ast = retained.ast.as_ref().unwrap();
        let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
        let core = genuine_algorithm_core(ast, &module);
        let (_, loaded, _) = &inputs.captured.as_ref().unwrap().native_sources().unwrap()[0];
        let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
        assert_eq!(loaded.text.as_ref(), text);
        assert_eq!(loaded.source_id, ast.source_id);
        assert_eq!(core.source_id(), loaded.source_id);
        assert_eq!(core.module_id(), &module);
        assert_eq!(
            matches!(loaded.origin, SourceOrigin::OpenBuffer { .. }),
            open
        );
        let core_bytes = native_algorithm_core_storage_bytes(ast, &module, &core)
            .unwrap()
            .unwrap();
        assert_eq!(
            native_algorithm_core_from_storage_bytes(&core_bytes, loaded.source_id, &module),
            Ok(Some(core.clone())),
        );
        let before = (input.clone(), parent.clone(), (*retained).clone());
        let generation = GenerationSchemaVersion::new(gs);
        let schema = VcSchemaVersion::new(schema_text);
        let schema_before = (generation.clone(), schema.clone());
        let expected = mizar_vc::generator::generate_source_algorithm_postconditions(
            &core,
            snapshot,
            &generation,
            &schema,
        )
        .unwrap();
        assert_eq!(expected.source(), loaded.source_id);
        assert_eq!(expected.snapshot(), snapshot);
        assert_eq!(expected.module().as_str(), "package=5:alpha;module=4:main");
        assert_eq!(expected.schema_version(), &schema);
        assert!(expected.vcs().iter().all(|vc| {
            vc.status == VcStatus::Open && vc.anchor.generation_schema_version == generation
        }));
        match obligation {
            "while" => assert!(
                expected
                    .vcs()
                    .iter()
                    .any(|vc| matches!(vc.kind, VcKind::LoopInvariant { .. }))
            ),
            "pick" => {
                assert!(
                    expected
                        .vcs()
                        .iter()
                        .any(|vc| vc.kind == VcKind::AlgorithmPostcondition)
                );
                assert!(
                    expected
                        .vcs()
                        .iter()
                        .any(|vc| vc.kind == VcKind::GeneratedNonEmptiness)
                );
            }
            "empty" => {
                assert!(expected.vcs().is_empty());
                assert!(matches!(
                    expected.seed_accounting(),
                    [mizar_vc::vc_ir::SeedAccounting {
                        seed_status: mizar_core::core_ir::ObligationSeedStatus::Deferred,
                        mapping: SeedVcMapping::NoConcreteVc { .. },
                        ..
                    }]
                ));
            }
            _ => unreachable!(),
        }
        let mut framed = b"mizar-driver/native-algorithm-vc-storage/v1\0".to_vec();
        for field in [
            generation.as_str().as_bytes(),
            schema.as_str().as_bytes(),
            core_bytes.as_slice(),
        ] {
            framed.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            framed.extend_from_slice(field);
        }
        let bytes = native_algorithm_vc_storage_bytes(
            ast,
            &module,
            &core,
            &expected,
            snapshot,
            &generation,
        )
        .unwrap()
        .unwrap();
        assert_eq!(bytes, framed);
        for stage in 0..3 {
            if stage == 1 {
                fixture.write(b"open theorem Changed: 0 = 1;\n");
            } else if stage == 2 {
                fs::remove_file(fixture.root.join("alpha/src/main.miz")).unwrap();
            }
            assert_eq!(
                native_algorithm_vc_storage_bytes(
                    ast,
                    &module,
                    &core,
                    &expected,
                    snapshot,
                    &generation,
                ),
                Ok(Some(bytes.clone()))
            );
            assert_eq!(
                native_algorithm_vc_from_storage_bytes(&bytes, loaded.source_id, &module, snapshot),
                Ok(Some(expected.clone())),
            );
        }
        if obligation == "while" {
            let alternate = Fixture::new(text.replace("loopalgo", "rebound").as_bytes());
            let (_, alt_submission, _alt_adapter, _alt_handle, _) =
                native_disk_frontend_record_submission(&alternate, &ids, &snapshots, 0);
            let (alt_inputs, alt_source) = native_disk_lookup_context(&alt_submission, &ids);
            let alt_id = alt_inputs.snapshot.source_versions[0].source_id;
            let rebound_core =
                native_algorithm_core_from_storage_bytes(&core_bytes, alt_id, &module)
                    .unwrap()
                    .unwrap();
            let rebound = mizar_vc::generator::generate_source_algorithm_postconditions(
                &rebound_core,
                alt_source.snapshot,
                &generation,
                &schema,
            )
            .unwrap();
            assert_ne!(alt_source.snapshot, snapshot);
            assert_ne!(rebound.source(), expected.source());
            let changed = GenerationSchemaVersion::new("different generation");
            let changed_graph = mizar_vc::generator::generate_source_algorithm_postconditions(
                &core, snapshot, &changed, &schema,
            )
            .unwrap();
            assert_ne!(changed_graph, expected);
            assert_eq!(
                native_algorithm_vc_storage_bytes(
                    ast, &module, &core, &expected, snapshot, &changed,
                ),
                Ok(None)
            );
            assert_eq!(
                native_algorithm_vc_storage_bytes(
                    ast,
                    &module,
                    &core,
                    &rebound,
                    snapshot,
                    &generation,
                ),
                Ok(None)
            );
            assert_eq!(
                native_algorithm_vc_from_storage_bytes(
                    &framed,
                    alt_id,
                    &module,
                    alt_source.snapshot,
                ),
                Ok(Some(rebound))
            );
        }
        assert_eq!((generation, schema), schema_before);
        assert_eq!(
            (
                input,
                parent.clone(),
                (*owner.storage().get(&typed).unwrap()).clone()
            ),
            before
        );
        let collected = owner.storage().collect(mizar_ir::storage::CollectInput {
            snapshot,
            protected_outputs: vec![],
        });
        assert_eq!(collected.outputs_dropped, 2);
        assert_eq!(collected.abandoned_slots_dropped, 0);
    }
}

#[test]
fn native_algorithm_vc_storage_preserves_refusals() {
    use mizar_driver::{
        native_algorithm_core_from_storage_bytes, native_algorithm_core_storage_bytes,
        native_algorithm_vc_from_storage_bytes, native_algorithm_vc_storage_bytes,
    };
    use mizar_vc::vc_ir::{GenerationSchemaVersion, VcSchemaVersion};
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
    let valid = Fixture::new(
        b"definition let a be object; algorithm plain(a) -> object do return a; end; end;",
    );
    let (_, submission, adapter, handle, _) =
        native_disk_frontend_record_submission(&valid, &ids, &snapshots, 0);
    let (_, source_input) = native_disk_lookup_context(&submission, &ids);
    let owner = adapter.publisher();
    let snapshot = source_input.snapshot;
    let retained = owner.storage().get(&handle).unwrap();
    let ast = retained.ast.as_ref().unwrap();
    let core = genuine_algorithm_core(ast, &module);
    let generation = GenerationSchemaVersion::new(" \n\t");
    let schema = VcSchemaVersion::new("");
    let vcs = mizar_vc::generator::generate_source_algorithm_postconditions(
        &core,
        snapshot,
        &generation,
        &schema,
    )
    .unwrap();
    let inner = native_algorithm_core_storage_bytes(ast, &module, &core)
        .unwrap()
        .unwrap();
    let domain = b"mizar-driver/native-algorithm-vc-storage/v1\0";
    let mut bytes = domain.to_vec();
    for field in [
        generation.as_str().as_bytes(),
        schema.as_str().as_bytes(),
        inner.as_slice(),
    ] {
        bytes.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(field);
    }
    let mut corruptions = vec![
        bytes[..domain.len() + 3].to_vec(),
        bytes[..bytes.len() - 1].to_vec(),
    ];
    let mut bad_domain = bytes.clone();
    bad_domain[0] = b'x';
    corruptions.push(bad_domain);
    let mut bad_version = bytes.clone();
    bad_version[domain.len() - 2] = b'2';
    corruptions.push(bad_version);
    let mut bad_length = bytes.clone();
    bad_length[domain.len()..domain.len() + 8].copy_from_slice(&u64::MAX.to_le_bytes());
    corruptions.push(bad_length);
    let mut trailing = bytes.clone();
    trailing.push(0);
    corruptions.push(trailing);
    for fields in [
        [&[0xff][..], schema.as_str().as_bytes(), inner.as_slice()],
        [
            generation.as_str().as_bytes(),
            &[0xff][..],
            inner.as_slice(),
        ],
    ] {
        let mut bad_utf8 = domain.to_vec();
        for field in fields {
            bad_utf8.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            bad_utf8.extend_from_slice(field);
        }
        corruptions.push(bad_utf8);
    }
    let mut oversized = bytes.clone();
    oversized.resize(32 * 1024 * 1024 + 1, 0);
    corruptions.push(oversized);
    for malformed in corruptions {
        assert_eq!(
            native_algorithm_vc_from_storage_bytes(&malformed, ast.source_id, &module, snapshot,),
            Ok(None)
        );
    }
    let huge_schema = VcSchemaVersion::new("x".repeat(32 * 1024 * 1024));
    let huge_graph = mizar_vc::generator::generate_source_algorithm_postconditions(
        &core,
        snapshot,
        &generation,
        &huge_schema,
    )
    .unwrap();
    assert!(huge_graph.vcs().is_empty());
    assert_eq!(
        native_algorithm_vc_storage_bytes(ast, &module, &core, &huge_graph, snapshot, &generation,),
        Ok(None)
    );
    for (text, case) in [
        (
            include_str!(
                "../../../../tests/miz/fail/resolve/fail_resolve_duplicate_theorem_symbol_001.miz"
            ),
            "none",
        ),
        (
            "definition let a be object; algorithm unsupported(a) -> object do return 0; end; end;",
            "string",
        ),
    ] {
        let refused = Fixture::new(text.as_bytes());
        let (_, _, refused_adapter, refused_handle, _) =
            native_disk_frontend_record_submission(&refused, &ids, &snapshots, 0);
        let refused_owner = refused_adapter.publisher();
        let output = refused_owner.storage().get(&refused_handle).unwrap();
        let refused_ast = output.ast.as_ref().unwrap();
        let old = native_algorithm_core_storage_bytes(refused_ast, &module, &core);
        if case == "none" {
            assert_eq!(old, Ok(None));
        } else {
            assert_eq!(
                old.as_ref().unwrap_err(),
                "algorithms.unsupported_source_types"
            );
        }
        assert_eq!(
            native_algorithm_vc_storage_bytes(
                refused_ast,
                &module,
                &core,
                &vcs,
                snapshot,
                &generation,
            ),
            old
        );
        let syntax = refused_ast.canonical_bytes().unwrap();
        let mut actual_inner = b"mizar-driver/native-algorithm-core-storage/v1\0".to_vec();
        for field in [b"alpha".as_slice(), b"main".as_slice(), syntax.as_slice()] {
            actual_inner.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            actual_inner.extend_from_slice(field);
        }
        let decoded =
            native_algorithm_core_from_storage_bytes(&actual_inner, refused_ast.source_id, &module);
        assert_eq!(
            decoded.as_ref().map(Option::is_none),
            old.as_ref().map(Option::is_none)
        );
        let mut outer = domain.to_vec();
        for field in [
            generation.as_str().as_bytes(),
            schema.as_str().as_bytes(),
            actual_inner.as_slice(),
        ] {
            outer.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            outer.extend_from_slice(field);
        }
        assert_eq!(
            native_algorithm_vc_from_storage_bytes(
                &outer,
                refused_ast.source_id,
                &module,
                snapshot,
            ),
            decoded.map(|_| None)
        );
        let collected = refused_owner
            .storage()
            .collect(mizar_ir::storage::CollectInput {
                snapshot: refused_handle.erase().snapshot(),
                protected_outputs: vec![],
            });
        assert_eq!(collected.outputs_dropped, 2);
        assert_eq!(collected.abandoned_slots_dropped, 0);
    }
    let multi = Fixture::new(
        b"definition let x be object; algorithm project(x) -> object ensures result = x ensures result = x do if x = x do return x; else return x; end; end; end;",
    );
    let (_, submission, adapter, handle, _) =
        native_disk_frontend_record_submission(&multi, &ids, &snapshots, 0);
    let (_, source) = native_disk_lookup_context(&submission, &ids);
    let output = adapter.publisher().storage().get(&handle).unwrap();
    let ast = output.ast.as_ref().unwrap();
    let multi_core = genuine_algorithm_core(ast, &module);
    assert_eq!(
        native_algorithm_vc_storage_bytes(
            ast,
            &module,
            &multi_core,
            &vcs,
            source.snapshot,
            &generation
        ),
        Ok(None)
    );
    let twice = Fixture::new(
        b"definition let a be object; algorithm twice(a) -> object do return a; return a; end; end;",
    );
    let (_, twice_submission, twice_adapter, twice_handle, _) =
        native_disk_frontend_record_submission(&twice, &ids, &snapshots, 0);
    let (_, twice_source) = native_disk_lookup_context(&twice_submission, &ids);
    let twice_owner = twice_adapter.publisher();
    let twice_retained = twice_owner.storage().get(&twice_handle).unwrap();
    let twice_ast = twice_retained.ast.as_ref().unwrap();
    let twice_core = genuine_algorithm_core(twice_ast, &module);
    let direct = mizar_vc::generator::generate_source_algorithm_postconditions(
        &twice_core,
        twice_source.snapshot,
        &generation,
        &schema,
    )
    .unwrap_err();
    assert_eq!(direct, "algorithms.postcondition.unsupported_core");
    let twice_inner = native_algorithm_core_storage_bytes(twice_ast, &module, &twice_core)
        .unwrap()
        .unwrap();
    assert_eq!(
        native_algorithm_core_from_storage_bytes(&twice_inner, twice_ast.source_id, &module,),
        Ok(Some(twice_core.clone()))
    );
    assert_eq!(
        native_algorithm_vc_storage_bytes(
            twice_ast,
            &module,
            &twice_core,
            &vcs,
            twice_source.snapshot,
            &generation,
        ),
        Err(direct.clone())
    );
    let mut twice_outer = domain.to_vec();
    for field in [
        generation.as_str().as_bytes(),
        schema.as_str().as_bytes(),
        twice_inner.as_slice(),
    ] {
        twice_outer.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
        twice_outer.extend_from_slice(field);
    }
    assert_eq!(
        native_algorithm_vc_from_storage_bytes(
            &twice_outer,
            twice_ast.source_id,
            &module,
            twice_source.snapshot,
        ),
        Err(direct)
    );
}

#[test]
fn native_algorithm_vc_v2_storage_replays_complete_inputs() {
    use mizar_driver::{
        native_algorithm_core_storage_bytes, native_algorithm_vc_from_storage_bytes,
        native_algorithm_vc_storage_bytes, native_algorithm_vc_v2_from_storage_bytes,
    };
    use mizar_vc::{
        generator::{ALGORITHM_GENERATION_V2, ALGORITHM_VC_V2},
        vc_ir::{
            GenerationSchemaVersion, LocalContext, VcFormulaRef, VcGeneratedFormulaShape, VcKind,
            VcSchemaVersion, VcSet, VcSetParts, VcStatus,
        },
    };
    let text = "definition let x,y be object; algorithm choosexy(x,y) -> object ensures result = x do return x; end; end;";
    let fixture = Fixture::new(text.as_bytes());
    let ids = InMemorySessionIdAllocator::new();
    let snapshots = SnapshotRegistry::new();
    let (_, submission, adapter, handle, _) =
        native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
    let (_, source) = native_disk_lookup_context(&submission, &ids);
    let retained = adapter.publisher().storage().get(&handle).unwrap();
    let ast = retained.ast.as_ref().unwrap();
    let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
    let core = genuine_algorithm_core(ast, &module);
    let generation = GenerationSchemaVersion::new(ALGORITHM_GENERATION_V2);
    let schema = VcSchemaVersion::new(ALGORITHM_VC_V2);
    let expected = mizar_vc::generator::generate_source_algorithm_postconditions(
        &core,
        source.snapshot,
        &generation,
        &schema,
    )
    .unwrap();
    let [vc] = expected.vcs() else {
        panic!("one postcondition obligation expected");
    };
    assert_eq!(vc.kind, VcKind::AlgorithmPostcondition);
    assert_eq!(vc.status, VcStatus::Open);
    assert_eq!(vc.premises.len(), 2);
    assert_eq!(vc.local_context.entries().len(), 2);
    assert_ne!(vc.premises[0], vc.premises[1]);
    let (_, algorithm) = core.algorithms().iter().next().unwrap();
    for (entry, parameter) in vc.local_context.entries().iter().zip(&algorithm.params) {
        assert_eq!(entry.formula, parameter.ty_guard.map(VcFormulaRef::Core));
    }
    let VcFormulaRef::Generated(goal) = vc.goal else {
        panic!("generated equality expected");
    };
    let VcGeneratedFormulaShape::Equals { left, right } =
        expected.generated_formulas()[goal.index()].shape
    else {
        panic!("equality expected");
    };
    assert_eq!(
        core.terms().get(left).unwrap().kind,
        mizar_core::core_ir::CoreTermKind::Var(algorithm.params[0].var)
    );
    assert_eq!(
        core.terms().get(right).unwrap().kind,
        mizar_core::core_ir::CoreTermKind::Var(algorithm.params[0].var)
    );
    let bytes = native_algorithm_vc_storage_bytes(
        ast,
        &module,
        &core,
        &expected,
        source.snapshot,
        &generation,
    )
    .unwrap()
    .unwrap();
    assert!(bytes.starts_with(b"mizar-driver/native-algorithm-vc-storage/v2\0"));
    assert_eq!(
        native_algorithm_vc_v2_from_storage_bytes(&bytes, ast, &module, source.snapshot),
        Ok(Some(expected.clone())),
    );
    let frame = |domain: &[u8], fields: [&[u8]; 3]| {
        let mut framed = domain.to_vec();
        for field in fields {
            framed.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            framed.extend_from_slice(field);
        }
        framed
    };
    let core_bytes = native_algorithm_core_storage_bytes(ast, &module, &core)
        .unwrap()
        .unwrap();
    assert_eq!(
        bytes,
        frame(
            b"mizar-driver/native-algorithm-vc-storage/v2\0",
            [
                ALGORITHM_GENERATION_V2.as_bytes(),
                ALGORITHM_VC_V2.as_bytes(),
                &core_bytes
            ]
        )
    );
    assert_eq!(
        native_algorithm_vc_from_storage_bytes(&bytes, ast.source_id, &module, source.snapshot),
        Ok(None)
    );
    for (generation_bytes, schema_bytes) in [
        (b"unknown".as_slice(), ALGORITHM_VC_V2.as_bytes()),
        (ALGORITHM_GENERATION_V2.as_bytes(), b"unknown".as_slice()),
        (b"legacy".as_slice(), b"legacy".as_slice()),
    ] {
        let forged = frame(
            b"mizar-driver/native-algorithm-vc-storage/v2\0",
            [generation_bytes, schema_bytes, &core_bytes],
        );
        assert_eq!(
            native_algorithm_vc_v2_from_storage_bytes(&forged, ast, &module, source.snapshot),
            Ok(None)
        );
    }
    let wrong_generation = GenerationSchemaVersion::new("unknown");
    assert_eq!(
        native_algorithm_vc_storage_bytes(
            ast,
            &module,
            &core,
            &expected,
            source.snapshot,
            &wrong_generation
        ),
        Ok(None)
    );
    let legacy_envelope = frame(
        b"mizar-driver/native-algorithm-vc-storage/v1\0",
        [b"legacy", b"legacy", &core_bytes],
    );
    assert_eq!(
        native_algorithm_vc_from_storage_bytes(
            &legacy_envelope,
            ast.source_id,
            &module,
            source.snapshot
        ),
        Ok(None)
    );
    assert_eq!(
        native_algorithm_vc_v2_from_storage_bytes(&legacy_envelope, ast, &module, source.snapshot),
        Ok(None)
    );
    let foreign = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("foreign"));
    assert_eq!(
        native_algorithm_vc_v2_from_storage_bytes(&bytes, ast, &foreign, source.snapshot),
        Ok(None)
    );
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert_eq!(
        native_algorithm_vc_v2_from_storage_bytes(&trailing, ast, &module, source.snapshot),
        Ok(None)
    );
    for remove in [true, false] {
        let mut vcs = expected.vcs().to_vec();
        let mut entries = vcs[0].local_context.entries().to_vec();
        if remove {
            entries.pop();
            vcs[0].premises.pop();
        } else {
            let first = entries[0].formula;
            entries[0].formula = entries[1].formula;
            entries[1].formula = first;
        }
        vcs[0].local_context =
            LocalContext::try_new(entries, vc.local_context.policy_inputs().to_vec()).unwrap();
        let forged = VcSet::try_new(VcSetParts {
            schema_version: schema.clone(),
            snapshot: source.snapshot,
            source: ast.source_id,
            module: expected.module().clone(),
            generated_formulas: expected.generated_formulas().to_vec(),
            vcs,
            seed_accounting: expected.seed_accounting().to_vec(),
        })
        .unwrap();
        assert_eq!(forged.vcs()[0].goal, vc.goal);
        assert_eq!(
            native_algorithm_vc_storage_bytes(
                ast,
                &module,
                &core,
                &forged,
                source.snapshot,
                &generation
            ),
            Ok(None)
        );
    }
    for changed in [
        text.to_owned(),
        text.replace("x,y", "x"),
        text.replace("choosexy(x,y)", "choosexy(y,x)"),
    ] {
        let alternate = Fixture::new(changed.as_bytes());
        let (_, alternate_submission, alternate_adapter, alternate_handle, _) =
            native_disk_frontend_record_submission(&alternate, &ids, &snapshots, 0);
        let (_, alternate_source) = native_disk_lookup_context(&alternate_submission, &ids);
        let alternate_retained = alternate_adapter
            .publisher()
            .storage()
            .get(&alternate_handle)
            .unwrap();
        let alternate_ast = alternate_retained.ast.as_ref().unwrap();
        let alternate_core = genuine_algorithm_core(alternate_ast, &module);
        assert_ne!(alternate_ast.source_id, ast.source_id);
        assert_ne!(alternate_source.snapshot, source.snapshot);
        if changed == text {
            let rebound = mizar_vc::generator::generate_source_algorithm_postconditions(
                &alternate_core,
                alternate_source.snapshot,
                &generation,
                &schema,
            )
            .unwrap();
            assert_ne!(rebound, expected);
            assert_eq!(
                native_algorithm_vc_v2_from_storage_bytes(
                    &bytes,
                    alternate_ast,
                    &module,
                    alternate_source.snapshot
                ),
                Ok(Some(rebound.clone()))
            );
            assert_eq!(
                native_algorithm_vc_storage_bytes(
                    alternate_ast,
                    &module,
                    &alternate_core,
                    &rebound,
                    alternate_source.snapshot,
                    &generation
                ),
                Ok(Some(bytes.clone()))
            );
        } else {
            assert_eq!(
                native_algorithm_vc_v2_from_storage_bytes(
                    &bytes,
                    alternate_ast,
                    &module,
                    alternate_source.snapshot
                ),
                Ok(None)
            );
            let shortened =
                native_algorithm_core_storage_bytes(alternate_ast, &module, &alternate_core)
                    .unwrap()
                    .unwrap();
            let changed_bytes = frame(
                b"mizar-driver/native-algorithm-vc-storage/v2\0",
                [
                    ALGORITHM_GENERATION_V2.as_bytes(),
                    ALGORITHM_VC_V2.as_bytes(),
                    &shortened,
                ],
            );
            assert_eq!(
                native_algorithm_vc_v2_from_storage_bytes(
                    &changed_bytes,
                    ast,
                    &module,
                    source.snapshot
                ),
                Ok(None)
            );
        }
    }
    let invalid = Fixture::new(text.replace("return x", "return 0").as_bytes());
    let (_, _, invalid_adapter, invalid_handle, _) =
        native_disk_frontend_record_submission(&invalid, &ids, &snapshots, 0);
    let invalid_retained = invalid_adapter
        .publisher()
        .storage()
        .get(&invalid_handle)
        .unwrap();
    let invalid_ast = invalid_retained.ast.as_ref().unwrap();
    let error = native_algorithm_core_storage_bytes(invalid_ast, &module, &core).unwrap_err();
    assert_eq!(
        native_algorithm_vc_v2_from_storage_bytes(&bytes, invalid_ast, &module, source.snapshot),
        Err(error)
    );
}

fn genuine_algorithm_core(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &ResolverModuleId,
) -> mizar_core::core_ir::CoreIr {
    use mizar_checker::typed_ast::{TypedArena, TypedNode, TypedNodeId};

    let (arena, env) = mizar_resolve::symbols::source_theorem_module_original_inputs(ast, module)
        .unwrap()
        .unwrap();
    let neutral = TypedArena::try_new(
        Some(TypedNodeId::new(arena.arena().root().index())),
        arena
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
    let check =
        mizar_checker::type_checker::check_source_algorithm_types(&arena, &neutral, &env).unwrap();
    mizar_core::elaborator::lower_source_algorithms(&check).unwrap()
}

#[test]
fn native_algorithm_v2_replay_rejects_redirected_reads_and_state_facts() {
    use mizar_vc::{
        generator::{
            ALGORITHM_GENERATION_V2, ALGORITHM_VC_V2, generate_source_algorithm_postconditions,
        },
        vc_ir::{
            GenerationSchemaVersion, VcGeneratedFormulaShape as Shape, VcSchemaVersion, VcSet,
            VcSetParts,
        },
    };
    for body in [
        "return y;",
        "var z := x; assert z = x; z := y; return z;",
        "var z := x; while not z = y do invariant z = z; z := y; end; return z;",
        "if x = y do return x; else return y; end;",
    ] {
        let text = format!(
            "definition let x,y be object; algorithm project(x,y) -> object ensures result = x do {body} end; end;"
        );
        let fixture = Fixture::new(text.as_bytes());
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (_, submission, adapter, handle, _) =
            native_disk_frontend_record_submission(&fixture, &ids, &snapshots, 0);
        let (_, source) = native_disk_lookup_context(&submission, &ids);
        let retained = adapter.publisher().storage().get(&handle).unwrap();
        let ast = retained.ast.as_ref().unwrap();
        let module = ResolverModuleId::new(PackageId::new("alpha"), ModulePath::new("main"));
        let core = genuine_algorithm_core(ast, &module);
        let generation = GenerationSchemaVersion::new(ALGORITHM_GENERATION_V2);
        let schema = VcSchemaVersion::new(ALGORITHM_VC_V2);
        let expected =
            generate_source_algorithm_postconditions(&core, source.snapshot, &generation, &schema)
                .unwrap();
        let save = |set: &VcSet| {
            mizar_driver::native_algorithm_vc_storage_bytes(
                ast,
                &module,
                &core,
                set,
                source.snapshot,
                &generation,
            )
        };
        assert!(save(&expected).unwrap().is_some());
        let (_, algorithm) = core.algorithms().iter().next().unwrap();
        let mut mutations = 0;
        for index in 0..expected.generated_formulas().len() {
            let mut formulas = expected.generated_formulas().to_vec();
            match &mut formulas[index].shape {
                Shape::Equals { left, right } => *left = *right,
                Shape::ProgramEquals { left, .. } => {
                    left.var = algorithm.params[0].var;
                    left.definition = None;
                }
                Shape::ProgramTypePredicate { subject, .. } => subject.definition = None,
                _ => continue,
            }
            assert_ne!(formulas, expected.generated_formulas());
            // Retain the checked Core, every site ID and every guard premise.
            let forged = VcSet::try_new(VcSetParts {
                schema_version: schema.clone(),
                snapshot: source.snapshot,
                source: ast.source_id,
                module: expected.module().clone(),
                generated_formulas: formulas,
                vcs: expected.vcs().to_vec(),
                seed_accounting: expected.seed_accounting().to_vec(),
            })
            .unwrap();
            assert_eq!(save(&forged), Ok(None), "{body} formula {index}");
            mutations += 1;
        }
        assert!(mutations > 0);
    }
}
