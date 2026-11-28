use super::*;
use mizar_proof::status::SourceUnaryCallerE1SingleValuednessAssociation as SingleAssociation;
use mizar_vc::generator::generate_source_unary_child_call_caller_e1_single_valuedness_request as single_valuedness;
use mizar_vc::generator::check_source_unary_child_call_caller_e1_single_valuedness_request as check_single_valuedness;
use mizar_vc::generator::check_source_unary_child_call_caller_e1_single_valuedness_request_with_schema as check_single_schema;
use mizar_proof::status::consume_source_unary_caller_e1_typing as consume_typing;
use mizar_proof::status::consume_source_unary_caller_ensures_e1_typing as consume_ensures_typing;
use mizar_proof::status::check_source_unary_caller_ensures_e1_typing as check_ensures_typing;
use mizar_proof::status::check_source_unary_caller_ensures_e1_inhabitation as check_ensures_inhabitation;
use mizar_proof::status::check_source_unary_caller_ensures_e1_single_valuedness as check_ensures_single;
use mizar_proof::status::consume_source_unary_caller_e1_single_valuedness as consume_single;
use mizar_proof::status::consume_source_unary_caller_ensures_e1_single_valuedness as consume_ensures_single;
use mizar_proof::status::consume_source_unary_caller_e2 as consume_e2;
use mizar_proof::status::check_source_unary_caller_ensures_e2 as check_ensures_e2;
use mizar_proof::status::consume_source_unary_caller_ensures_e4_existential as consume_ensures_e4;
use mizar_proof::status::check_source_unary_caller_ensures_e4 as check_ensures_e4;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_checked_wire as produce_ensures_typing_checked_wire;
use mizar_proof::status::consume_source_unary_caller_ensures_e1_typing_checked_wire as consume_ensures_typing_checked_wire;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_metadata as produce_ensures_typing_metadata;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_checked_handoff as produce_ensures_typing_handoff;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_typing_trusted_metadata_with_wire as produce_ensures_typing_trusted;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_checked_wire as produce_ensures_single_checked_wire;
use mizar_proof::status::consume_source_unary_caller_ensures_e1_single_valuedness_checked_wire as consume_ensures_single_checked_wire;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_metadata as produce_ensures_single_metadata;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_checked_handoff as produce_ensures_single_handoff;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_single_valuedness_trusted_metadata_with_wire as produce_ensures_single_trusted;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_checked_wire as produce_ensures_inhabitation_checked_wire;
use mizar_proof::status::consume_source_unary_caller_ensures_e1_inhabitation_checked_wire as consume_ensures_inhabitation_checked_wire;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_metadata as produce_ensures_inhabitation_metadata;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_checked_handoff as produce_ensures_inhabitation_handoff;
use mizar_proof::status::produce_source_unary_caller_ensures_e1_inhabitation_trusted_metadata_with_wire as produce_ensures_inhabitation_trusted;
use mizar_proof::status::produce_source_unary_caller_ensures_e2_checked_wire as produce_ensures_e2_checked_wire;
use mizar_proof::status::consume_source_unary_caller_ensures_e2_checked_wire as consume_ensures_e2_checked_wire;
use mizar_proof::status::produce_source_unary_caller_ensures_e2_metadata as produce_ensures_e2_metadata;
use mizar_proof::status::produce_source_unary_caller_ensures_e2_checked_handoff as produce_ensures_e2_handoff;
use mizar_proof::status::produce_source_unary_caller_ensures_e2_trusted_metadata_with_wire as produce_ensures_e2_trusted;
use mizar_proof::status::produce_source_unary_caller_ensures_e4_checked_wire as produce_ensures_e4_checked_wire;
use mizar_proof::status::produce_source_unary_caller_ensures_e4_metadata as produce_ensures_e4;
use mizar_proof::status::produce_source_unary_caller_ensures_e4_checked_handoff as produce_ensures_e4_handoff;
use mizar_proof::status::consume_source_unary_caller_ensures_e4_checked_wire as consume_ensures_e4_checked_wire;
use mizar_proof::status::produce_source_unary_caller_ensures_e4_trusted_metadata_with_wire as produce_ensures_e4_trusted;
use mizar_proof::status::select_source_unary_caller_ensures_e4 as select_ensures_e4;
use mizar_proof::status::select_source_unary_caller_ensures_e1_typing as select_ensures_typing;
use mizar_proof::status::select_source_unary_caller_ensures_e1_single_valuedness as select_ensures_single;
use mizar_proof::status::select_source_unary_caller_ensures_e1_inhabitation as select_ensures_inhabitation;
use mizar_proof::status::select_source_unary_caller_ensures_e2 as select_ensures_e2;
use mizar_proof::status::project_source_unary_caller_ensures_e4_status as project_ensures_e4;
use mizar_proof::status::project_source_unary_caller_ensures_e1_typing_status as project_ensures_typing;
use mizar_proof::status::project_source_unary_caller_ensures_e1_single_valuedness_status as project_ensures_single;
use mizar_proof::status::project_source_unary_caller_ensures_e1_inhabitation_status as project_ensures_inhabitation;
use mizar_proof::status::project_source_unary_caller_ensures_e2_status as project_ensures_e2;
use mizar_proof::status::project_source_unary_caller_ensures_status as project_ensures;
use mizar_proof::selection::{VcProofSelection, merge_artifact_proof_selections};
use mizar_proof::status::{ProofStatusProjectionInput, project_status};
use mizar_proof::selection::{CandidateSourceId, ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
use mizar_proof::status::NativeUnaryCallerE2 as NativeE2;
use mizar_proof::status::NativeUnaryCallerE1Typing as NativeTyping;
use mizar_proof::status::NativeUnaryCallerE1SingleValuedness as NativeSingle;
use mizar_proof::status::accept_source_unary_caller_ensures_e1 as accept_ensures_e1;
use mizar_proof::status::accept_source_unary_caller_ensures as accept_ensures;
use mizar_vc::dependency_slice::{
    source_unary_child_call_canonical_inputs as canonical_unary_child,
    source_unary_caller_e4_canonical_inputs as canonical_caller_e4,
    source_unary_caller_ensures_e4_canonical_inputs as canonical_ensures_e4,
    source_unary_caller_ensures_e1_single_valuedness_canonical_inputs as canonical_ensures_single,
    source_unary_caller_ensures_e1_typing_canonical_inputs as canonical_ensures_typing,
    source_unary_caller_ensures_e1_inhabitation_canonical_inputs as canonical_ensures_inhabitation,
    source_unary_caller_e1_inhabitation_canonical_inputs as canonical_caller_e1,
    source_unary_caller_e1_typing_canonical_inputs as canonical_caller_typing,
    source_unary_caller_e1_single_valuedness_canonical_inputs as canonical_caller_single,
    source_unary_caller_e2_canonical_inputs as canonical_caller_e2,
};

#[test]
fn unary_caller_ensures_e1_typing_witness_draft_retains_native_capture() {
    use std::fs;
    use mizar_artifact::{proof_witness::{EvidenceKind, ProofStatus, ProofWitnessRef, ProofWitnessReadOptions,
            builtin_proof_witness_ref_json, read_builtin_proof_witness_ref},
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalJson, SchemaVersion, artifact_hash_domain, canonical_json_bytes,
            MinorVersionPolicy, SchemaVersionSupport, PublishedArtifactPath, PublishedArtifactReadOptions, read_published_artifact, write_published_artifact}};
    use mizar_checker::{type_checker::check_source_unary_child_call,
        typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNode, TypedNodeId, TypedNodeKind}};
    use mizar_frontend::{orchestration::Frontend, parsing::MizarParserSeam,
        source::{FrontendSourceLoader, source_unit_from_loaded}};
    use mizar_proof::{policy::{KernelEvidenceFormat, KernelEvidenceOrigin, KernelPolicyInput, VerifierPolicy},
        status::{SourceUnaryCallerE1TypingAssociation,
            produce_source_unary_caller_ensures_e1_typing_witness_draft as produce,
            consume_source_unary_caller_ensures_e1_typing_witness_file as consume,
            consume_source_unary_caller_ensures_e1_typing_witness_file_status as consume_status},
        witness_store::{ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance, ProofWitnessStoreError,
            read_source_unary_caller_ensures_e1_typing_witness_file as recover}};
    use mizar_resolve::{declarations::DeclarationShellCollector, env::{NamespacePath, SymbolEnv, SymbolEnvIndexes},
        resolved_ast::{ModuleId, SurfaceResolvedArena}, symbols::SignatureProjectionExtractor};
    use mizar_session::{DependencyArtifactRef, DiskSourceLoader, Edition, InMemorySessionIdAllocator,
        ModulePath, PackageId, SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput,
        ToolchainInfo, WorkspaceRoot, hash_text, lower_hex};
    let temporary = std::process::Command::new("mktemp").arg("-d").output().unwrap();
    assert!(temporary.status.success());
    let root = std::path::PathBuf::from(String::from_utf8(temporary.stdout).unwrap().trim());
    let path = root.join("src/caller.miz");
    fs::create_dir(root.join("src")).unwrap();
    let base = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object ensures result = b do return child(b); end; end;";
    let registry = SnapshotRegistry::new();
    let ids = InMemorySessionIdAllocator::new();
    let policy = VerifierPolicy::default();
    let denied = policy.clone().with_kernel_evidence_formats([]);
    let mut genuine_inputs: Option<(mizar_checker::typed_ast::TypedAst, mizar_core::core_ir::CoreIr,
        mizar_core::elaborator::SourceUnaryChildCallRequest)> = None;
    let mut first_association: Option<(ProofWitnessDraft, mizar_artifact::store::PublishedArtifactRead, ProofWitnessRef)> = None;
    for (index, text) in [base.to_owned(),
        base.replace("child", "descendant").replace("caller", "parent").replace("let b be", "let renamed be").replace("(b)", "(renamed)").replace("result = b", "result = renamed"),
        format!(":: native capture trivia\n{base}\n"),
        base.replace("algorithm", "terminating algorithm"),
        base.replace("result = b", "b = result"),
        base.replace(" ensures result = b", ""),
        base.replace("ensures result = b", "ensures result = b ensures result = b"),
        base.replace("return child(b)", "return b"),
    ].into_iter().enumerate() {
        fs::write(&path, &text).unwrap();
        let input = SourceInput {
            package_id: PackageId::new("native-e1-typing-draft"), module_path: ModulePath::new("caller"),
            normalized_path: mizar_session::normalize_path(&root, &path).unwrap(),
            edition: Edition::new("2026"), origin: SourceOriginInput::Disk { path: path.clone() },
        };
        let (snapshot, lease, loaded) = registry.load_snapshot(ids.next_request_id().unwrap(), (
            WorkspaceRoot::new(root.to_str().unwrap()), vec![], hash_text(include_str!("../../../../../Cargo.lock")),
            ToolchainInfo::new("caller-recorded-e1-typing-draft"), policy.policy_fingerprint().hash(),
        ), vec![(DiskSourceLoader::new(&root), input.clone())]).unwrap();
        assert_eq!(lease.snapshot, snapshot.id);
        assert_eq!(registry.get(snapshot.id), Some(snapshot.clone()));
        let [(loaded, received)] = <[_; 1]>::try_from(loaded).ok().unwrap();
        assert_eq!(received, input);
        assert_eq!(snapshot.source_versions[0].source_id, loaded.source_id);
        assert_eq!(snapshot.source_versions[0].source_hash, hash_text(&text));
        let unit = source_unit_from_loaded(loaded, path.clone());
        let frontend = Frontend::new(FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
            super::super::ParseOnlyImportProvider, MizarParserSeam).run_loaded(unit.clone()).unwrap();
        assert_eq!(frontend.source, unit);
        assert_eq!(frontend.diagnostics.len(), usize::from(index == 6), "source {index}: {:?}", frontend.diagnostics);
        let ast = frontend.ast.as_ref().unwrap();
        let module = ModuleId::new(input.package_id.clone(), input.module_path.clone());
        let shells = DeclarationShellCollector::new(ast, &module).collect();
        let collected = SignatureProjectionExtractor::new(ast, &shells,
            NamespacePath::new(module.path().as_str())).collect(&module);
        assert!(collected.diagnostics().is_empty());
        let symbols = collected.env();
        let source = SurfaceResolvedArena::lower(ast, &module).unwrap();
        assert_eq!(source.source_id(), snapshot.source_versions[0].source_id);
        let nodes = TypedArena::try_new(Some(TypedNodeId::new(source.arena().root().index())),
            source.arena().iter().map(|(id, node)| {
                TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                    .with_resolved_node(id).with_children(node.children().iter()
                        .map(|child| TypedNodeId::new(child.index())).collect())
            }).collect()).unwrap();
        let received = super::super::source_registration_receiver(&source, nodes);
        let typed = if index == 6 {
            assert_eq!(received.unwrap_err(), "typed AST source statement handoff is inconsistent");
            let (typed, _, _) = genuine_inputs.as_ref().unwrap();
            typed.clone()
        } else { received.unwrap() };
        let lowered = check_source_unary_child_call(&source, symbols, &typed)
            .and_then(|check| mizar_core::elaborator::lower_source_unary_child_call(&check));
        if index >= 6 { assert!(lowered.is_err(), "source {index}"); }
        let (core, request) = if index >= 4 {
            lowered.unwrap_or_else(|_| {
                let (_, core, request) = genuine_inputs.as_ref().unwrap();
                (core.clone(), request.clone())
            })
        } else { lowered.unwrap_or_else(|error| panic!("source {index}: {error}")) };
        let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone(),
            snapshot.clone(), policy.clone(), denied.clone(), input.clone(), unit.clone(), ast.snapshot_text());
        // Invalid source association wins before policy evaluation and path construction.
        if index >= 4 {
            let upstream = canonical_ensures_typing(&source, &typed, symbols, &core, &request).unwrap_err();
            for current_policy in [&policy, &denied] {
                for witness_path in ["proof-witnesses/caller/checked.bin", "invalid"] {
                    assert_eq!(produce(&source, &typed, symbols, &core, &request,
                        current_policy, &snapshot, witness_path).unwrap_err(), upstream, "source {index}");
                    let (_, read, expected) = first_association.as_ref().unwrap();
                    let mut malformed = read.clone();
                    malformed.path = PublishedArtifactPath::new(witness_path).unwrap();
                    malformed.value = CanonicalJson::null();
                    assert_eq!(consume(&source, &typed, symbols, &core, &request, current_policy,
                        &snapshot, &malformed, expected).unwrap_err(), upstream);
                    assert_eq!(consume_status(&source, &typed, symbols, &core, &request, current_policy,
                        &snapshot, &malformed, expected).unwrap_err(), upstream);
                }
            }
        } else {
            if let Some((prior_typed, prior_core, prior_request)) = genuine_inputs.as_ref() {
                let upstream = canonical_ensures_typing(&source, prior_typed, symbols, prior_core, prior_request).unwrap_err();
                for current_policy in [&policy, &denied] {
                    for witness_path in ["proof-witnesses/caller/checked.bin", "invalid"] {
                        assert_eq!(produce(&source, prior_typed, symbols, prior_core, prior_request,
                            current_policy, &snapshot, witness_path).unwrap_err(), upstream);
                        let (_, read, expected) = first_association.as_ref().unwrap();
                        let mut malformed = read.clone();
                        malformed.path = PublishedArtifactPath::new(witness_path).unwrap();
                        malformed.value = CanonicalJson::null();
                        assert_eq!(consume(&source, prior_typed, symbols, prior_core, prior_request,
                            current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream);
                        assert_eq!(consume_status(&source, prior_typed, symbols, prior_core, prior_request,
                            current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream);
                    }
                }
            }
            let original = SourceUnaryCallerE1TypingAssociation::from_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().unwrap();
            assert_eq!(original.1, canonical_ensures_typing(&source, &typed, symbols, &core, &request).unwrap().3);
            for current_policy in [policy.clone(), VerifierPolicy::release().with_require_kernel_certificates(true),
                VerifierPolicy::development(), VerifierPolicy::interactive(),
                policy.clone().with_kernel_evidence_formats([KernelEvidenceFormat::BuiltinKernelEvidence]),
                policy.clone().with_schema_version(policy.schema_version() + 1),
                policy.clone().with_profile_id("native-e1-typing-draft-variant")] {
                let legacy = project_ensures_typing(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                let checked = produce_ensures_typing_metadata(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                let metadata = checked.3.as_ref().unwrap();
                let handoff = produce_ensures_typing_handoff(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                assert_eq!(metadata, &caller_ensures_metadata_oracle(&handoff.4, 2, &checked.0, &current_policy));
                assert_eq!(checked.2, handoff.2);
                assert_eq!(metadata.evidence_schema_version, SchemaVersion::new(2, 0));
                let trusted = produce_ensures_typing_trusted(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                assert_eq!(trusted.1, checked.2);
                let target = checked.0.target_vc_fingerprint().sort_bytes();
                let candidate_id = CandidateSourceId::new(format!("source-unary-caller-ensures-e1-typing-v1:{}", lower_hex(&target))).unwrap();
                let kernel_input = KernelPolicyInput::from_kernel_result(&checked.0, KernelEvidenceOrigin::BuiltinDischarge);
                let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id.clone(), &kernel_input).unwrap();
                let selection = select_winner(&ProofEvidenceSet::new(target, None, current_policy.clone()).with_candidates([candidate]));
                let mut merged = merge_artifact_proof_selections([], [VcProofSelection::new(original.1.vc(), selection)]).unwrap();
                assert_eq!(merged.len(), 1);
                let expected_projection = project_status(ProofStatusProjectionInput::new(
                    merged.remove(0), current_policy.clone(), original.0.clone())).unwrap();
                assert_eq!(legacy, (expected_projection.clone(), original.1.clone()));
                let fingerprint = ArtifactHashRef::new(ArtifactHashClass::Interface,
                    "mizar-proof/source-unary-caller-ensures-e1-typing-original-obligation", SchemaVersion::new(1, 0),
                    original.0.obligation_fingerprint());
                let provenance = ProofWitnessProvenance::new(snapshot.id.fingerprint(),
                    "mizar-proof/source-unary-caller-ensures-e1-typing-witness-draft/v1", candidate_id,
                    KernelEvidenceOrigin::BuiltinDischarge, original.0.vc_fingerprint(),
                    original.1.fingerprint().hash(), snapshot.dependency_artifact_fingerprint(),
                    current_policy.policy_fingerprint().hash(), metadata.checker_schema_version,
                    metadata.evidence_schema_version).unwrap().with_accepted_result_hash(metadata.accepted_result_hash.digest);
                let schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
                    "mizar-proof/source-unary-caller-ensures-e1-typing-checked-wire", metadata.evidence_schema_version, true).unwrap();
                let witness_path = format!("proof-witnesses/caller-{index}/checked.bin");
                let expected_draft = ProofWitnessDraft::new(original.0.obligation_id(), original.0.obligation_anchor().clone(),
                    fingerprint.clone(), &expected_projection, trusted.0.clone(), schema.clone(), checked.2.clone(),
                    &witness_path, provenance.clone()).unwrap();
                let actual = produce(&source, &typed, symbols, &core, &request, &current_policy, &snapshot, &witness_path).unwrap();
                assert_eq!(actual, (expected_projection, original.1.clone(), expected_draft));
                assert_eq!(actual.2.payload_bytes(), checked.2);
                assert_eq!(actual.2.kernel_acceptance(), metadata);
                assert_eq!(actual.2.provenance(), &provenance);
                assert_eq!(actual.2.payload_schema(), &schema);
                assert_eq!(actual.2.obligation_fingerprint(), &fingerprint);
                assert_eq!(actual.2.witness_path(), witness_path);
                assert_eq!(actual.2.payload_hash_value(), CanonicalJson::object([
                    ("hash_domain", CanonicalJson::string("mizar-proof/witness-payload/v1")),
                    ("obligation_fingerprint", CanonicalJson::string(fingerprint.to_artifact_hash_string())),
                    ("payload_bytes_hex", CanonicalJson::string(lower_hex(&checked.2))),
                    ("payload_schema_family", CanonicalJson::string(schema.family())),
                    ("payload_schema_version", CanonicalJson::string(schema.version().to_string())),
                    ("selected_evidence_hash", CanonicalJson::string(lower_hex(metadata.accepted_result_hash.digest.as_bytes()))),
                    ("verifier_policy_fingerprint", CanonicalJson::string(lower_hex(current_policy.policy_fingerprint().hash().as_bytes()))),
                ]).unwrap());
                assert_eq!(actual.1.status(), &mizar_vc::vc_ir::VcStatus::Open);
                assert_eq!(actual.1.completeness(), mizar_vc::dependency_slice::DependencySliceCompleteness::IncompleteUncacheable);
                assert!(actual.1.requires_cache_miss());
                assert!(!actual.0.reuse_metadata().cache_reuse_predicate_complete());
                assert_eq!(actual.0.artifact_publication().gap(), Some(mizar_proof::status::ArtifactPublicationGap::DischargedBuiltinWitnessUnsupported));
                assert_eq!(actual.0.accepted_witness_obligation_id(), None);
                assert_eq!(actual.0.trusted_used_axioms(), None);
                assert_eq!(actual.2.provenance().trusted_used_axioms_ref(), None);
                assert_eq!(actual.2.provenance().advisory_backend_ref(), None);
                assert_eq!(actual.2.source_theorem_file_value().unwrap_err(), "unsupported source theorem draft FILE profile");
                assert!(!root.join(&witness_path).exists());
                assert_eq!(produce(&source, &typed, symbols, &core, &request, &current_policy, &snapshot, &witness_path).unwrap(), actual);
                assert_eq!(produce_ensures_typing_metadata(&source, &typed, symbols, &core, &request, &current_policy).unwrap(), checked);
                assert_eq!(project_ensures_typing(&source, &typed, symbols, &core, &request, &current_policy).unwrap(), legacy);
                let prior = (actual.clone(), checked.clone(), legacy.clone());
                let file = actual.2.source_unary_caller_ensures_e1_typing_file_value().unwrap();
                let wire_hex = checked.2.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
                let expected_metadata = CanonicalJson::object([
                    ("accepted_result_hash", CanonicalJson::string(metadata.accepted_result_hash.to_artifact_hash_string())),
                    ("checker_schema_version", CanonicalJson::string(metadata.checker_schema_version.to_string())),
                    ("evidence_schema_version", CanonicalJson::string(metadata.evidence_schema_version.to_string())),
                    ("formula_context_hash", metadata.formula_context_hash.as_ref().map_or_else(CanonicalJson::null,
                        |hash| CanonicalJson::string(hash.to_artifact_hash_string()))),
                    ("formula_evidence_hash", CanonicalJson::string(metadata.formula_evidence_hash.to_artifact_hash_string())),
                    ("kernel_profile_fingerprint", CanonicalJson::string(metadata.kernel_profile_fingerprint.to_artifact_hash_string())),
                    ("provenance_hash", CanonicalJson::string(metadata.provenance_hash.to_artifact_hash_string())),
                    ("substitution_evidence_hash", CanonicalJson::string(metadata.substitution_evidence_hash.to_artifact_hash_string())),
                    ("target_binding_hash", CanonicalJson::string(metadata.target_binding_hash.to_artifact_hash_string())),
                    ("verifier_policy_fingerprint", CanonicalJson::string(metadata.verifier_policy_fingerprint.to_artifact_hash_string())),
                ]).unwrap();
                let expected_file = CanonicalJson::object([
                    ("kernel_acceptance", expected_metadata.clone()),
                    ("obligation_fingerprint", CanonicalJson::string(fingerprint.to_artifact_hash_string())),
                    ("obligation_id", CanonicalJson::string(original.0.obligation_id())),
                    ("payload_bytes_hex", CanonicalJson::string(&wire_hex)),
                    ("payload_schema_family", CanonicalJson::string("mizar-proof/source-unary-caller-ensures-e1-typing-checked-wire")),
                    ("payload_schema_version", CanonicalJson::string("2.0")),
                    ("schema_family", CanonicalJson::string("mizar-proof/source-unary-caller-ensures-e1-typing-witness-file")),
                    ("schema_version", CanonicalJson::string("1.0")),
                ]).unwrap();
                assert_eq!(file, expected_file);
                let context_json = metadata.formula_context_hash.as_ref().map_or_else(|| "null".to_owned(),
                    |hash| format!("\"{}\"", hash.to_artifact_hash_string()));
                let expected_bytes = format!(concat!(
                    "{{\"kernel_acceptance\":{{\"accepted_result_hash\":\"{}\",\"checker_schema_version\":\"{}\",",
                    "\"evidence_schema_version\":\"{}\",\"formula_context_hash\":{},\"formula_evidence_hash\":\"{}\",",
                    "\"kernel_profile_fingerprint\":\"{}\",\"provenance_hash\":\"{}\",\"substitution_evidence_hash\":\"{}\",",
                    "\"target_binding_hash\":\"{}\",\"verifier_policy_fingerprint\":\"{}\"}},",
                    "\"obligation_fingerprint\":\"{}\",\"obligation_id\":\"{}\",\"payload_bytes_hex\":\"{}\",",
                    "\"payload_schema_family\":\"mizar-proof/source-unary-caller-ensures-e1-typing-checked-wire\",",
                    "\"payload_schema_version\":\"2.0\",\"schema_family\":\"mizar-proof/source-unary-caller-ensures-e1-typing-witness-file\",",
                    "\"schema_version\":\"1.0\"}}\n"),
                    metadata.accepted_result_hash.to_artifact_hash_string(), metadata.checker_schema_version,
                    metadata.evidence_schema_version, context_json, metadata.formula_evidence_hash.to_artifact_hash_string(),
                    metadata.kernel_profile_fingerprint.to_artifact_hash_string(), metadata.provenance_hash.to_artifact_hash_string(),
                    metadata.substitution_evidence_hash.to_artifact_hash_string(), metadata.target_binding_hash.to_artifact_hash_string(),
                    metadata.verifier_policy_fingerprint.to_artifact_hash_string(), fingerprint.to_artifact_hash_string(),
                    original.0.obligation_id(), wire_hex).into_bytes();
                assert_eq!(canonical_json_bytes(&file), expected_bytes);
                let transport = root.join("unpublished-caller-files");
                let published_path = PublishedArtifactPath::new(&witness_path).unwrap();
                let domain = artifact_hash_domain("mizar-proof/source-unary-caller-ensures-e1-typing-witness-file", SchemaVersion::new(1, 0));
                let written = write_published_artifact(&transport, &published_path, &file, &domain, &[]).unwrap();
                assert_eq!(written.artifact_hash, domain.hash(&expected_file, &[]));
                assert_eq!(fs::read(transport.join(&witness_path)).unwrap(), expected_bytes);
                let read = read_published_artifact(&transport, &published_path, PublishedArtifactReadOptions {
                    artifact_hash_domain: Some(&domain), hash_excluded_paths: &[], expected_artifact_hash: Some(written.artifact_hash),
                }).unwrap();
                assert_eq!(read, mizar_artifact::store::PublishedArtifactRead {
                    path: published_path.clone(), value: expected_file, artifact_hash: Some(written.artifact_hash),
                });
                let expected_ref = ProofWitnessRef {
                    schema_version: SchemaVersion::new(3, 0), obligation_id: original.0.obligation_id().into(),
                    obligation_fingerprint: fingerprint.clone(), proof_status: ProofStatus::DischargedBuiltin,
                    evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence, witness_path: witness_path.clone(),
                    witness_artifact_hash: ArtifactHashRef::new(ArtifactHashClass::Artifact,
                        "mizar-proof/source-unary-caller-ensures-e1-typing-witness-file", SchemaVersion::new(1, 0), written.artifact_hash),
                    kernel_acceptance: metadata.clone(),
                };
                let reference_json = CanonicalJson::object([
                    ("schema_version", CanonicalJson::string("3.0")),
                    ("obligation_id", CanonicalJson::string(original.0.obligation_id())),
                    ("obligation_fingerprint", CanonicalJson::string(fingerprint.to_artifact_hash_string())),
                    ("proof_status", CanonicalJson::string("discharged_builtin")),
                    ("evidence_kind", CanonicalJson::string("formula_substitution_kernel_evidence")),
                    ("witness_path", CanonicalJson::string(&witness_path)),
                    ("witness_artifact_hash", CanonicalJson::string(expected_ref.witness_artifact_hash.to_artifact_hash_string())),
                    ("kernel_acceptance", expected_metadata),
                ]).unwrap();
                assert_eq!(builtin_proof_witness_ref_json(&expected_ref).unwrap(), reference_json);
                assert_eq!(read_builtin_proof_witness_ref(&reference_json, ProofWitnessReadOptions {
                    artifact_path: Some(read.path.as_str()), expected_witness_artifact_hash: Some(&expected_ref.witness_artifact_hash),
                }).unwrap(), expected_ref);
                let reader_before = (read.clone(), expected_ref.clone());
                let transport_value = |path: &PublishedArtifactPath, value: &CanonicalJson| {
                    write_published_artifact(&transport, path, value, &domain, &[]).unwrap();
                    read_published_artifact(&transport, path, PublishedArtifactReadOptions {
                        artifact_hash_domain: Some(&domain), ..Default::default()
                    }).unwrap()
                };
                assert_eq!(recover(&read, &expected_ref).unwrap(), checked.2);
                let staged = actual.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&read, &expected_ref).unwrap();
                let consumed = consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap();
                assert_eq!(consumed.1, actual.1);
                assert_eq!(consumed.2, staged);
                assert_eq!(consumed.0.artifact_publication(), mizar_proof::status::ArtifactStatusPublication::Publishable(
                    mizar_proof::status::CurrentArtifactObligationStatus::Accepted));
                assert_eq!(consumed.0.accepted_witness_obligation_id(), Some(original.0.obligation_id()));
                assert_eq!((consumed.0.vc(), consumed.0.obligation_id(), consumed.0.selected_class(),
                    consumed.0.projected_status(), consumed.0.trusted_used_axioms(), consumed.0.diagnostic_refs(),
                    consumed.0.explanation_ref(), consumed.0.reuse_metadata()),
                    (actual.0.vc(), actual.0.obligation_id(), actual.0.selected_class(),
                    actual.0.projected_status(), actual.0.trusted_used_axioms(), actual.0.diagnostic_refs(),
                    actual.0.explanation_ref(), actual.0.reuse_metadata()));
                assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), consumed);
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), staged);
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), staged);
                let generic = mizar_proof::witness_store::stage(actual.2.clone()).unwrap();
                assert_eq!((staged.obligation_id(), staged.obligation_anchor(), staged.obligation_fingerprint(),
                    staged.selected_class(), staged.selected_evidence_hash(), staged.witness_path(), staged.provenance()),
                    (generic.obligation_id(), generic.obligation_anchor(), generic.obligation_fingerprint(),
                    generic.selected_class(), generic.selected_evidence_hash(), generic.witness_path(), generic.provenance()));
                assert_eq!(staged.payload_schema(), &ProofWitnessPayloadSchema::with_canonical_bytes_required(
                    "mizar-proof/source-unary-caller-ensures-e1-typing-witness-file", SchemaVersion::new(1, 0), true).unwrap());
                assert_eq!(staged.staged_payload_hash(), &expected_ref.witness_artifact_hash);
                assert_eq!(staged.artifact_reference_candidate(), Some(&expected_ref));
                assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&read, &expected_ref).unwrap(), staged);
                let staging_mismatch = "source unary caller ensures E1 typing witness file staging mismatch";
                if (index == 0 && current_policy == VerifierPolicy::development()) || (index == 1 && current_policy == policy) {
                    let (first_draft, first_read, first_ref) = first_association.as_ref().unwrap();
                    assert_ne!(expected_ref, *first_ref);
                    let mut associated_ref = expected_ref.clone();
                    associated_ref.witness_path = first_ref.witness_path.clone();
                    let associated_read = transport_value(&first_read.path, &file);
                    assert_eq!(recover(&associated_read, &associated_ref).unwrap(), checked.2);
                    assert_eq!(first_draft.clone().stage_source_unary_caller_ensures_e1_typing_file(&associated_read, &associated_ref).unwrap_err(), staging_mismatch);
                    assert_eq!(recover(first_read, first_ref).unwrap(), first_draft.payload_bytes());
                    assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                        &snapshot, first_read, first_ref).unwrap_err(), staging_mismatch);
                    assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                        &snapshot, first_read, first_ref).unwrap_err(), staging_mismatch);
                }
                if first_association.is_none() { first_association = Some((actual.2.clone(), read.clone(), expected_ref.clone())); }
                assert_eq!(recover(&read, &expected_ref).unwrap(), checked.2);
                assert_eq!((&read, &expected_ref), (&reader_before.0, &reader_before.1));
                assert_eq!(actual.2.source_unary_caller_ensures_e1_typing_file_value().unwrap(), file);
                assert!(generic.artifact_reference_candidate().is_none());
                let mut detached = file.clone();
                let CanonicalJson::Object(fields) = &mut detached else { panic!("caller FILE must be an object") };
                fields.insert("payload_bytes_hex".into(), CanonicalJson::string("00"));
                assert_ne!(detached, file);
                assert_eq!(actual.2.source_unary_caller_ensures_e1_typing_file_value().unwrap(), file);
                let alternate = produce(&source, &typed, symbols, &core, &request, &current_policy, &snapshot,
                    "proof-witnesses/caller/alternate.json").unwrap();
                assert_eq!(alternate.2.source_unary_caller_ensures_e1_typing_file_value().unwrap(), file);
                let alternate_path = PublishedArtifactPath::new(alternate.2.witness_path()).unwrap();
                write_published_artifact(&transport, &alternate_path, &file, &domain, &[]).unwrap();
                let alternate_read = read_published_artifact(&transport, &alternate_path, PublishedArtifactReadOptions {
                    artifact_hash_domain: Some(&domain), ..Default::default()
                }).unwrap();
                let mut alternate_ref = expected_ref.clone();
                alternate_ref.witness_path = alternate_path.as_str().into();
                assert_eq!(recover(&alternate_read, &alternate_ref).unwrap(), checked.2);
                let alternate_staged = alternate.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&alternate_read, &alternate_ref).unwrap();
                assert_eq!(alternate_staged.witness_path(), alternate_path.as_str());
                assert_eq!(alternate_staged.artifact_reference_candidate(), Some(&alternate_ref));
                assert_eq!(alternate_staged.provenance(), alternate.2.provenance());
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &alternate_read, &alternate_ref).unwrap(), alternate_staged);
                assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &alternate_read, &alternate_ref).unwrap(),
                    (consumed.0.clone(), alternate.1.clone(), alternate_staged.clone()));
                assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&alternate_read, &alternate_ref).unwrap_err(), staging_mismatch);
                use mizar_artifact::{
                    manifest::{ArtifactManifest, ManifestCommitOptions, ManifestProofWitnessEntry,
                        ManifestProvenance, ManifestTransaction, ModuleArtifactEntry, PackageIdentity},
                    module_summary::{ModuleSummaryIdentity, SourceRangeSummary},
                    verified_artifact::{BuildProvenance, ObligationMetadata, ObligationStatus,
                        VERIFIED_ARTIFACT_SCHEMA_FAMILY, VerifiedArtifact,
                        artifact_hash_excluded_paths, builtin_verified_artifact_json},
                };
                use mizar_proof::witness_store::{CommittedWitnessPublicationProof, publish_ref};
                let module = ModuleSummaryIdentity {
                    package_id: input.package_id.as_str().into(), package_version: None,
                    lockfile_identity: None, module_path: input.module_path.as_str().into(), language_edition: "2026".into(),
                };
                let reuse = actual.0.reuse_metadata();
                let interface = |family: &str, digest| ArtifactHashRef::new(ArtifactHashClass::Interface,
                    family, SchemaVersion::new(1, 0), digest);
                // This enclosing schema assembly names only the actual checked E1 typing; raw projection remains unchanged.
                let mut artifact = VerifiedArtifact {
                    schema_version: SchemaVersion::new(2, 0), module: module.clone(), source_file: "src/caller.miz".into(),
                    source_hash: snapshot.source_versions[0].source_hash, verified_at: None,
                    interface_hash: original.0.vc_fingerprint(), implementation_hash: fingerprint.digest,
                    exports: vec![], expressions: vec![], statements: vec![], diagnostics: vec![],
                    obligations: vec![ObligationMetadata {
                        obligation_id: staged.obligation_id().into(),
                        obligation_anchor: Some(staged.obligation_anchor().as_str().into()), owner_origin_id: None,
                        source_range: SourceRangeSummary { start_byte: 0, end_byte: text.len() as u64 },
                        obligation_kind: "source_unary_caller_ensures_e1_typing".into(), statement_summary: text.clone(),
                        obligation_fingerprint: fingerprint.clone(),
                        vc_fingerprint: interface("mizar-proof/source-unary-caller-ensures-e1-typing-vc", reuse.vc_fingerprint()),
                        local_context_fingerprint: interface("mizar-proof/source-unary-caller-ensures-e1-typing-context", reuse.local_context_fingerprint()),
                        dependency_slice_fingerprint: interface("mizar-proof/source-unary-caller-ensures-e1-typing-dependency-slice", reuse.dependency_slice_fingerprint()),
                        verifier_policy_fingerprint: metadata.verifier_policy_fingerprint.clone(),
                        status: ObligationStatus::Accepted, accepted_witness_obligation_id: Some(staged.obligation_id().into()),
                        deterministic_discharge_hash: None, diagnostic_ref: None,
                    }],
                    proof_witnesses: vec![expected_ref.clone()],
                    provenance: BuildProvenance {
                        toolchain: snapshot.toolchain.identity().into(), language_edition: "2026".into(),
                        lockfile_hash: ArtifactHashRef::new(ArtifactHashClass::Artifact, "mizar-build/lockfile",
                            SchemaVersion::new(1, 0), snapshot.lockfile_hash),
                        verifier_config_hash: metadata.verifier_policy_fingerprint.clone(),
                        dependency_artifact_hashes: vec![], cache_key: None, captured_source: None,
                    },
                };
                let (interface_hash, implementation_hash) = artifact.refresh_hashes().unwrap();
                let main_path = PublishedArtifactPath::new("main.mizir.json").unwrap();
                let main_domain = artifact_hash_domain(VERIFIED_ARTIFACT_SCHEMA_FAMILY, SchemaVersion::new(2, 0));
                let main_json = builtin_verified_artifact_json(&artifact).unwrap();
                let committed_root = transport.join(format!("committed-{index}-{}", lower_hex(current_policy.policy_fingerprint().hash().as_bytes())));
                let main_write = write_published_artifact(&committed_root, &main_path, &main_json, &main_domain,
                    &artifact_hash_excluded_paths()).unwrap();
                let module_entry = ModuleArtifactEntry {
                    module: module.clone(), source_file: artifact.source_file.clone(), source_hash: artifact.source_hash,
                    artifact_file: main_path.as_str().into(),
                    artifact_hash: ArtifactHashRef::new(ArtifactHashClass::Artifact, VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        SchemaVersion::new(2, 0), main_write.artifact_hash),
                    interface_hash: ArtifactHashRef::new(ArtifactHashClass::Interface, VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        SchemaVersion::new(2, 0), interface_hash),
                    implementation_hash: ArtifactHashRef::new(ArtifactHashClass::Implementation, VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        SchemaVersion::new(2, 0), implementation_hash),
                    module_summary_file: None, module_summary_hash: None, module_summary_interface_hash: None,
                    registration_summary_file: None, registration_summary_hash: None, registration_interface_hash: None,
                    proof_witnesses: vec![ManifestProofWitnessEntry {
                        obligation_id: expected_ref.obligation_id.clone(), obligation_fingerprint: fingerprint.clone(),
                        witness_path: witness_path.clone(), witness_artifact_hash: expected_ref.witness_artifact_hash.clone(),
                    }], diagnostics_hash: None,
                };
                let manifest = ArtifactManifest {
                    schema_version: mizar_artifact::manifest::current_schema_version(),
                    package: PackageIdentity { package_id: module.package_id.clone(), package_version: None, lockfile_identity: None },
                    artifact_root: "caller-publication".into(), lockfile_hash: artifact.provenance.lockfile_hash.clone(),
                    toolchain: artifact.provenance.toolchain.clone(), language_edition: "2026".into(),
                    verifier_config_hash: artifact.provenance.verifier_config_hash.clone(), modules: vec![], development_artifacts: vec![],
                    provenance: ManifestProvenance { generated_by: "mizar-test".into(), manifest_policy: "caller-ensures-e1-typing".into(),
                        transaction_format: "manifest-transaction-v1".into() },
                };
                write_published_artifact(&committed_root, &published_path, &file, &domain, &[]).unwrap();
                let mut transaction = ManifestTransaction::begin(&committed_root, manifest, None).unwrap();
                transaction.stage_module(module_entry.clone()).unwrap();
                let commit = transaction.commit(ManifestCommitOptions::default()).unwrap();
                let token = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                    &commit, &committed_root, &module, snapshot.id.fingerprint()).unwrap();
                let published = publish_ref(&staged, &token).unwrap();
                assert_eq!(published.reference(), &expected_ref);
                assert_eq!(published.provenance(), &provenance);
                assert_eq!(actual.0.accepted_witness_obligation_id(), None);
                assert_eq!(publish_ref(&staged, &token).unwrap(), published);
                assert_eq!(token.committed_main_artifact_hash(), &module_entry.artifact_hash);
                assert!(matches!(publish_ref(&generic, &token),
                    Err(ProofWitnessStoreError::UnsupportedWitnessPublication { .. })));
                if index == 0 && current_policy == policy {
                    for mutation in 0..3 {
                        let mut altered_entry = module_entry.clone();
                        match mutation {
                            0 => altered_entry.proof_witnesses.clear(),
                            1 => {
                                let mut extra = altered_entry.proof_witnesses[0].clone();
                                extra.obligation_id.push_str("-extra");
                                altered_entry.proof_witnesses.push(extra);
                            }
                            _ => altered_entry.proof_witnesses[0].witness_path = alternate_ref.witness_path.clone(),
                        }
                        let mut transaction = ManifestTransaction::begin(&committed_root, commit.manifest().clone(), None).unwrap();
                        transaction.stage_module(altered_entry).unwrap();
                        assert!(matches!(transaction.commit(ManifestCommitOptions::default()),
                            Err(mizar_artifact::manifest::ManifestError::WitnessCoverageMismatch { .. })), "manifest mutation {mutation}");
                    }
                    for path in [committed_root.join(&witness_path), committed_root.join(main_path.as_str())] {
                        let bytes = fs::read(&path).unwrap();
                        for replacement in [None, Some([bytes.as_slice(), b" "].concat())] {
                            if let Some(replacement) = replacement { fs::write(&path, replacement).unwrap(); }
                            else { fs::remove_file(&path).unwrap(); }
                            assert!(CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                                &commit, &committed_root, &module, snapshot.id.fingerprint()).is_err());
                            // A retained token records past validation and does not reread current files.
                            assert_eq!(publish_ref(&staged, &token).unwrap(), published);
                        }
                        fs::write(&path, bytes).unwrap();
                        assert!(CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                            &commit, &committed_root, &module, snapshot.id.fingerprint()).is_ok());
                    }
                    let stale = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                        &commit, &committed_root, &module, hash_text("stale caller snapshot")).unwrap();
                    assert_eq!(publish_ref(&staged, &stale), Err(ProofWitnessStoreError::StaleBuildSnapshot));
                    let alternate_root = committed_root.join("alternate-path");
                    write_published_artifact(&alternate_root, &alternate_path, &file, &domain, &[]).unwrap();
                    let mut alternate_artifact = artifact.clone();
                    alternate_artifact.proof_witnesses[0] = alternate_ref.clone();
                    let (alternate_interface, alternate_implementation) = alternate_artifact.refresh_hashes().unwrap();
                    let alternate_json = builtin_verified_artifact_json(&alternate_artifact).unwrap();
                    let alternate_write = write_published_artifact(&alternate_root, &main_path, &alternate_json,
                        &main_domain, &artifact_hash_excluded_paths()).unwrap();
                    let mut alternate_entry = module_entry.clone();
                    alternate_entry.artifact_hash.digest = alternate_write.artifact_hash;
                    alternate_entry.interface_hash.digest = alternate_interface;
                    alternate_entry.implementation_hash.digest = alternate_implementation;
                    let mut transaction = ManifestTransaction::begin(&alternate_root, commit.manifest().clone(), None).unwrap();
                    transaction.stage_module(alternate_entry.clone()).unwrap();
                    assert!(matches!(transaction.commit(ManifestCommitOptions::default()),
                        Err(mizar_artifact::manifest::ManifestError::WitnessCoverageMismatch { .. })));
                    alternate_entry.proof_witnesses[0].witness_path = alternate_ref.witness_path.clone();
                    let mut transaction = ManifestTransaction::begin(&alternate_root, commit.manifest().clone(), None).unwrap();
                    transaction.stage_module(alternate_entry).unwrap();
                    let alternate_commit = transaction.commit(ManifestCommitOptions::default()).unwrap();
                    let alternate_token = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                        &alternate_commit, &alternate_root, &module, snapshot.id.fingerprint()).unwrap();
                    let alternate_published = publish_ref(&alternate_staged, &alternate_token).unwrap();
                    assert_eq!(alternate_published.reference(), &alternate_ref);
                    assert_eq!(alternate_published.provenance(), alternate.2.provenance());
                    assert!(matches!(publish_ref(&alternate_staged, &token),
                        Err(ProofWitnessStoreError::MissingCommittedWitnessReference { .. })));
                    assert!(matches!(publish_ref(&staged, &alternate_token),
                        Err(ProofWitnessStoreError::MissingCommittedWitnessReference { .. })));
                    // Separate whole-Ref field mutations, including the arbitrary-wire recovery control.
                    let CanonicalJson::Object(fields) = &file else { unreachable!() };
                    let prefix = "source unary caller ensures E1 typing witness file";
                    let invalid = format!("invalid {prefix}");
                    let mut cases = vec![(CanonicalJson::null(), format!("{prefix} must be an object"))];
                    let mut incompatible = fields.clone();
                    incompatible.insert("schema_version".into(), CanonicalJson::string("1.1"));
                    incompatible.insert("payload_bytes_hex".into(), CanonicalJson::null());
                    incompatible.insert("kernel_acceptance".into(), CanonicalJson::null());
                    let support = SchemaVersionSupport::new("mizar-proof/source-unary-caller-ensures-e1-typing-witness-file",
                        1, 0, MinorVersionPolicy::UpToSupported);
                    cases.push((CanonicalJson::Object(incompatible), support.check_at_path(Some("1.1"),
                        published_path.as_str()).unwrap_err().to_string()));
                    for (key, replacement, error) in [
                        ("schema_family", Some(CanonicalJson::string("foreign/file")), format!(
                            "incompatible schema family for mizar-proof/source-unary-caller-ensures-e1-typing-witness-file: actual version 1.0, supported {}, artifact path {}",
                            support.supported_range(), published_path.as_str())),
                        ("obligation_id", None, format!("{invalid} fields")),
                        ("unknown", Some(CanonicalJson::string("")), format!("{invalid} fields")),
                        ("obligation_id", Some(CanonicalJson::null()), format!("{prefix} obligation_id must be a string")),
                        ("kernel_acceptance", Some(CanonicalJson::null()), format!("{prefix} kernel_acceptance must be an object")),
                        ("payload_schema_family", Some(CanonicalJson::string("foreign/wire")), format!("{invalid} payload profile")),
                        ("payload_schema_version", Some(CanonicalJson::string("1.0")), format!("{invalid} payload profile")),
                    ] {
                        let mut value = fields.clone();
                        if let Some(replacement) = replacement { value.insert(key.into(), replacement); }
                        else { value.remove(key); }
                        cases.push((CanonicalJson::Object(value), error));
                    }
                    for hex in ["", "0", "AA", "0g", "é"] {
                        let mut value = fields.clone();
                        value.insert("payload_bytes_hex".into(), CanonicalJson::string(hex));
                        cases.push((CanonicalJson::Object(value), format!("{invalid} payload hex")));
                    }
                    let CanonicalJson::Object(mut malformed_metadata) = fields["kernel_acceptance"].clone() else { unreachable!() };
                    malformed_metadata.insert("accepted_result_hash".into(), CanonicalJson::string("bad-hash"));
                    let mut value = fields.clone();
                    value.insert("kernel_acceptance".into(), CanonicalJson::Object(malformed_metadata.clone()));
                    let CanonicalJson::Object(mut lower) = reference_json.clone() else { unreachable!() };
                    lower.insert("kernel_acceptance".into(), CanonicalJson::Object(malformed_metadata));
                    let lower_error = read_builtin_proof_witness_ref(&CanonicalJson::Object(lower),
                        ProofWitnessReadOptions::default()).unwrap_err().to_string();
                    cases.push((CanonicalJson::Object(value), lower_error));
                    assert_eq!(cases.len(), 15);
                    for (value, error) in cases {
                        let received = transport_value(&published_path, &value);
                        let mut expected = expected_ref.clone();
                        expected.witness_artifact_hash.digest = received.artifact_hash.unwrap();
                        assert_eq!(received.value, value);
                        assert_eq!(recover(&received, &expected).unwrap_err(), error);
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &received, &expected).unwrap_err(), error);
                        if value == CanonicalJson::null() {
                            assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), error);
                        }
                        for draft in [&actual.2, &alternate.2] {
                            assert_eq!(draft.clone().stage_source_unary_caller_ensures_e1_typing_file(&received, &expected).unwrap_err(), error);
                        }
                    }
                    let hash_error = format!("{prefix} read hash mismatch");
                    let foreign_domain = artifact_hash_domain("foreign/file", SchemaVersion::new(1, 0));
                    transport_value(&published_path, &file);
                    for domain in [None, Some(&foreign_domain)] {
                        let wrong = read_published_artifact(&transport, &published_path, PublishedArtifactReadOptions {
                            artifact_hash_domain: domain, ..Default::default()
                        }).unwrap();
                        assert_ne!(wrong.artifact_hash, read.artifact_hash);
                        assert_eq!(recover(&wrong, &expected_ref).unwrap_err(), hash_error);
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &wrong, &expected_ref).unwrap_err(), hash_error);
                        assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &wrong, &expected_ref).unwrap_err(), hash_error);
                        assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&wrong, &expected_ref).unwrap_err(), hash_error);
                    }
                    let mut edited = read.clone();
                    edited.value = detached.clone();
                    assert_ne!(domain.hash(&edited.value, &[]), edited.artifact_hash.unwrap());
                    assert_eq!(recover(&edited, &expected_ref).unwrap_err(), hash_error);
                    assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                        &snapshot, &edited, &expected_ref).unwrap_err(), hash_error);
                    assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                        &snapshot, &edited, &expected_ref).unwrap_err(), hash_error);
                    assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&edited, &expected_ref).unwrap_err(), hash_error);
                    let foreign_hash = hash_text("foreign caller reader association");
                    for mutation in 0..18 {
                        let mut expected = expected_ref.clone();
                        let acceptance = &mut expected.kernel_acceptance;
                        match mutation {
                            0 => expected.schema_version = SchemaVersion::new(2, 0),
                            1 => expected.proof_status = ProofStatus::KernelVerified,
                            2 => expected.evidence_kind = EvidenceKind::BuiltinCertificate,
                            3 => expected.obligation_id.push_str("-other"),
                            4 => expected.obligation_fingerprint.class = ArtifactHashClass::Artifact,
                            5 => expected.witness_path = "proof-witnesses/other.json".into(),
                            6 => expected.witness_artifact_hash.digest = foreign_hash,
                            7 => acceptance.kernel_profile_fingerprint.digest = foreign_hash,
                            8 => acceptance.verifier_policy_fingerprint.digest = foreign_hash,
                            9 => acceptance.checker_schema_version = SchemaVersion::new(2, 0),
                            10 => acceptance.evidence_schema_version = SchemaVersion::new(1, 0),
                            11 => acceptance.target_binding_hash.digest = foreign_hash,
                            12 => acceptance.formula_evidence_hash.digest = foreign_hash,
                            13 => acceptance.substitution_evidence_hash.digest = foreign_hash,
                            14 => acceptance.provenance_hash.digest = foreign_hash,
                            15 => acceptance.accepted_result_hash.digest = foreign_hash,
                            16 => expected.obligation_fingerprint.digest = foreign_hash,
                            17 => acceptance.formula_context_hash = Some(expected.obligation_fingerprint.clone()),
                            _ => unreachable!(),
                        }
                        assert_ne!(expected, expected_ref);
                        let error = recover(&read, &expected).unwrap_err();
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &read, &expected).unwrap_err(), error);
                        assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &read, &expected).unwrap_err(), error);
                        assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&read, &expected).unwrap_err(), error, "expected Ref mutation {mutation}");
                    }
                    for name in ["proof-witnesses/foreign.json", "other/checked.json"] {
                        let moved = transport_value(&PublishedArtifactPath::new(name).unwrap(), &file);
                        let error = recover(&moved, &expected_ref).unwrap_err();
                        let consumer_error = if name.starts_with("proof-witnesses/") { error.clone() }
                            else { produce(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, name).unwrap_err() };
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &moved, &expected_ref).unwrap_err(), consumer_error);
                        assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &moved, &expected_ref).unwrap_err(), consumer_error);
                        assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&moved, &expected_ref).unwrap_err(), error, "foreign path {name}");
                    }
                    for mutation in ["family", "version", "evidence", "wire"] {
                        let mut expected = expected_ref.clone();
                        match mutation {
                            "family" => expected.obligation_fingerprint.schema_family = "foreign/original".into(),
                            "version" => expected.obligation_fingerprint.schema_version = SchemaVersion::new(2, 0),
                            "evidence" => expected.kernel_acceptance.evidence_schema_version = SchemaVersion::new(1, 0),
                            _ => {}
                        }
                        let CanonicalJson::Object(lower) = builtin_proof_witness_ref_json(&expected).unwrap() else { unreachable!() };
                        let mut value = fields.clone();
                        for key in ["obligation_fingerprint", "kernel_acceptance"] { value.insert(key.into(), lower[key].clone()); }
                        if mutation == "wire" { value.insert("payload_bytes_hex".into(), CanonicalJson::string("00")); }
                        let value = CanonicalJson::Object(value);
                        let received = transport_value(&published_path, &value);
                        expected.witness_artifact_hash.digest = received.artifact_hash.unwrap();
                        assert_eq!(received.value, value);
                        assert_eq!(read_builtin_proof_witness_ref(&builtin_proof_witness_ref_json(&expected).unwrap(),
                            ProofWitnessReadOptions::default()).unwrap(), expected);
                        if mutation == "wire" {
                            assert_ne!(checked.2, [0]);
                            assert_eq!(recover(&received, &expected).unwrap(), [0]);
                            let supplied = ProofWitnessDraft::new(original.0.obligation_id(), original.0.obligation_anchor().clone(),
                                fingerprint.clone(), &actual.0, trusted.0.clone(), schema.clone(), vec![0],
                                &witness_path, provenance.clone()).unwrap();
                            assert_eq!(supplied.stage_source_unary_caller_ensures_e1_typing_file(&received, &expected).unwrap()
                                .artifact_reference_candidate(), Some(&expected));
                            assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                            assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                            assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&received, &expected).unwrap_err(), staging_mismatch);
                            assert_eq!(actual.2.payload_bytes(), checked.2);
                            assert!(actual.1.requires_cache_miss());
                            assert!(!actual.0.reuse_metadata().cache_reuse_predicate_complete());
                            assert_eq!(actual.0.accepted_witness_obligation_id(), None);
                            assert_eq!(actual.0.artifact_publication().gap(), Some(mizar_proof::status::ArtifactPublicationGap::DischargedBuiltinWitnessUnsupported));
                        } else {
                            let error = recover(&received, &expected).unwrap_err();
                            assert_eq!(error, format!("{prefix} reference mismatch"));
                            assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), error);
                            assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), error);
                            assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&received, &expected).unwrap_err(), error);
                        }
                    }
                    for mutation in 0..11 {
                        let mut expected = expected_ref.clone();
                        let acceptance = &mut expected.kernel_acceptance;
                        match mutation {
                            0 => expected.obligation_id.push_str("-transported"),
                            1 => expected.obligation_fingerprint.digest = foreign_hash,
                            2 => acceptance.kernel_profile_fingerprint.digest = foreign_hash,
                            3 => acceptance.verifier_policy_fingerprint.digest = foreign_hash,
                            4 => acceptance.checker_schema_version = SchemaVersion::new(2, 0),
                            5 => acceptance.target_binding_hash.digest = foreign_hash,
                            6 => acceptance.formula_evidence_hash.digest = foreign_hash,
                            7 => acceptance.substitution_evidence_hash.digest = foreign_hash,
                            8 => acceptance.provenance_hash.digest = foreign_hash,
                            9 => acceptance.accepted_result_hash.digest = foreign_hash,
                            10 => acceptance.formula_context_hash = Some(expected.obligation_fingerprint.clone()),
                            _ => unreachable!(),
                        }
                        let CanonicalJson::Object(lower) = builtin_proof_witness_ref_json(&expected).unwrap() else { unreachable!() };
                        let mut value = fields.clone();
                        for key in ["obligation_id", "obligation_fingerprint", "kernel_acceptance"] { value.insert(key.into(), lower[key].clone()); }
                        let received = transport_value(&published_path, &CanonicalJson::Object(value));
                        expected.witness_artifact_hash.digest = received.artifact_hash.unwrap();
                        assert_eq!(recover(&received, &expected).unwrap(), checked.2);
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                        assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                        assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&received, &expected).unwrap_err(), staging_mismatch, "association mutation {mutation}");
                    }
                }
                if index == 0 {
                    // Supplied snapshot and dependency metadata confer no currentness authority.
                    for dependencies_only in [false, true] {
                        let dependencies = if dependencies_only {
                            vec![DependencyArtifactRef::new("caller-recorded/dependency", hash_text("unverified"))]
                        } else { vec![] };
                        let variant_registry = SnapshotRegistry::new();
                        let (other, other_lease, _) = variant_registry.load_snapshot(ids.next_request_id().unwrap(), (
                            snapshot.workspace_root.clone(), dependencies, snapshot.lockfile_hash,
                            ToolchainInfo::new(if dependencies_only { "caller-recorded-e1-typing-draft" } else { "variant-toolchain" }),
                            snapshot.verifier_config_hash,
                        ), vec![(DiskSourceLoader::new(&root), input.clone())]).unwrap();
                        assert_ne!(other.id, snapshot.id);
                        assert_eq!(other.source_versions, snapshot.source_versions);
                        let supplied = other.clone();
                        let changed = produce(&source, &typed, symbols, &core, &request,
                            &current_policy, &other, &witness_path).unwrap();
                        assert_eq!((&changed.0, &changed.1, changed.2.payload_bytes(), changed.2.kernel_acceptance(), changed.2.payload_hash_value()),
                            (&actual.0, &actual.1, actual.2.payload_bytes(), actual.2.kernel_acceptance(), actual.2.payload_hash_value()));
                        assert_eq!(changed.2.source_unary_caller_ensures_e1_typing_file_value().unwrap(), file);
                        assert_eq!(recover(&read, &expected_ref).unwrap(), checked.2);
                        let changed_staged = changed.2.clone().stage_source_unary_caller_ensures_e1_typing_file(&read, &expected_ref).unwrap();
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &other, &read, &expected_ref).unwrap(), changed_staged);
                        assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                            &other, &read, &expected_ref).unwrap(),
                            (consumed.0.clone(), changed.1.clone(), changed_staged.clone()));
                        assert_eq!(changed_staged.provenance(), changed.2.provenance());
                        assert_eq!(changed_staged.artifact_reference_candidate(), Some(&expected_ref));
                        assert_eq!(publish_ref(&changed_staged, &token), Err(ProofWitnessStoreError::StaleBuildSnapshot));
                        let variant_token = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                            &commit, &committed_root, &module, other.id.fingerprint()).unwrap();
                        assert_eq!(publish_ref(&staged, &variant_token), Err(ProofWitnessStoreError::StaleBuildSnapshot));
                        assert_eq!(publish_ref(&changed_staged, &variant_token).unwrap().provenance(), changed.2.provenance());
                        let p = changed.2.provenance();
                        assert_ne!(p.build_snapshot_fingerprint(), provenance.build_snapshot_fingerprint());
                        assert_eq!(p.build_snapshot_fingerprint(), other.id.fingerprint());
                        assert_eq!(p.dependency_artifact_fingerprint(), other.dependency_artifact_fingerprint());
                        assert_eq!(p.dependency_artifact_fingerprint() != provenance.dependency_artifact_fingerprint(), dependencies_only);
                        assert!(changed.1.requires_cache_miss());
                        assert!(!changed.0.reuse_metadata().cache_reuse_predicate_complete());
                        assert_eq!(changed.0.artifact_publication(), actual.0.artifact_publication());
                        assert_eq!(other, supplied);
                        variant_registry.release_lease(other.id, other_lease.lease_id).unwrap();
                    }
                }
                assert_eq!((actual, checked, legacy), prior);
                let restored = transport_value(&published_path, &file);
                assert_eq!(restored, reader_before.0);
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &restored, &expected_ref).unwrap(), staged);
                assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &restored, &expected_ref).unwrap(), consumed);
                assert_eq!((&read, &expected_ref), (&reader_before.0, &reader_before.1));
            }
            for rejected in [denied.clone(),
                policy.clone().with_kernel_evidence_formats([KernelEvidenceFormat::FormulaSubstitution]),
                policy.clone().with_checker_schema_version(policy.checker_schema_version() - 1),
                policy.clone().with_checker_schema_version(policy.checker_schema_version() + 1)] {
                let supplied = rejected.clone();
                let upstream = produce_ensures_typing_metadata(&source, &typed, symbols, &core, &request, &rejected).unwrap_err();
                for witness_path in ["proof-witnesses/caller/checked.bin", "invalid"] {
                    assert_eq!(produce(&source, &typed, symbols, &core, &request,
                        &rejected, &snapshot, witness_path).unwrap_err(), upstream);
                    let (_, read, expected) = first_association.as_ref().unwrap();
                    let mut malformed = read.clone();
                    malformed.path = PublishedArtifactPath::new(witness_path).unwrap();
                    malformed.value = CanonicalJson::null();
                    assert_eq!(consume(&source, &typed, symbols, &core, &request, &rejected,
                        &snapshot, &malformed, expected).unwrap_err(), upstream);
                    assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &rejected,
                        &snapshot, &malformed, expected).unwrap_err(), upstream);
                }
                assert_eq!(rejected, supplied);
            }
            assert_eq!(produce(&source, &typed, symbols, &core, &request, &policy, &snapshot, "invalid").unwrap_err(),
                ProofWitnessStoreError::InvalidWitnessPath { reason: "path must start with proof-witnesses/".into() }.to_string());
            let (_, read, expected) = first_association.as_ref().unwrap();
            let mut malformed = read.clone();
            malformed.path = PublishedArtifactPath::new("invalid").unwrap();
            malformed.value = CanonicalJson::null();
            assert_eq!(consume(&source, &typed, symbols, &core, &request, &policy,
                &snapshot, &malformed, expected).unwrap_err(), produce(&source, &typed, symbols, &core,
                    &request, &policy, &snapshot, "invalid").unwrap_err());
            assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &policy,
                &snapshot, &malformed, expected).unwrap_err(), produce(&source, &typed, symbols, &core,
                    &request, &policy, &snapshot, "invalid").unwrap_err());
            if index == 0 {
                genuine_inputs = Some((typed.clone(), core.clone(), request.clone()));
                let mut bad_request = request.clone();
                bad_request.application = request.actual;
                let empty_symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
                let mut parts = mizar_core::core_ir::CoreIrParts {
                    source_id: core.source_id(), module_id: core.module_id().clone(), items: core.items().clone(),
                    terms: core.terms().clone(), formulas: core.formulas().clone(), definitions: core.definitions().clone(),
                    proofs: core.proofs().clone(), proof_nodes: core.proof_nodes().clone(), algorithms: core.algorithms().clone(),
                    algorithm_statements: core.algorithm_statements().clone(), generated: core.generated().clone(),
                    obligation_seeds: core.obligation_seeds().clone(), source_map: core.source_map().clone(), diagnostics: core.diagnostics().clone(),
                };
                parts.algorithms.get_mut(request.caller).unwrap().declared_terminating = true;
                let bad_core = mizar_core::core_ir::CoreIr::try_new(parts).unwrap();
                let mut nodes: Vec<_> = typed.nodes().iter().map(|(_, node)| node.clone()).collect();
                let application = check_source_unary_child_call(&source, symbols, &typed).unwrap().application();
                nodes[application.index()].kind = TypedNodeKind::new("ForgedApplication");
                let forged = TypedAst::try_new(TypedAstParts {
                    source_id: typed.source_id(), module_id: typed.module_id().clone(), resolved_root: typed.resolved_root(),
                    source_context: None, source_type: None, source_attribute: None,
                    nodes: TypedArena::try_new(typed.nodes().root(), nodes).unwrap(),
                    contexts: Default::default(), types: Default::default(), facts: Default::default(),
                    coercions: Default::default(), initial_obligations: Default::default(), diagnostics: Default::default(),
                }).unwrap();
                for (current_typed, current_core, current_request, current_symbols) in [(&typed, &core, &bad_request, symbols),
                    (&typed, &bad_core, &request, symbols), (&typed, &core, &request, &empty_symbols),
                    (&forged, &core, &request, symbols)] {
                    let upstream = canonical_ensures_typing(&source, current_typed, current_symbols, current_core, current_request).unwrap_err();
                    for current_policy in [&policy, &denied] {
                        for witness_path in ["proof-witnesses/caller/checked.bin", "invalid"] {
                            assert_eq!(produce(&source, current_typed, current_symbols, current_core, current_request,
                                current_policy, &snapshot, witness_path).unwrap_err(), upstream);
                            let (_, read, expected) = first_association.as_ref().unwrap();
                            let mut malformed = read.clone();
                            malformed.path = PublishedArtifactPath::new(witness_path).unwrap();
                            malformed.value = CanonicalJson::null();
                            assert_eq!(consume(&source, current_typed, current_symbols, current_core,
                                current_request, current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream);
                            assert_eq!(consume_status(&source, current_typed, current_symbols, current_core,
                                current_request, current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream);
                        }
                    }
                }
            }
        }
        assert_eq!((source, typed, symbols.clone(), core, request, snapshot.clone(), policy.clone(), denied.clone(), input, unit, ast.snapshot_text()), before);
        registry.release_lease(snapshot.id, lease.lease_id).unwrap();
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unary_caller_ensures_e4_witness_draft_retains_native_capture() {
    use std::fs;
    use mizar_artifact::{proof_witness::{EvidenceKind, ProofStatus, ProofWitnessRef, ProofWitnessReadOptions,
            builtin_proof_witness_ref_json, read_builtin_proof_witness_ref},
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalJson, SchemaVersion, artifact_hash_domain, canonical_json_bytes,
            MinorVersionPolicy, SchemaVersionSupport, PublishedArtifactPath, PublishedArtifactReadOptions, read_published_artifact, write_published_artifact}};
    use mizar_checker::{type_checker::check_source_unary_child_call,
        typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNode, TypedNodeId, TypedNodeKind}};
    use mizar_frontend::{orchestration::Frontend, parsing::MizarParserSeam,
        source::{FrontendSourceLoader, source_unit_from_loaded}};
    use mizar_proof::{policy::{KernelEvidenceOrigin, KernelPolicyInput, VerifierPolicy},
        status::{SourceUnaryCallerE4Association, produce_source_unary_caller_ensures_e4_witness_draft as produce,
            consume_source_unary_caller_ensures_e4_witness_file as consume,
            consume_source_unary_caller_ensures_e4_witness_file_status as consume_status},
        witness_store::{ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance, ProofWitnessStoreError,
            read_source_unary_caller_ensures_e4_witness_file as recover}};
    use mizar_resolve::{declarations::DeclarationShellCollector, env::{NamespacePath, SymbolEnv, SymbolEnvIndexes},
        resolved_ast::{ModuleId, SurfaceResolvedArena}, symbols::SignatureProjectionExtractor};
    use mizar_session::{DependencyArtifactRef, DiskSourceLoader, Edition, InMemorySessionIdAllocator,
        ModulePath, PackageId, SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput,
        ToolchainInfo, WorkspaceRoot, hash_text, lower_hex};
    let temporary = std::process::Command::new("mktemp").arg("-d").output().unwrap();
    assert!(temporary.status.success());
    let root = std::path::PathBuf::from(String::from_utf8(temporary.stdout).unwrap().trim());
    let path = root.join("src/caller.miz");
    fs::create_dir(root.join("src")).unwrap();
    let base = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object ensures result = b do return child(b); end; end;";
    let registry = SnapshotRegistry::new();
    let ids = InMemorySessionIdAllocator::new();
    let policy = VerifierPolicy::default();
    let denied = policy.clone().with_kernel_evidence_formats([]);
    let mut first_association = None::<(ProofWitnessDraft, mizar_artifact::store::PublishedArtifactRead, ProofWitnessRef)>;
    let mut genuine_inputs: Option<(mizar_checker::typed_ast::TypedAst, mizar_core::core_ir::CoreIr,
        mizar_core::elaborator::SourceUnaryChildCallRequest)> = None;
    for (index, text) in [base.to_owned(),
        base.replace("child", "descendant").replace("caller", "parent").replace("let b be", "let renamed be").replace("(b)", "(renamed)").replace("result = b", "result = renamed"),
        format!(":: native capture trivia\n{base}\n"),
        base.replace("algorithm", "terminating algorithm"),
        base.replace("result = b", "b = result"),
        base.replace(" ensures result = b", ""),
        base.replace("ensures result = b", "ensures result = b ensures result = b"),
        base.replace("return child(b)", "return b"),
    ].into_iter().enumerate() {
        fs::write(&path, &text).unwrap();
        let input = SourceInput {
            package_id: PackageId::new("native-e4-draft"), module_path: ModulePath::new("caller"),
            normalized_path: mizar_session::normalize_path(&root, &path).unwrap(),
            edition: Edition::new("2026"), origin: SourceOriginInput::Disk { path: path.clone() },
        };
        let (snapshot, lease, loaded) = registry.load_snapshot(ids.next_request_id().unwrap(), (
            WorkspaceRoot::new(root.to_str().unwrap()), vec![], hash_text(include_str!("../../../../../Cargo.lock")),
            ToolchainInfo::new("caller-recorded-e4-draft"), policy.policy_fingerprint().hash(),
        ), vec![(DiskSourceLoader::new(&root), input.clone())]).unwrap();
        assert_eq!(lease.snapshot, snapshot.id);
        assert_eq!(registry.get(snapshot.id), Some(snapshot.clone()));
        let [(loaded, received)] = <[_; 1]>::try_from(loaded).ok().unwrap();
        assert_eq!(received, input);
        assert_eq!(snapshot.source_versions[0].source_id, loaded.source_id);
        assert_eq!(snapshot.source_versions[0].source_hash, hash_text(&text));
        let unit = source_unit_from_loaded(loaded, path.clone());
        let frontend = Frontend::new(FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
            super::super::ParseOnlyImportProvider, MizarParserSeam).run_loaded(unit.clone()).unwrap();
        assert_eq!(frontend.source, unit);
        assert_eq!(frontend.diagnostics.len(), usize::from(index == 6), "source {index}: {:?}", frontend.diagnostics);
        let ast = frontend.ast.as_ref().unwrap();
        let module = ModuleId::new(input.package_id.clone(), input.module_path.clone());
        let shells = DeclarationShellCollector::new(ast, &module).collect();
        let collected = SignatureProjectionExtractor::new(ast, &shells,
            NamespacePath::new(module.path().as_str())).collect(&module);
        assert!(collected.diagnostics().is_empty());
        let symbols = collected.env();
        let source = SurfaceResolvedArena::lower(ast, &module).unwrap();
        assert_eq!(source.source_id(), snapshot.source_versions[0].source_id);
        let nodes = TypedArena::try_new(Some(TypedNodeId::new(source.arena().root().index())),
            source.arena().iter().map(|(id, node)| {
                TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                    .with_resolved_node(id).with_children(node.children().iter()
                        .map(|child| TypedNodeId::new(child.index())).collect())
            }).collect()).unwrap();
        let received = super::super::source_registration_receiver(&source, nodes);
        let typed = if index == 6 {
            assert_eq!(received.unwrap_err(), "typed AST source statement handoff is inconsistent");
            let (typed, _, _) = genuine_inputs.as_ref().unwrap();
            typed.clone()
        } else { received.unwrap() };
        let lowered = check_source_unary_child_call(&source, symbols, &typed)
            .and_then(|check| mizar_core::elaborator::lower_source_unary_child_call(&check));
        if index >= 6 { assert!(lowered.is_err(), "source {index}"); }
        let (core, request) = if index >= 4 {
            lowered.unwrap_or_else(|_| {
                let (_, core, request) = genuine_inputs.as_ref().unwrap();
                (core.clone(), request.clone())
            })
        } else { lowered.unwrap_or_else(|error| panic!("source {index}: {error}")) };
        let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone(),
            snapshot.clone(), policy.clone(), denied.clone(), input.clone(), unit.clone(), ast.snapshot_text());
        if index >= 4 {
            let upstream = canonical_ensures_e4(&source, &typed, symbols, &core, &request).unwrap_err();
            for current_policy in [&policy, &denied] {
                for witness_path in ["proof-witnesses/caller/checked.bin", "invalid"] {
                    assert_eq!(produce(&source, &typed, symbols, &core, &request,
                        current_policy, &snapshot, witness_path).unwrap_err(), upstream, "source {index}");
                    let (_, read, expected) = first_association.as_ref().unwrap();
                    let mut malformed = read.clone();
                    malformed.path = PublishedArtifactPath::new(witness_path).unwrap();
                    malformed.value = CanonicalJson::null();
                    assert_eq!(consume(&source, &typed, symbols, &core, &request,
                        current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream, "source {index}");
                    assert_eq!(consume_status(&source, &typed, symbols, &core, &request,
                        current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream, "source {index}");
                }
            }
        } else {
            let original = SourceUnaryCallerE4Association::from_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().unwrap();
            assert_eq!(original.1, canonical_ensures_e4(&source, &typed, symbols, &core, &request).unwrap().3);
            for current_policy in [policy.clone(), VerifierPolicy::release().with_require_kernel_certificates(true),
                VerifierPolicy::development(), policy.clone().with_profile_id("native-e4-draft-variant")] {
                let legacy = project_ensures_e4(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                let checked = produce_ensures_e4(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                let metadata = checked.3.as_ref().unwrap();
                let trusted = produce_ensures_e4_trusted(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                assert_eq!(trusted.1, checked.2);
                let target = checked.0.target_vc_fingerprint().sort_bytes();
                let candidate_id = CandidateSourceId::new(format!("source-unary-caller-ensures-e4-v1:{}", lower_hex(&target))).unwrap();
                let kernel_input = KernelPolicyInput::from_kernel_result(&checked.0, KernelEvidenceOrigin::BuiltinDischarge);
                let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id.clone(), &kernel_input).unwrap();
                let selection = select_winner(&ProofEvidenceSet::new(target, None, current_policy.clone()).with_candidates([candidate]));
                let mut merged = merge_artifact_proof_selections([], [VcProofSelection::new(original.1.vc(), selection)]).unwrap();
                assert_eq!(merged.len(), 1);
                let expected_projection = project_status(ProofStatusProjectionInput::new(
                    merged.remove(0), current_policy.clone(), original.0.clone())).unwrap();
                assert_eq!(legacy, (expected_projection.clone(), original.1.clone()));
                let fingerprint = ArtifactHashRef::new(ArtifactHashClass::Interface,
                    "mizar-proof/source-unary-caller-ensures-e4-original-obligation", SchemaVersion::new(1, 0),
                    original.0.obligation_fingerprint());
                let provenance = ProofWitnessProvenance::new(snapshot.id.fingerprint(),
                    "mizar-proof/source-unary-caller-ensures-e4-witness-draft/v1", candidate_id,
                    KernelEvidenceOrigin::BuiltinDischarge, original.0.vc_fingerprint(),
                    original.1.fingerprint().hash(), snapshot.dependency_artifact_fingerprint(),
                    current_policy.policy_fingerprint().hash(), metadata.checker_schema_version,
                    metadata.evidence_schema_version).unwrap().with_accepted_result_hash(metadata.accepted_result_hash.digest);
                let schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
                    "mizar-proof/source-unary-caller-ensures-e4-checked-wire", metadata.evidence_schema_version, true).unwrap();
                let witness_path = format!("proof-witnesses/caller-{index}/checked.bin");
                let expected_draft = ProofWitnessDraft::new(original.0.obligation_id(), original.0.obligation_anchor().clone(),
                    fingerprint.clone(), &expected_projection, trusted.0.clone(), schema.clone(), checked.2.clone(),
                    &witness_path, provenance.clone()).unwrap();
                let actual = produce(&source, &typed, symbols, &core, &request, &current_policy, &snapshot, &witness_path).unwrap();
                assert_eq!(actual, (expected_projection, original.1.clone(), expected_draft));
                assert_eq!(actual.2.payload_bytes(), checked.2);
                assert_eq!(actual.2.kernel_acceptance(), metadata);
                assert_eq!(actual.2.provenance(), &provenance);
                assert_eq!(actual.2.payload_schema(), &schema);
                assert_eq!(actual.2.obligation_fingerprint(), &fingerprint);
                assert_eq!(actual.2.witness_path(), witness_path);
                assert_eq!(actual.2.payload_hash_value(), CanonicalJson::object([
                    ("hash_domain", CanonicalJson::string("mizar-proof/witness-payload/v1")),
                    ("obligation_fingerprint", CanonicalJson::string(fingerprint.to_artifact_hash_string())),
                    ("payload_bytes_hex", CanonicalJson::string(lower_hex(&checked.2))),
                    ("payload_schema_family", CanonicalJson::string(schema.family())),
                    ("payload_schema_version", CanonicalJson::string(schema.version().to_string())),
                    ("selected_evidence_hash", CanonicalJson::string(lower_hex(metadata.accepted_result_hash.digest.as_bytes()))),
                    ("verifier_policy_fingerprint", CanonicalJson::string(lower_hex(current_policy.policy_fingerprint().hash().as_bytes()))),
                ]).unwrap());
                assert_eq!(actual.1.status(), &mizar_vc::vc_ir::VcStatus::Open);
                assert_eq!(actual.1.completeness(), mizar_vc::dependency_slice::DependencySliceCompleteness::IncompleteUncacheable);
                assert!(actual.1.requires_cache_miss());
                assert!(!actual.0.reuse_metadata().cache_reuse_predicate_complete());
                assert_eq!(actual.0.artifact_publication().gap(), Some(mizar_proof::status::ArtifactPublicationGap::DischargedBuiltinWitnessUnsupported));
                assert_eq!(actual.0.accepted_witness_obligation_id(), None);
                assert_eq!(actual.0.trusted_used_axioms(), None);
                assert_eq!(actual.2.provenance().trusted_used_axioms_ref(), None);
                assert_eq!(actual.2.provenance().advisory_backend_ref(), None);
                assert_eq!(actual.2.source_theorem_file_value().unwrap_err(), "unsupported source theorem draft FILE profile");
                assert!(!root.join(&witness_path).exists());
                assert_eq!(produce(&source, &typed, symbols, &core, &request, &current_policy, &snapshot, &witness_path).unwrap(), actual);
                assert_eq!(produce_ensures_e4(&source, &typed, symbols, &core, &request, &current_policy).unwrap(), checked);
                assert_eq!(project_ensures_e4(&source, &typed, symbols, &core, &request, &current_policy).unwrap(), legacy);
                let draft_before = actual.2.clone();
                let file = actual.2.source_unary_caller_ensures_e4_file_value().unwrap();
                let wire_hex = checked.2.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
                let expected_metadata = CanonicalJson::object([
                    ("accepted_result_hash", CanonicalJson::string(metadata.accepted_result_hash.to_artifact_hash_string())),
                    ("checker_schema_version", CanonicalJson::string(metadata.checker_schema_version.to_string())),
                    ("evidence_schema_version", CanonicalJson::string(metadata.evidence_schema_version.to_string())),
                    ("formula_context_hash", metadata.formula_context_hash.as_ref().map_or_else(CanonicalJson::null,
                        |hash| CanonicalJson::string(hash.to_artifact_hash_string()))),
                    ("formula_evidence_hash", CanonicalJson::string(metadata.formula_evidence_hash.to_artifact_hash_string())),
                    ("kernel_profile_fingerprint", CanonicalJson::string(metadata.kernel_profile_fingerprint.to_artifact_hash_string())),
                    ("provenance_hash", CanonicalJson::string(metadata.provenance_hash.to_artifact_hash_string())),
                    ("substitution_evidence_hash", CanonicalJson::string(metadata.substitution_evidence_hash.to_artifact_hash_string())),
                    ("target_binding_hash", CanonicalJson::string(metadata.target_binding_hash.to_artifact_hash_string())),
                    ("verifier_policy_fingerprint", CanonicalJson::string(metadata.verifier_policy_fingerprint.to_artifact_hash_string())),
                ]).unwrap();
                let expected_file = CanonicalJson::object([
                    ("kernel_acceptance", expected_metadata.clone()),
                    ("obligation_fingerprint", CanonicalJson::string(fingerprint.to_artifact_hash_string())),
                    ("obligation_id", CanonicalJson::string(original.0.obligation_id())),
                    ("payload_bytes_hex", CanonicalJson::string(&wire_hex)),
                    ("payload_schema_family", CanonicalJson::string("mizar-proof/source-unary-caller-ensures-e4-checked-wire")),
                    ("payload_schema_version", CanonicalJson::string("2.0")),
                    ("schema_family", CanonicalJson::string("mizar-proof/source-unary-caller-ensures-e4-witness-file")),
                    ("schema_version", CanonicalJson::string("1.0")),
                ]).unwrap();
                assert_eq!(file, expected_file);
                let context_json = metadata.formula_context_hash.as_ref().map_or_else(|| "null".to_owned(),
                    |hash| format!("\"{}\"", hash.to_artifact_hash_string()));
                let expected_bytes = format!(concat!(
                    "{{\"kernel_acceptance\":{{\"accepted_result_hash\":\"{}\",\"checker_schema_version\":\"{}\",",
                    "\"evidence_schema_version\":\"{}\",\"formula_context_hash\":{},\"formula_evidence_hash\":\"{}\",",
                    "\"kernel_profile_fingerprint\":\"{}\",\"provenance_hash\":\"{}\",\"substitution_evidence_hash\":\"{}\",",
                    "\"target_binding_hash\":\"{}\",\"verifier_policy_fingerprint\":\"{}\"}},",
                    "\"obligation_fingerprint\":\"{}\",\"obligation_id\":\"{}\",\"payload_bytes_hex\":\"{}\",",
                    "\"payload_schema_family\":\"mizar-proof/source-unary-caller-ensures-e4-checked-wire\",",
                    "\"payload_schema_version\":\"2.0\",\"schema_family\":\"mizar-proof/source-unary-caller-ensures-e4-witness-file\",",
                    "\"schema_version\":\"1.0\"}}\n"),
                    metadata.accepted_result_hash.to_artifact_hash_string(), metadata.checker_schema_version,
                    metadata.evidence_schema_version, context_json, metadata.formula_evidence_hash.to_artifact_hash_string(),
                    metadata.kernel_profile_fingerprint.to_artifact_hash_string(), metadata.provenance_hash.to_artifact_hash_string(),
                    metadata.substitution_evidence_hash.to_artifact_hash_string(), metadata.target_binding_hash.to_artifact_hash_string(),
                    metadata.verifier_policy_fingerprint.to_artifact_hash_string(), fingerprint.to_artifact_hash_string(),
                    original.0.obligation_id(), wire_hex).into_bytes();
                assert_eq!(canonical_json_bytes(&file), expected_bytes);
                let transport = root.join("unpublished-caller-files");
                let published_path = PublishedArtifactPath::new(&witness_path).unwrap();
                let domain = artifact_hash_domain("mizar-proof/source-unary-caller-ensures-e4-witness-file", SchemaVersion::new(1, 0));
                let written = write_published_artifact(&transport, &published_path, &file, &domain, &[]).unwrap();
                assert_eq!(written.artifact_hash, domain.hash(&expected_file, &[]));
                assert_eq!(fs::read(transport.join(&witness_path)).unwrap(), expected_bytes);
                assert_eq!(expected_bytes.last(), Some(&b'\n'));
                let read = read_published_artifact(&transport, &published_path, PublishedArtifactReadOptions {
                    artifact_hash_domain: Some(&domain), hash_excluded_paths: &[], expected_artifact_hash: Some(written.artifact_hash),
                }).unwrap();
                assert_eq!(read, mizar_artifact::store::PublishedArtifactRead {
                    path: published_path.clone(), value: expected_file, artifact_hash: Some(written.artifact_hash),
                });
                let expected_ref = ProofWitnessRef {
                    schema_version: SchemaVersion::new(3, 0), obligation_id: original.0.obligation_id().into(),
                    obligation_fingerprint: fingerprint.clone(), proof_status: ProofStatus::DischargedBuiltin,
                    evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence, witness_path: witness_path.clone(),
                    witness_artifact_hash: ArtifactHashRef::new(ArtifactHashClass::Artifact,
                        "mizar-proof/source-unary-caller-ensures-e4-witness-file", SchemaVersion::new(1, 0), written.artifact_hash),
                    kernel_acceptance: metadata.clone(),
                };
                let reference_json = CanonicalJson::object([
                    ("schema_version", CanonicalJson::string("3.0")),
                    ("obligation_id", CanonicalJson::string(original.0.obligation_id())),
                    ("obligation_fingerprint", CanonicalJson::string(fingerprint.to_artifact_hash_string())),
                    ("proof_status", CanonicalJson::string("discharged_builtin")),
                    ("evidence_kind", CanonicalJson::string("formula_substitution_kernel_evidence")),
                    ("witness_path", CanonicalJson::string(&witness_path)),
                    ("witness_artifact_hash", CanonicalJson::string(expected_ref.witness_artifact_hash.to_artifact_hash_string())),
                    ("kernel_acceptance", expected_metadata),
                ]).unwrap();
                assert_eq!(builtin_proof_witness_ref_json(&expected_ref).unwrap(), reference_json);
                assert_eq!(read_builtin_proof_witness_ref(&reference_json, ProofWitnessReadOptions {
                    artifact_path: Some(read.path.as_str()), expected_witness_artifact_hash: Some(&expected_ref.witness_artifact_hash),
                }).unwrap(), expected_ref);
                let reader_before = (read.clone(), expected_ref.clone());
                let transport_value = |path: &PublishedArtifactPath, value: &CanonicalJson| {
                    write_published_artifact(&transport, path, value, &domain, &[]).unwrap();
                    read_published_artifact(&transport, path, PublishedArtifactReadOptions {
                        artifact_hash_domain: Some(&domain), ..Default::default()
                    }).unwrap()
                };
                let prior_products = (actual.clone(), checked.clone(), legacy.clone());
                assert_eq!(recover(&read, &expected_ref).unwrap(), checked.2);
                let staged = actual.2.clone().stage_source_unary_caller_ensures_e4_file(&read, &expected_ref).unwrap();
                let consumed = consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap();
                assert_eq!(consumed.1, actual.1);
                assert_eq!(consumed.2, staged);
                assert_eq!(consumed.0.artifact_publication(), mizar_proof::status::ArtifactStatusPublication::Publishable(
                    mizar_proof::status::CurrentArtifactObligationStatus::Accepted));
                assert_eq!(consumed.0.accepted_witness_obligation_id(), Some(original.0.obligation_id()));
                assert_eq!((consumed.0.vc(), consumed.0.obligation_id(), consumed.0.selected_class(),
                    consumed.0.projected_status(), consumed.0.trusted_used_axioms(), consumed.0.diagnostic_refs(),
                    consumed.0.explanation_ref(), consumed.0.reuse_metadata()),
                    (actual.0.vc(), actual.0.obligation_id(), actual.0.selected_class(),
                    actual.0.projected_status(), actual.0.trusted_used_axioms(), actual.0.diagnostic_refs(),
                    actual.0.explanation_ref(), actual.0.reuse_metadata()));
                assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), consumed);
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), staged);
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), staged);
                let generic = mizar_proof::witness_store::stage(actual.2.clone()).unwrap();
                assert_eq!((staged.obligation_id(), staged.obligation_anchor(), staged.obligation_fingerprint(),
                    staged.selected_class(), staged.selected_evidence_hash(), staged.witness_path(), staged.provenance()),
                    (generic.obligation_id(), generic.obligation_anchor(), generic.obligation_fingerprint(),
                    generic.selected_class(), generic.selected_evidence_hash(), generic.witness_path(), generic.provenance()));
                assert_eq!(staged.payload_schema(), &ProofWitnessPayloadSchema::with_canonical_bytes_required(
                    "mizar-proof/source-unary-caller-ensures-e4-witness-file", SchemaVersion::new(1, 0), true).unwrap());
                assert_eq!(staged.staged_payload_hash(), &expected_ref.witness_artifact_hash);
                assert_eq!(staged.artifact_reference_candidate(), Some(&expected_ref));
                assert_eq!(generic.artifact_reference_candidate(), None);
                assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e4_file(&read, &expected_ref).unwrap(), staged);
                let staging_mismatch = "source unary caller ensures E4 witness file staging mismatch";
                if (index == 0 && current_policy == VerifierPolicy::development()) || (index == 1 && current_policy == policy) {
                    let (first_draft, first_read, first_ref) = first_association.as_ref().unwrap();
                    assert_ne!(expected_ref, *first_ref);
                    let mut associated_ref = expected_ref.clone();
                    associated_ref.witness_path = first_ref.witness_path.clone();
                    let associated_read = transport_value(&first_read.path, &file);
                    assert_eq!(recover(&associated_read, &associated_ref).unwrap(), checked.2);
                    assert_eq!(first_draft.clone().stage_source_unary_caller_ensures_e4_file(&associated_read, &associated_ref).unwrap_err(), staging_mismatch);
                    assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                        &snapshot, first_read, first_ref).unwrap_err(), staging_mismatch);
                    assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                        &snapshot, first_read, first_ref).unwrap_err(), staging_mismatch);
                }
                if first_association.is_none() { first_association = Some((actual.2.clone(), read.clone(), expected_ref.clone())); }
                assert_eq!(recover(&read, &expected_ref).unwrap(), checked.2);
                assert_eq!((&read, &expected_ref), (&reader_before.0, &reader_before.1));
                let mut detached = file.clone();
                let CanonicalJson::Object(fields) = &mut detached else { panic!("caller FILE must be an object") };
                fields.insert("payload_bytes_hex".into(), CanonicalJson::string("00"));
                assert_ne!(detached, file);
                assert_eq!(actual.2.source_unary_caller_ensures_e4_file_value().unwrap(), file);
                let alternate = produce(&source, &typed, symbols, &core, &request, &current_policy, &snapshot,
                    "proof-witnesses/caller/alternate.json").unwrap();
                assert_eq!(alternate.2.source_unary_caller_ensures_e4_file_value().unwrap(), file);
                let alternate_path = PublishedArtifactPath::new(alternate.2.witness_path()).unwrap();
                write_published_artifact(&transport, &alternate_path, &file, &domain, &[]).unwrap();
                let alternate_read = read_published_artifact(&transport, &alternate_path, PublishedArtifactReadOptions {
                    artifact_hash_domain: Some(&domain), ..Default::default()
                }).unwrap();
                let mut alternate_ref = expected_ref.clone();
                alternate_ref.witness_path = alternate_path.as_str().into();
                assert_eq!(recover(&alternate_read, &alternate_ref).unwrap(), checked.2);
                let alternate_staged = alternate.2.clone().stage_source_unary_caller_ensures_e4_file(&alternate_read, &alternate_ref).unwrap();
                assert_eq!(alternate_staged.witness_path(), alternate_path.as_str());
                assert_eq!(alternate_staged.artifact_reference_candidate(), Some(&alternate_ref));
                assert_eq!(alternate_staged.provenance(), alternate.2.provenance());
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &alternate_read, &alternate_ref).unwrap(), alternate_staged);
                assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &alternate_read, &alternate_ref).unwrap(),
                    (consumed.0.clone(), alternate.1.clone(), alternate_staged.clone()));
                assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e4_file(&alternate_read, &alternate_ref).unwrap_err(), staging_mismatch);
                assert_eq!(mizar_proof::witness_store::stage(actual.2.clone()).unwrap().artifact_reference_candidate(), None);
                assert_eq!(actual.2, draft_before);
                use mizar_artifact::{
                    manifest::{ArtifactManifest, ManifestCommitOptions, ManifestProofWitnessEntry,
                        ManifestProvenance, ManifestTransaction, ModuleArtifactEntry, PackageIdentity},
                    module_summary::{ModuleSummaryIdentity, SourceRangeSummary},
                    verified_artifact::{BuildProvenance, ObligationMetadata, ObligationStatus,
                        VERIFIED_ARTIFACT_SCHEMA_FAMILY, VerifiedArtifact,
                        artifact_hash_excluded_paths, builtin_verified_artifact_json},
                };
                use mizar_proof::witness_store::{CommittedWitnessPublicationProof, publish_ref};
                let module = ModuleSummaryIdentity {
                    package_id: input.package_id.as_str().into(), package_version: None,
                    lockfile_identity: None, module_path: input.module_path.as_str().into(), language_edition: "2026".into(),
                };
                let reuse = actual.0.reuse_metadata();
                let interface = |family: &str, digest| ArtifactHashRef::new(ArtifactHashClass::Interface,
                    family, SchemaVersion::new(1, 0), digest);
                // This enclosing schema assembly names only the actual checked E4; raw projection remains unchanged.
                let mut artifact = VerifiedArtifact {
                    schema_version: SchemaVersion::new(2, 0), module: module.clone(), source_file: "src/caller.miz".into(),
                    source_hash: snapshot.source_versions[0].source_hash, verified_at: None,
                    interface_hash: original.0.vc_fingerprint(), implementation_hash: fingerprint.digest,
                    exports: vec![], expressions: vec![], statements: vec![], diagnostics: vec![],
                    obligations: vec![ObligationMetadata {
                        obligation_id: staged.obligation_id().into(),
                        obligation_anchor: Some(staged.obligation_anchor().as_str().into()), owner_origin_id: None,
                        source_range: SourceRangeSummary { start_byte: 0, end_byte: text.len() as u64 },
                        obligation_kind: "source_unary_caller_ensures_e4".into(), statement_summary: text.clone(),
                        obligation_fingerprint: fingerprint.clone(),
                        vc_fingerprint: interface("mizar-proof/source-unary-caller-ensures-e4-vc", reuse.vc_fingerprint()),
                        local_context_fingerprint: interface("mizar-proof/source-unary-caller-ensures-e4-context", reuse.local_context_fingerprint()),
                        dependency_slice_fingerprint: interface("mizar-proof/source-unary-caller-ensures-e4-dependency-slice", reuse.dependency_slice_fingerprint()),
                        verifier_policy_fingerprint: metadata.verifier_policy_fingerprint.clone(),
                        status: ObligationStatus::Accepted, accepted_witness_obligation_id: Some(staged.obligation_id().into()),
                        deterministic_discharge_hash: None, diagnostic_ref: None,
                    }],
                    proof_witnesses: vec![expected_ref.clone()],
                    provenance: BuildProvenance {
                        toolchain: snapshot.toolchain.identity().into(), language_edition: "2026".into(),
                        lockfile_hash: ArtifactHashRef::new(ArtifactHashClass::Artifact, "mizar-build/lockfile",
                            SchemaVersion::new(1, 0), snapshot.lockfile_hash),
                        verifier_config_hash: metadata.verifier_policy_fingerprint.clone(),
                        dependency_artifact_hashes: vec![], cache_key: None, captured_source: None,
                    },
                };
                let (interface_hash, implementation_hash) = artifact.refresh_hashes().unwrap();
                let main_path = PublishedArtifactPath::new("main.mizir.json").unwrap();
                let main_domain = artifact_hash_domain(VERIFIED_ARTIFACT_SCHEMA_FAMILY, SchemaVersion::new(2, 0));
                let main_json = builtin_verified_artifact_json(&artifact).unwrap();
                let committed_root = transport.join(format!("committed-{index}-{}", lower_hex(current_policy.policy_fingerprint().hash().as_bytes())));
                let main_write = write_published_artifact(&committed_root, &main_path, &main_json, &main_domain,
                    &artifact_hash_excluded_paths()).unwrap();
                let module_entry = ModuleArtifactEntry {
                    module: module.clone(), source_file: artifact.source_file.clone(), source_hash: artifact.source_hash,
                    artifact_file: main_path.as_str().into(),
                    artifact_hash: ArtifactHashRef::new(ArtifactHashClass::Artifact, VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        SchemaVersion::new(2, 0), main_write.artifact_hash),
                    interface_hash: ArtifactHashRef::new(ArtifactHashClass::Interface, VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        SchemaVersion::new(2, 0), interface_hash),
                    implementation_hash: ArtifactHashRef::new(ArtifactHashClass::Implementation, VERIFIED_ARTIFACT_SCHEMA_FAMILY,
                        SchemaVersion::new(2, 0), implementation_hash),
                    module_summary_file: None, module_summary_hash: None, module_summary_interface_hash: None,
                    registration_summary_file: None, registration_summary_hash: None, registration_interface_hash: None,
                    proof_witnesses: vec![ManifestProofWitnessEntry {
                        obligation_id: expected_ref.obligation_id.clone(), obligation_fingerprint: fingerprint.clone(),
                        witness_path: witness_path.clone(), witness_artifact_hash: expected_ref.witness_artifact_hash.clone(),
                    }], diagnostics_hash: None,
                };
                let manifest = ArtifactManifest {
                    schema_version: mizar_artifact::manifest::current_schema_version(),
                    package: PackageIdentity { package_id: module.package_id.clone(), package_version: None, lockfile_identity: None },
                    artifact_root: "caller-publication".into(), lockfile_hash: artifact.provenance.lockfile_hash.clone(),
                    toolchain: artifact.provenance.toolchain.clone(), language_edition: "2026".into(),
                    verifier_config_hash: artifact.provenance.verifier_config_hash.clone(), modules: vec![], development_artifacts: vec![],
                    provenance: ManifestProvenance { generated_by: "mizar-test".into(), manifest_policy: "caller-ensures-e4".into(),
                        transaction_format: "manifest-transaction-v1".into() },
                };
                write_published_artifact(&committed_root, &published_path, &file, &domain, &[]).unwrap();
                let mut transaction = ManifestTransaction::begin(&committed_root, manifest, None).unwrap();
                transaction.stage_module(module_entry.clone()).unwrap();
                let commit = transaction.commit(ManifestCommitOptions::default()).unwrap();
                let token = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                    &commit, &committed_root, &module, snapshot.id.fingerprint()).unwrap();
                let published = publish_ref(&staged, &token).unwrap();
                assert_eq!(published.reference(), &expected_ref);
                assert_eq!(published.provenance(), &provenance);
                assert_eq!(actual.0.accepted_witness_obligation_id(), None);
                assert_eq!(publish_ref(&staged, &token).unwrap(), published);
                assert_eq!(token.committed_main_artifact_hash(), &module_entry.artifact_hash);
                assert!(matches!(publish_ref(&generic, &token),
                    Err(ProofWitnessStoreError::UnsupportedWitnessPublication { .. })));
                if index == 0 && current_policy == policy {
                    for mutation in 0..3 {
                        let mut altered_entry = module_entry.clone();
                        match mutation {
                            0 => altered_entry.proof_witnesses.clear(),
                            1 => {
                                let mut extra = altered_entry.proof_witnesses[0].clone();
                                extra.obligation_id.push_str("-extra");
                                altered_entry.proof_witnesses.push(extra);
                            }
                            _ => altered_entry.proof_witnesses[0].witness_path = alternate_ref.witness_path.clone(),
                        }
                        let mut transaction = ManifestTransaction::begin(&committed_root, commit.manifest().clone(), None).unwrap();
                        transaction.stage_module(altered_entry).unwrap();
                        assert!(matches!(transaction.commit(ManifestCommitOptions::default()),
                            Err(mizar_artifact::manifest::ManifestError::WitnessCoverageMismatch { .. })), "manifest mutation {mutation}");
                    }
                    for path in [committed_root.join(&witness_path), committed_root.join(main_path.as_str())] {
                        let bytes = fs::read(&path).unwrap();
                        for replacement in [None, Some([bytes.as_slice(), b" "].concat())] {
                            if let Some(replacement) = replacement { fs::write(&path, replacement).unwrap(); }
                            else { fs::remove_file(&path).unwrap(); }
                            assert!(CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                                &commit, &committed_root, &module, snapshot.id.fingerprint()).is_err());
                            // A retained token records past validation and does not reread current files.
                            assert_eq!(publish_ref(&staged, &token).unwrap(), published);
                        }
                        fs::write(&path, bytes).unwrap();
                        assert!(CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                            &commit, &committed_root, &module, snapshot.id.fingerprint()).is_ok());
                    }
                    let stale = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                        &commit, &committed_root, &module, hash_text("stale caller snapshot")).unwrap();
                    assert_eq!(publish_ref(&staged, &stale), Err(ProofWitnessStoreError::StaleBuildSnapshot));
                    let alternate_root = committed_root.join("alternate-path");
                    write_published_artifact(&alternate_root, &alternate_path, &file, &domain, &[]).unwrap();
                    let mut alternate_artifact = artifact.clone();
                    alternate_artifact.proof_witnesses[0] = alternate_ref.clone();
                    let (alternate_interface, alternate_implementation) = alternate_artifact.refresh_hashes().unwrap();
                    let alternate_json = builtin_verified_artifact_json(&alternate_artifact).unwrap();
                    let alternate_write = write_published_artifact(&alternate_root, &main_path, &alternate_json,
                        &main_domain, &artifact_hash_excluded_paths()).unwrap();
                    let mut alternate_entry = module_entry.clone();
                    alternate_entry.artifact_hash.digest = alternate_write.artifact_hash;
                    alternate_entry.interface_hash.digest = alternate_interface;
                    alternate_entry.implementation_hash.digest = alternate_implementation;
                    let mut transaction = ManifestTransaction::begin(&alternate_root, commit.manifest().clone(), None).unwrap();
                    transaction.stage_module(alternate_entry.clone()).unwrap();
                    assert!(matches!(transaction.commit(ManifestCommitOptions::default()),
                        Err(mizar_artifact::manifest::ManifestError::WitnessCoverageMismatch { .. })));
                    alternate_entry.proof_witnesses[0].witness_path = alternate_ref.witness_path.clone();
                    let mut transaction = ManifestTransaction::begin(&alternate_root, commit.manifest().clone(), None).unwrap();
                    transaction.stage_module(alternate_entry).unwrap();
                    let alternate_commit = transaction.commit(ManifestCommitOptions::default()).unwrap();
                    let alternate_token = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                        &alternate_commit, &alternate_root, &module, snapshot.id.fingerprint()).unwrap();
                    let alternate_published = publish_ref(&alternate_staged, &alternate_token).unwrap();
                    assert_eq!(alternate_published.reference(), &alternate_ref);
                    assert_eq!(alternate_published.provenance(), alternate.2.provenance());
                    assert!(matches!(publish_ref(&alternate_staged, &token),
                        Err(ProofWitnessStoreError::MissingCommittedWitnessReference { .. })));
                    assert!(matches!(publish_ref(&staged, &alternate_token),
                        Err(ProofWitnessStoreError::MissingCommittedWitnessReference { .. })));
                    // Separate whole-Ref field mutations, including the arbitrary-wire recovery control.
                    let CanonicalJson::Object(fields) = &file else { unreachable!() };
                    let prefix = "source unary caller ensures E4 witness file";
                    let invalid = format!("invalid {prefix}");
                    let mut cases = vec![(CanonicalJson::null(), format!("{prefix} must be an object"))];
                    let mut incompatible = fields.clone();
                    incompatible.insert("schema_version".into(), CanonicalJson::string("1.1"));
                    incompatible.insert("payload_bytes_hex".into(), CanonicalJson::null());
                    incompatible.insert("kernel_acceptance".into(), CanonicalJson::null());
                    let support = SchemaVersionSupport::new("mizar-proof/source-unary-caller-ensures-e4-witness-file",
                        1, 0, MinorVersionPolicy::UpToSupported);
                    cases.push((CanonicalJson::Object(incompatible), support.check_at_path(Some("1.1"),
                        published_path.as_str()).unwrap_err().to_string()));
                    for (key, replacement, error) in [
                        ("schema_family", Some(CanonicalJson::string("foreign/file")), format!(
                            "incompatible schema family for mizar-proof/source-unary-caller-ensures-e4-witness-file: actual version 1.0, supported {}, artifact path {}",
                            support.supported_range(), published_path.as_str())),
                        ("obligation_id", None, format!("{invalid} fields")),
                        ("unknown", Some(CanonicalJson::string("")), format!("{invalid} fields")),
                        ("obligation_id", Some(CanonicalJson::null()), format!("{prefix} obligation_id must be a string")),
                        ("kernel_acceptance", Some(CanonicalJson::null()), format!("{prefix} kernel_acceptance must be an object")),
                        ("payload_schema_family", Some(CanonicalJson::string("foreign/wire")), format!("{invalid} payload profile")),
                        ("payload_schema_version", Some(CanonicalJson::string("1.0")), format!("{invalid} payload profile")),
                    ] {
                        let mut value = fields.clone();
                        if let Some(replacement) = replacement { value.insert(key.into(), replacement); }
                        else { value.remove(key); }
                        cases.push((CanonicalJson::Object(value), error));
                    }
                    for hex in ["", "0", "AA", "0g", "é"] {
                        let mut value = fields.clone();
                        value.insert("payload_bytes_hex".into(), CanonicalJson::string(hex));
                        cases.push((CanonicalJson::Object(value), format!("{invalid} payload hex")));
                    }
                    let CanonicalJson::Object(mut malformed_metadata) = fields["kernel_acceptance"].clone() else { unreachable!() };
                    malformed_metadata.insert("accepted_result_hash".into(), CanonicalJson::string("bad-hash"));
                    let mut value = fields.clone();
                    value.insert("kernel_acceptance".into(), CanonicalJson::Object(malformed_metadata.clone()));
                    let CanonicalJson::Object(mut lower) = reference_json.clone() else { unreachable!() };
                    lower.insert("kernel_acceptance".into(), CanonicalJson::Object(malformed_metadata));
                    let lower_error = read_builtin_proof_witness_ref(&CanonicalJson::Object(lower),
                        ProofWitnessReadOptions::default()).unwrap_err().to_string();
                    cases.push((CanonicalJson::Object(value), lower_error));
                    assert_eq!(cases.len(), 15);
                    for (value, error) in cases {
                        let received = transport_value(&published_path, &value);
                        let mut expected = expected_ref.clone();
                        expected.witness_artifact_hash.digest = received.artifact_hash.unwrap();
                        assert_eq!(received.value, value);
                        assert_eq!(recover(&received, &expected).unwrap_err(), error);
                        for draft in [&actual.2, &alternate.2] {
                            assert_eq!(draft.clone().stage_source_unary_caller_ensures_e4_file(&received, &expected).unwrap_err(), error);
                        }
                        if value == CanonicalJson::null() {
                            assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), error);
                            assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), error);
                        }
                    }
                    let hash_error = format!("{prefix} read hash mismatch");
                    let foreign_domain = artifact_hash_domain("foreign/file", SchemaVersion::new(1, 0));
                    transport_value(&published_path, &file);
                    for domain in [None, Some(&foreign_domain)] {
                        let wrong = read_published_artifact(&transport, &published_path, PublishedArtifactReadOptions {
                            artifact_hash_domain: domain, ..Default::default()
                        }).unwrap();
                        assert_ne!(wrong.artifact_hash, read.artifact_hash);
                        assert_eq!(recover(&wrong, &expected_ref).unwrap_err(), hash_error);
                        assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e4_file(&wrong, &expected_ref).unwrap_err(), hash_error);
                    }
                    let mut edited = read.clone();
                    edited.value = detached.clone();
                    assert_ne!(domain.hash(&edited.value, &[]), edited.artifact_hash.unwrap());
                    assert_eq!(recover(&edited, &expected_ref).unwrap_err(), hash_error);
                    assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e4_file(&edited, &expected_ref).unwrap_err(), hash_error);
                    let foreign_hash = hash_text("foreign caller reader association");
                    for mutation in 0..18 {
                        let mut expected = expected_ref.clone();
                        let acceptance = &mut expected.kernel_acceptance;
                        match mutation {
                            0 => expected.schema_version = SchemaVersion::new(2, 0),
                            1 => expected.proof_status = ProofStatus::KernelVerified,
                            2 => expected.evidence_kind = EvidenceKind::BuiltinCertificate,
                            3 => expected.obligation_id.push_str("-other"),
                            4 => expected.obligation_fingerprint.class = ArtifactHashClass::Artifact,
                            5 => expected.witness_path = "proof-witnesses/other.json".into(),
                            6 => expected.witness_artifact_hash.digest = foreign_hash,
                            7 => acceptance.kernel_profile_fingerprint.digest = foreign_hash,
                            8 => acceptance.verifier_policy_fingerprint.digest = foreign_hash,
                            9 => acceptance.checker_schema_version = SchemaVersion::new(2, 0),
                            10 => acceptance.evidence_schema_version = SchemaVersion::new(1, 0),
                            11 => acceptance.target_binding_hash.digest = foreign_hash,
                            12 => acceptance.formula_evidence_hash.digest = foreign_hash,
                            13 => acceptance.substitution_evidence_hash.digest = foreign_hash,
                            14 => acceptance.provenance_hash.digest = foreign_hash,
                            15 => acceptance.accepted_result_hash.digest = foreign_hash,
                            16 => expected.obligation_fingerprint.digest = foreign_hash,
                            17 => acceptance.formula_context_hash = Some(expected.obligation_fingerprint.clone()),
                            _ => unreachable!(),
                        }
                        assert_ne!(expected, expected_ref);
                        let error = recover(&read, &expected).unwrap_err();
                        assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e4_file(&read, &expected).unwrap_err(), error, "expected Ref mutation {mutation}");
                        if mutation == 5 {
                            assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &read, &expected).unwrap_err(), error);
                            assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &read, &expected).unwrap_err(), error);
                        }
                    }
                    for name in ["proof-witnesses/foreign.json", "other/checked.json"] {
                        let moved = transport_value(&PublishedArtifactPath::new(name).unwrap(), &file);
                        let error = recover(&moved, &expected_ref).unwrap_err();
                        assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e4_file(&moved, &expected_ref).unwrap_err(), error, "foreign path {name}");
                    }
                    for mutation in ["family", "version", "evidence", "wire"] {
                        let mut expected = expected_ref.clone();
                        match mutation {
                            "family" => expected.obligation_fingerprint.schema_family = "foreign/original".into(),
                            "version" => expected.obligation_fingerprint.schema_version = SchemaVersion::new(2, 0),
                            "evidence" => expected.kernel_acceptance.evidence_schema_version = SchemaVersion::new(1, 0),
                            _ => {}
                        }
                        let CanonicalJson::Object(lower) = builtin_proof_witness_ref_json(&expected).unwrap() else { unreachable!() };
                        let mut value = fields.clone();
                        for key in ["obligation_fingerprint", "kernel_acceptance"] { value.insert(key.into(), lower[key].clone()); }
                        if mutation == "wire" { value.insert("payload_bytes_hex".into(), CanonicalJson::string("00")); }
                        let value = CanonicalJson::Object(value);
                        let received = transport_value(&published_path, &value);
                        expected.witness_artifact_hash.digest = received.artifact_hash.unwrap();
                        assert_eq!(received.value, value);
                        assert_eq!(read_builtin_proof_witness_ref(&builtin_proof_witness_ref_json(&expected).unwrap(),
                            ProofWitnessReadOptions::default()).unwrap(), expected);
                        if mutation == "wire" {
                            assert_ne!(checked.2, [0]);
                            assert_eq!(recover(&received, &expected).unwrap(), [0]);
                            let supplied = ProofWitnessDraft::new(original.0.obligation_id(), original.0.obligation_anchor().clone(),
                                fingerprint.clone(), &actual.0, trusted.0.clone(), schema.clone(), vec![0],
                                &witness_path, provenance.clone()).unwrap();
                            let supplied_staged = supplied.stage_source_unary_caller_ensures_e4_file(&received, &expected).unwrap();
                            assert_eq!(supplied_staged.artifact_reference_candidate(), Some(&expected));
                            assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                            assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                                &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                            assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e4_file(&received, &expected).unwrap_err(), staging_mismatch);
                            assert_eq!(actual.2.payload_bytes(), checked.2);
                        } else {
                            let error = recover(&received, &expected).unwrap_err();
                            assert_eq!(error, format!("{prefix} reference mismatch"));
                            assert_eq!(alternate.2.clone().stage_source_unary_caller_ensures_e4_file(&received, &expected).unwrap_err(), error);
                        }
                    }
                    for mutation in ["id", "fingerprint", "metadata"] {
                        let mut expected = expected_ref.clone();
                        match mutation {
                            "id" => expected.obligation_id.push_str("-transported"),
                            "fingerprint" => expected.obligation_fingerprint.digest = foreign_hash,
                            _ => {
                                let acceptance = &mut expected.kernel_acceptance;
                                acceptance.kernel_profile_fingerprint.digest = foreign_hash;
                                acceptance.verifier_policy_fingerprint.digest = foreign_hash;
                                acceptance.checker_schema_version = SchemaVersion::new(2, 0);
                                acceptance.target_binding_hash.digest = foreign_hash;
                                acceptance.formula_evidence_hash.digest = foreign_hash;
                                acceptance.substitution_evidence_hash.digest = foreign_hash;
                                acceptance.provenance_hash.digest = foreign_hash;
                                acceptance.accepted_result_hash.digest = foreign_hash;
                                acceptance.formula_context_hash = Some(expected.obligation_fingerprint.clone());
                            }
                        }
                        let CanonicalJson::Object(lower) = builtin_proof_witness_ref_json(&expected).unwrap() else { unreachable!() };
                        let mut value = fields.clone();
                        for key in ["obligation_id", "obligation_fingerprint", "kernel_acceptance"] { value.insert(key.into(), lower[key].clone()); }
                        let received = transport_value(&published_path, &CanonicalJson::Object(value));
                        expected.witness_artifact_hash.digest = received.artifact_hash.unwrap();
                        assert_eq!(recover(&received, &expected).unwrap(), checked.2);
                        assert_eq!(actual.2.clone().stage_source_unary_caller_ensures_e4_file(&received, &expected).unwrap_err(), staging_mismatch);
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                        assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                            &snapshot, &received, &expected).unwrap_err(), staging_mismatch);
                    }
                    assert_eq!((&read, &expected_ref), (&reader_before.0, &reader_before.1));
                    for dependencies_only in [false, true] {
                        let dependencies = if dependencies_only { vec![DependencyArtifactRef::new("caller-recorded/dependency", hash_text("unverified"))] } else { vec![] };
                        let variant_registry = SnapshotRegistry::new();
                        let (other, other_lease, _) = variant_registry.load_snapshot(ids.next_request_id().unwrap(), (
                            snapshot.workspace_root.clone(), dependencies, snapshot.lockfile_hash,
                            ToolchainInfo::new(if dependencies_only { "caller-recorded-e4-draft" } else { "variant-toolchain" }),
                            snapshot.verifier_config_hash,
                        ), vec![(DiskSourceLoader::new(&root), input.clone())]).unwrap();
                        assert_ne!(other.id, snapshot.id);
                        assert_eq!(other.source_versions, snapshot.source_versions);
                        let supplied = other.clone();
                        let changed = produce(&source, &typed, symbols, &core, &request, &current_policy, &other, &witness_path).unwrap();
                        assert_eq!((&changed.0, &changed.1, changed.2.payload_bytes(), changed.2.kernel_acceptance(), changed.2.payload_hash_value()),
                            (&actual.0, &actual.1, actual.2.payload_bytes(), actual.2.kernel_acceptance(), actual.2.payload_hash_value()));
                        assert_eq!(changed.2.source_unary_caller_ensures_e4_file_value().unwrap(), file);
                        assert_eq!(recover(&read, &expected_ref).unwrap(), checked.2);
                        let changed_staged = changed.2.clone().stage_source_unary_caller_ensures_e4_file(&read, &expected_ref).unwrap();
                        assert_eq!(changed_staged.provenance(), changed.2.provenance());
                        assert_eq!(changed_staged.artifact_reference_candidate(), Some(&expected_ref));
                        assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                            &other, &read, &expected_ref).unwrap(), changed_staged);
                        assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                            &other, &read, &expected_ref).unwrap(),
                            (consumed.0.clone(), changed.1.clone(), changed_staged.clone()));
                        assert_eq!(publish_ref(&changed_staged, &token), Err(ProofWitnessStoreError::StaleBuildSnapshot));
                        let variant_token = CommittedWitnessPublicationProof::from_source_theorem_manifest_commit(
                            &commit, &committed_root, &module, other.id.fingerprint()).unwrap();
                        assert_eq!(publish_ref(&staged, &variant_token), Err(ProofWitnessStoreError::StaleBuildSnapshot));
                        assert_eq!(publish_ref(&changed_staged, &variant_token).unwrap().provenance(), changed.2.provenance());
                        assert!(changed.1.requires_cache_miss());
                        assert!(!changed.0.reuse_metadata().cache_reuse_predicate_complete());
                        let p = changed_staged.provenance();
                        assert_ne!(p.build_snapshot_fingerprint(), provenance.build_snapshot_fingerprint());
                        assert_eq!(p.build_snapshot_fingerprint(), other.id.fingerprint());
                        assert_eq!(p.dependency_artifact_fingerprint(), other.dependency_artifact_fingerprint());
                        assert_eq!(p.dependency_artifact_fingerprint() != provenance.dependency_artifact_fingerprint(), dependencies_only);
                        assert_eq!(other, supplied);
                        variant_registry.release_lease(other.id, other_lease.lease_id).unwrap();
                    }
                }
                assert_eq!((&actual, &checked, &legacy), (&prior_products.0, &prior_products.1, &prior_products.2));
                assert_eq!((&read, &expected_ref), (&reader_before.0, &reader_before.1));
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), staged);
                assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &current_policy,
                    &snapshot, &read, &expected_ref).unwrap(), consumed);
            }
            let denied_error = produce_ensures_e4(&source, &typed, symbols, &core, &request, &denied).unwrap_err();
            for witness_path in ["proof-witnesses/caller/checked.bin", "invalid"] {
                assert_eq!(produce(&source, &typed, symbols, &core, &request, &denied, &snapshot, witness_path).unwrap_err(), denied_error);
                let (_, read, expected) = first_association.as_ref().unwrap();
                let mut malformed = read.clone();
                malformed.path = PublishedArtifactPath::new(witness_path).unwrap();
                malformed.value = CanonicalJson::null();
                assert_eq!(consume(&source, &typed, symbols, &core, &request, &denied,
                    &snapshot, &malformed, expected).unwrap_err(), denied_error);
                assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &denied,
                    &snapshot, &malformed, expected).unwrap_err(), denied_error);
                if witness_path == "invalid" {
                    let path_error = produce(&source, &typed, symbols, &core, &request,
                        &policy, &snapshot, witness_path).unwrap_err();
                    assert_eq!(consume(&source, &typed, symbols, &core, &request, &policy,
                        &snapshot, &malformed, expected).unwrap_err(), path_error);
                    assert_eq!(consume_status(&source, &typed, symbols, &core, &request, &policy,
                        &snapshot, &malformed, expected).unwrap_err(), path_error);
                }
            }
            assert_eq!(produce(&source, &typed, symbols, &core, &request, &policy, &snapshot, "invalid").unwrap_err(),
                ProofWitnessStoreError::InvalidWitnessPath { reason: "path must start with proof-witnesses/".into() }.to_string());
            if index == 0 {
                genuine_inputs = Some((typed.clone(), core.clone(), request.clone()));
                let mut bad_request = request.clone();
                bad_request.application = request.actual;
                let empty_symbols = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
                let mut parts = mizar_core::core_ir::CoreIrParts {
                    source_id: core.source_id(), module_id: core.module_id().clone(), items: core.items().clone(),
                    terms: core.terms().clone(), formulas: core.formulas().clone(), definitions: core.definitions().clone(),
                    proofs: core.proofs().clone(), proof_nodes: core.proof_nodes().clone(), algorithms: core.algorithms().clone(),
                    algorithm_statements: core.algorithm_statements().clone(), generated: core.generated().clone(),
                    obligation_seeds: core.obligation_seeds().clone(), source_map: core.source_map().clone(), diagnostics: core.diagnostics().clone(),
                };
                parts.algorithms.get_mut(request.caller).unwrap().declared_terminating = true;
                let bad_core = mizar_core::core_ir::CoreIr::try_new(parts).unwrap();
                let mut nodes: Vec<_> = typed.nodes().iter().map(|(_, node)| node.clone()).collect();
                let application = check_source_unary_child_call(&source, symbols, &typed).unwrap().application();
                nodes[application.index()].kind = TypedNodeKind::new("ForgedApplication");
                let forged = TypedAst::try_new(TypedAstParts {
                    source_id: typed.source_id(), module_id: typed.module_id().clone(), resolved_root: typed.resolved_root(),
                    source_context: None, source_type: None, source_attribute: None,
                    nodes: TypedArena::try_new(typed.nodes().root(), nodes).unwrap(),
                    contexts: Default::default(), types: Default::default(), facts: Default::default(),
                    coercions: Default::default(), initial_obligations: Default::default(), diagnostics: Default::default(),
                }).unwrap();
                for (current_typed, current_core, current_request, current_symbols) in [(&typed, &core, &bad_request, symbols),
                    (&typed, &bad_core, &request, symbols), (&typed, &core, &request, &empty_symbols),
                    (&forged, &core, &request, symbols)] {
                    let upstream = canonical_ensures_e4(&source, current_typed, current_symbols, current_core, current_request).unwrap_err();
                    for current_policy in [&policy, &denied] {
                        for witness_path in ["proof-witnesses/caller/checked.bin", "invalid"] {
                            assert_eq!(produce(&source, current_typed, current_symbols, current_core, current_request,
                                current_policy, &snapshot, witness_path).unwrap_err(), upstream);
                            let (_, read, expected) = first_association.as_ref().unwrap();
                            let mut malformed = read.clone();
                            malformed.path = PublishedArtifactPath::new(witness_path).unwrap();
                            malformed.value = CanonicalJson::null();
                            assert_eq!(consume(&source, current_typed, current_symbols, current_core, current_request,
                                current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream);
                            assert_eq!(consume_status(&source, current_typed, current_symbols, current_core, current_request,
                                current_policy, &snapshot, &malformed, expected).unwrap_err(), upstream);
                        }
                    }
                }
            }
        }
        assert_eq!((source, typed, symbols.clone(), core, request, snapshot.clone(), policy.clone(), denied.clone(), input, unit, ast.snapshot_text()), before);
        registry.release_lease(snapshot.id, lease.lease_id).unwrap();
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unary_caller_ensures_e4_evidence_checks_genuine_source() {
    use mizar_checker::type_checker::check_source_unary_child_call;
    use mizar_kernel::checker::{KernelCheckStatus, KernelEvidenceCheckKind};
    use mizar_proof::{policy::{CandidatePolicyClass, VerifierPolicy}, status::{
        NativeUnaryCallerE4Existential, SourceUnaryCallerE4Association,
    }};
    let text = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object ensures result = b do return child(b); end; end;";
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(text, "unary-child", "e4_evidence", 0);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let (core, request) = mizar_core::elaborator::lower_source_unary_child_call(
        &check_source_unary_child_call(&source, symbols, &typed).unwrap(),
    ).unwrap();
    let policy = VerifierPolicy::default();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone(), policy.clone());
    let projected_roles = project_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(projected_roles, (
        project_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        project_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        project_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        project_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        project_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(),
    ));
    let roles = [&projected_roles.0, &projected_roles.1, &projected_roles.2, &projected_roles.3, &projected_roles.4];
    for (index, role) in roles.iter().enumerate() {
        assert_eq!(role.1.vc(), mizar_vc::vc_ir::VcId::new(0));
        for other in &roles[index + 1..] { assert_ne!(role, other); }
    }
    let raw = canonical_ensures_e4(&source, &typed, symbols, &core, &request).unwrap();
    let association = SourceUnaryCallerE4Association::from_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap();
    let descriptor = association.descriptor().clone();
    let native = NativeUnaryCallerE4Existential::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let identity = native.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap();
    assert_eq!(identity.1, raw.3);
    for (prefix, evidence, selection, original, projected) in [
        ("source-unary-caller-ensures-e1-typing-v1:",
            check_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            select_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().unwrap(),
            project_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap()),
        ("source-unary-caller-ensures-e1-single-valuedness-v1:",
            check_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            select_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            mizar_proof::status::SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().unwrap(),
            project_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap()),
        ("source-unary-caller-ensures-e1-inhabitation-v1:",
            check_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            select_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            mizar_proof::status::SourceUnaryCallerE1InhabitationAssociation::from_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap().unwrap(),
            project_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap()),
        ("source-unary-caller-ensures-e2-v1:",
            check_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            select_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            mizar_proof::status::SourceUnaryCallerE2Association::from_source(
                &source, &typed, symbols, &core, &request).unwrap().obligation_identity(
                &source, &typed, symbols, &core, &request).unwrap().unwrap(),
            project_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap()),
    ] {
        let target = evidence.0.target_vc_fingerprint().sort_bytes();
        let candidate_id = CandidateSourceId::new(format!("{prefix}{}",
            target.iter().map(|byte| format!("{byte:02x}")).collect::<String>())).unwrap();
        let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&evidence.0,
            mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
        let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id.clone(), &input).unwrap();
        let oracle = select_winner(&ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]));
        assert_eq!(selection, oracle);
        assert_eq!(selection.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
        assert_eq!(selection.selected_candidate_id(), Some(&candidate_id));
        assert!(selection.trusted_used_axioms_available());
        assert!(selection.ordered_diagnostic_refs().is_empty());
        assert_eq!(selection.diagnostic_result_id(), None);
        let metadata = selection.reuse_metadata();
        assert_eq!(metadata.policy_fingerprint(), policy.policy_fingerprint());
        assert_eq!(metadata.selected_evidence_hash(), input.accepted_evidence_hash());
        assert!(metadata.selected_evidence_hash().is_some());
        assert_eq!(metadata.accepted_goal_polarity(), Some(mizar_proof::policy::AcceptedGoalPolarity::AssertFalseForRefutation));
        assert_eq!(metadata.encoded_problem_hash(), None);
        assert_eq!(metadata.selected_proof_witness_hash(), None);
        assert_eq!(metadata.deterministic_discharge_hash(), None);
        assert_eq!(metadata.selected_candidate_provenance_hash(), None);
        assert_eq!(metadata.external_admission_status(), None);
        assert_eq!(metadata.proof_witness_publication(), mizar_proof::selection::ProofWitnessPublication::ExternalDependencyGap);
        let mut merged = merge_artifact_proof_selections([], [
            VcProofSelection::new(original.1.vc(), selection.clone())]).unwrap();
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].source(), mizar_proof::selection::ProofSelectionSource::BuiltinDischarge);
        assert_eq!(projected, (project_status(ProofStatusProjectionInput::new(
            merged.remove(0), policy.clone(), original.0.clone())).unwrap(), original.1.clone()));
        assert_ne!(evidence.0.target_vc_fingerprint().digest.as_slice(), original.0.vc_fingerprint().as_bytes());
        let projection = &projected.0;
        assert_eq!(projection.projected_status(), mizar_proof::status::ProjectedProofStatus::Accepted);
        assert_eq!(projection.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
        assert_eq!(projection.artifact_publication(), mizar_proof::status::ArtifactStatusPublication::ExternalDependencyGap(
            mizar_proof::status::ArtifactPublicationGap::DischargedBuiltinWitnessUnsupported));
        assert_eq!(projection.vc(), original.1.vc());
        assert_eq!(projection.obligation_id(), original.0.obligation_id());
        assert_eq!(projection.accepted_witness_obligation_id(), None);
        assert_eq!(projection.trusted_used_axioms(), None);
        assert_eq!(projection.explanation_ref(), None);
        assert!(projection.diagnostic_refs().is_empty());
        let reuse = projection.reuse_metadata();
        assert_eq!(reuse.vc_fingerprint(), original.0.vc_fingerprint());
        assert_eq!(reuse.obligation_anchor(), original.0.obligation_anchor());
        assert_eq!(reuse.obligation_fingerprint(), original.0.obligation_fingerprint());
        assert_eq!(reuse.local_context_fingerprint(), original.0.local_context_fingerprint());
        assert_eq!(reuse.dependency_slice_fingerprint(), original.0.dependency_slice_fingerprint());
        assert_eq!(reuse.policy_fingerprint(), policy.policy_fingerprint());
        assert_eq!(reuse.selected_candidate_id(), selection.selected_candidate_id());
        assert_eq!(reuse.selected_evidence_hash(), metadata.selected_evidence_hash());
        assert_eq!(reuse.accepted_goal_polarity(), metadata.accepted_goal_polarity());
        assert_eq!(reuse.selected_proof_witness_hash(), None);
        assert_eq!(reuse.deterministic_discharge_hash(), None);
        assert_eq!(reuse.trusted_used_axioms_hash(), None);
        assert_eq!(reuse.selected_candidate_provenance_hash(), None);
        assert_eq!(reuse.external_admission_status(), None);
        assert_eq!(reuse.dependency_compatibility(), None);
        assert_eq!(reuse.explanation_ref(), None);
        assert_eq!(reuse.diagnostic_result_id(), None);
        assert!(!reuse.cache_reuse_predicate_complete());
        assert_eq!(projected.1.status(), &mizar_vc::vc_ir::VcStatus::Open);
        assert!(!projected.1.entries().is_empty());
        assert!(!projected.1.unknowns().is_empty());
        assert_eq!(projected.1.completeness(), mizar_vc::dependency_slice::DependencySliceCompleteness::IncompleteUncacheable);
        assert!(projected.1.requires_cache_miss());
    }
    let evidence = check_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let produced = produce_ensures_e4_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let with_metadata = produce_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let with_handoff = produce_ensures_e4_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!((&with_handoff.0, &with_handoff.1, &with_handoff.2, &with_handoff.3),
        (&with_metadata.0, &with_metadata.1, &with_metadata.2, &with_metadata.3));
    let trusted = produce_ensures_e4_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let products_before = (evidence.clone(), produced.clone(), with_metadata.clone(), with_handoff.clone(), trusted.clone());
    let consumed = consume_ensures_e4_checked_wire(
        &source, &typed, symbols, &core, &request, &policy, &produced.2).unwrap();
    assert_eq!(consumed, evidence);
    let mut extended = produced.2.clone();
    extended.push(0);
    let mut prefix_changed = produced.2.clone();
    prefix_changed[0] ^= 1;
    let mut tail_changed = produced.2.clone();
    *tail_changed.last_mut().unwrap() ^= 1;
    for wire in [&[][..], &produced.2[..produced.2.len() - 1], &extended, &prefix_changed, &tail_changed] {
        assert_eq!(consume_ensures_e4_checked_wire(
            &source, &typed, symbols, &core, &request, &policy, wire).unwrap_err(),
            "algorithm.proof.caller_ensures_e4_wire_mismatch");
    }
    assert_eq!((&with_metadata.0, &with_metadata.1, &with_metadata.2), (&produced.0, &produced.1, &produced.2));
    assert_eq!((&produced.0, &produced.1), (&evidence.0, &evidence.1));
    assert_eq!(produce_ensures_e4_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(), produced);
    assert_eq!(evidence.0.status(), KernelCheckStatus::Accepted);
    assert_eq!(evidence.0.evidence_check_kind(), Some(KernelEvidenceCheckKind::ProofObligation));
    assert!(!evidence.0.policy_taint());
    assert!(evidence.0.used_axioms().is_empty());
    assert!(evidence.0.checked_imports().is_empty());
    assert!(evidence.0.rejections().is_empty());
    assert_eq!(evidence.1.class, CandidatePolicyClass::DischargedBuiltin);
    assert_eq!(check_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), evidence);
    let selection = select_ensures_e4(
        &source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(selection.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
    let target = evidence.0.target_vc_fingerprint().sort_bytes();
    let candidate_id = CandidateSourceId::new(format!("source-unary-caller-ensures-e4-v1:{}",
        target.iter().map(|byte| format!("{byte:02x}")).collect::<String>())).unwrap();
    let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&evidence.0,
        mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id.clone(), &input).unwrap();
    let oracle = select_winner(&ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]));
    assert_eq!(selection, oracle);
    assert_eq!(selection.selected_candidate_id(), Some(&candidate_id));
    assert!(selection.trusted_used_axioms_available());
    assert!(selection.ordered_diagnostic_refs().is_empty());
    assert_eq!(selection.diagnostic_result_id(), None);
    let metadata = selection.reuse_metadata();
    assert_eq!(metadata.policy_fingerprint(), policy.policy_fingerprint());
    assert_eq!(metadata.selected_evidence_hash(), input.accepted_evidence_hash());
    assert!(metadata.selected_evidence_hash().is_some());
    assert_eq!(metadata.accepted_goal_polarity(), Some(mizar_proof::policy::AcceptedGoalPolarity::AssertFalseForRefutation));
    assert_eq!(metadata.encoded_problem_hash(), None);
    assert_eq!(metadata.selected_proof_witness_hash(), None);
    assert_eq!(metadata.deterministic_discharge_hash(), None);
    assert_eq!(metadata.selected_candidate_provenance_hash(), None);
    assert_eq!(metadata.external_admission_status(), None);
    assert_eq!(metadata.proof_witness_publication(), mizar_proof::selection::ProofWitnessPublication::ExternalDependencyGap);
    assert_eq!(select_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), selection);
    let original = association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap();
    assert_eq!(original, identity);
    let mut merged = merge_artifact_proof_selections([], [
        VcProofSelection::new(original.1.vc(), selection.clone())]).unwrap();
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].source(), mizar_proof::selection::ProofSelectionSource::BuiltinDischarge);
    let projected = project_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let expected = project_status(ProofStatusProjectionInput::new(
        merged.remove(0), policy.clone(), original.0.clone())).unwrap();
    assert_eq!(projected, (expected, original.1.clone()));
    assert_eq!(project_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), projected);
    assert_ne!(evidence.0.target_vc_fingerprint().digest.as_slice(), original.0.vc_fingerprint().as_bytes());
    let projection = &projected.0;
    assert_eq!(projection.projected_status(), mizar_proof::status::ProjectedProofStatus::Accepted);
    assert_eq!(projection.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
    assert_eq!(projection.artifact_publication(), mizar_proof::status::ArtifactStatusPublication::ExternalDependencyGap(
        mizar_proof::status::ArtifactPublicationGap::DischargedBuiltinWitnessUnsupported));
    assert_eq!(projection.vc(), original.1.vc());
    assert_eq!(projection.obligation_id(), original.0.obligation_id());
    assert_eq!(projection.accepted_witness_obligation_id(), None);
    assert_eq!(projection.trusted_used_axioms(), None);
    assert_eq!(projection.explanation_ref(), None);
    assert!(projection.diagnostic_refs().is_empty());
    let reuse = projection.reuse_metadata();
    assert_eq!(reuse.vc_fingerprint(), original.0.vc_fingerprint());
    assert_eq!(reuse.obligation_anchor(), original.0.obligation_anchor());
    assert_eq!(reuse.obligation_fingerprint(), original.0.obligation_fingerprint());
    assert_eq!(reuse.local_context_fingerprint(), original.0.local_context_fingerprint());
    assert_eq!(reuse.dependency_slice_fingerprint(), original.0.dependency_slice_fingerprint());
    assert_eq!(reuse.policy_fingerprint(), policy.policy_fingerprint());
    assert_eq!(reuse.selected_candidate_id(), selection.selected_candidate_id());
    assert_eq!(reuse.selected_evidence_hash(), metadata.selected_evidence_hash());
    assert_eq!(reuse.accepted_goal_polarity(), metadata.accepted_goal_polarity());
    assert_eq!(reuse.selected_proof_witness_hash(), None);
    assert_eq!(reuse.deterministic_discharge_hash(), None);
    assert_eq!(reuse.trusted_used_axioms_hash(), None);
    assert_eq!(reuse.selected_candidate_provenance_hash(), None);
    assert_eq!(reuse.external_admission_status(), None);
    assert_eq!(reuse.dependency_compatibility(), None);
    assert_eq!(reuse.explanation_ref(), None);
    assert_eq!(reuse.diagnostic_result_id(), None);
    assert!(!reuse.cache_reuse_predicate_complete());
    assert_eq!(projected.1.status(), &mizar_vc::vc_ir::VcStatus::Open);
    assert!(!projected.1.entries().is_empty());
    assert!(!projected.1.unknowns().is_empty());
    assert_eq!(projected.1.completeness(), mizar_vc::dependency_slice::DependencySliceCompleteness::IncompleteUncacheable);
    assert!(projected.1.requires_cache_miss());
    // Independent oracle: the checked caller existential introduces the actual input, giving a=a.
    // Build the processed proposition literally, using Formula's canonical encoder.
    {
        use mizar_core::{control_flow::ObligationHandoffId, core_ir::{CoreNodeRef, CoreSourceRef,
            CoreTermKind, CoreVarId, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus}};
        use mizar_kernel::{certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
            checker::*, clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
            formula_evidence::{Formula, FormulaEvidenceParseContext, parse_formula_evidence},
            rejection::TargetVcFingerprint};
        use mizar_session::SessionIdAllocator;
        use mizar_vc::{kernel_evidence_handoff::*, vc_ir::*};
        let (original, slice) = identity.clone();
        let caller = core.algorithms().get(request.caller).unwrap();
        let flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller];
        let guard = caller.params[0].ty_guard.unwrap();
        let maximum = core.algorithms().iter().flat_map(|(_, a)| a.params.iter().chain(a.result.iter()))
            .map(|b| b.var.index()).chain(core.terms().iter().filter_map(|(_, t)| {
                if let CoreTermKind::Var(v) = t.kind { Some(v.index()) } else { None }
            })).max().unwrap();
        let input = VcProgramValue { var: caller.params[0].var, definition: None };
        let result = VcProgramValue { var: CoreVarId::new(maximum + 1), definition: None };
        assert_ne!(input.var, result.var);
        let context = LocalContext::try_new(vec![
            ContextEntry { id: ContextEntryId::new(0), sort_key: "unary-caller-e2-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact, formula: Some(VcFormulaRef::Core(guard)), provenance: vec![] },
            ContextEntry { id: ContextEntryId::new(1), sort_key: "unary-caller-e2-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration { var: result.var, role: "result".into() }, formula: None, provenance: vec![] },
        ], vec![]).unwrap();
        assert_eq!(descriptor.0, context);
        let reference = |id| VcFormulaRef::Generated(VcGeneratedFormulaId::new(id));
        let target = (request.caller, flow, request.statement, (input.var, None), (result.var, None));
        assert_eq!(descriptor.1[0].shape, VcGeneratedFormulaShape::AlgorithmReturns {
            algorithm: request.caller, flow, statement: request.statement, input, result });
        assert_eq!(descriptor.1[1].shape, VcGeneratedFormulaShape::Quantified {
            kind: QuantifierKind::Exists, binders: vec![ContextEntryId::new(1)], body: reference(0) });
        let checked = association.result();
        assert_eq!(checked.target(), target);
        assert_eq!(checked.witness(), request.actual);
        assert_eq!(checked.context(), &[guard]);
        assert_eq!(core.terms().get(checked.witness()).unwrap().kind, CoreTermKind::Var(input.var));
        let callee = core.algorithms().get(request.callee).unwrap();
        let callee_flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.callee];
        let child_target = (request.callee, callee_flow, callee.statements[0], (input.var, None), (result.var, None));
        let child = check_unary_child_returns_existential_result(&core, &request, child_target,
            result.var, request.actual, &[guard]).unwrap();
        assert!(check_unary_caller_returns_existential_result(&core, &request, target, &child, &[guard]).is_some());
        for mutated in [
            (request.caller, callee_flow, request.statement, target.3, target.4),
            (request.callee, flow, request.statement, target.3, target.4),
            (request.caller, flow, request.statement, target.4, target.3),
            (request.caller, flow, request.statement, (input.var, Some(request.statement)), target.4),
        ] {
            assert!(check_unary_caller_returns_existential_result(&core, &request, mutated, &child, &[guard]).is_none());
        }
        for (binder, witness, assumptions) in [
            (input.var, request.actual, vec![guard]),
            (result.var, request.application, vec![guard]),
            (result.var, request.actual, vec![]),
            (result.var, request.actual, vec![callee.params[0].ty_guard.unwrap()]),
        ] {
            assert!(check_unary_child_returns_existential_result(&core, &request, child_target,
                binder, witness, &assumptions).is_none());
        }
        let generated_formulas = vec![VcGeneratedFormula {
            id: VcGeneratedFormulaId::new(0), kind: VcGeneratedFormulaKind::SplitGoal,
            shape: VcGeneratedFormulaShape::ProgramEquals { left: input, right: input },
            provenance: vec![],
        }];
        let provenance = format!("source-unary-caller-ensures-e4-evidence-v1;original={original:?};slice={:?};substitution=result[0]->input[0]", slice.fingerprint());
        let row = VcProvenance { phase: VcProvenancePhase::Generator, key: provenance.clone().into(), core: None };
        let vc = VcId::new(0);
        let handoff_id = ObligationHandoffId::new(0);
        let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}", mizar_session::lower_hex(original.obligation_fingerprint().as_bytes()))).unwrap();
        let parts = VcSetParts {
            schema_version: VcSchemaVersion::new("vc-v1"), snapshot,
            source: mizar_session::InMemorySessionIdAllocator::new().next_source_id(snapshot).unwrap(),
            module: VcModuleRef::new(format!("package={}:{};module={}:{}",
                core.module_id().package().as_str().len(), core.module_id().package().as_str(),
                core.module_id().path().as_str().len(), core.module_id().path().as_str())),
            generated_formulas,
            vcs: vec![VcIr {
                id: vc, kind: VcKind::AlgorithmE4NormalReturn,
                source: VcSourceRef { primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(request.caller), kind: GeneratedOriginKind::TypePredicate,
                    key: original.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-existential".into(),
                }), related: vec![] },
                seed: SeedVcRef { handoff: handoff_id },
                anchor: ObligationAnchor {
                    owner: AnchorOwner::Algorithm(request.caller), kind: VcKind::AlgorithmE4NormalReturn,
                    local_path: LocalProofOrProgramPath::new(original.obligation_anchor().as_str()), label: None,
                    semantic_origin: NormalizedSemanticOrigin::new("checked-unary-caller-existential"),
                    source_range: None, provenance: vec![row.clone()],
                    source_shape_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed source shape") },
                    canonical_goal_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed goal") },
                    canonical_context_hash: HashMarker::Available(original.local_context_fingerprint()),
                    generation_schema_version: GenerationSchemaVersion::new("unary-caller-ensures-e4-evidence-v1"),
                    completeness: AnchorCompleteness::Incomplete { missing: vec![AnchorIngredient::SourceShapeHash, AnchorIngredient::CanonicalGoalHash] },
                },
                local_context: context, premises: vec![], goal: reference(0), proof_hint: None,
                status: VcStatus::Open, provenance: vec![row],
            }],
            seed_accounting: vec![SeedAccounting { handoff: handoff_id,
                origin: SeedOriginRef::FlowDerived { flow, algorithm: request.caller },
                seed_status: ObligationSeedStatus::Active, mapping: SeedVcMapping::One { vc } }],
        };
        let atom = |kind: SymbolKind, symbol: u32, variables: &[u32]| {
            let formula = Formula::Atom(Atom::new(SymbolKey::new(kind, symbol),
                variables.iter().map(|id| Term::Variable(VariableId(*id))).collect()));
            let mut wire = vec![1, if kind == SymbolKind::Equality { 3 } else { 4 }];
            wire.extend(symbol.to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            for id in variables { wire.push(1); wire.extend(id.to_be_bytes()); }
            (formula, wire)
        };
        let symbols = [KernelManifestEntry { entry_id: 0, payload: vec![3, 0, 0, 0, 0] },
            KernelManifestEntry { entry_id: 1, payload: vec![4, 0, 0, 0, 1] }];
        for profile in ["genuine", "wrong equality", "wrong variable", "missing reflexivity", "wrong reflexivity", "wrong context", "wrong target"] {
            let processed = VcSet::try_new(parts.clone()).unwrap();
            let formulas = [(VcFormulaRef::Core(guard), atom(SymbolKind::BuiltinRelation, 1, &[0])),
                (reference(0), atom(SymbolKind::Equality, 0,
                    if profile == "wrong equality" { &[1, 0] }
                    else if profile == "wrong variable" { &[0, 1] } else { &[0, 0] }))]
                .into_iter().map(|(formula_ref, (formula, formula_bytes))| KernelFormulaPayload {
                    formula_ref, projection: KernelFormulaProjection {
                        formula_fingerprint: KernelEvidenceFingerprint { algorithm_id: 2, digest: formula.canonical_hash_input().unwrap() },
                        formula_bytes, provenance_payload: provenance.as_bytes().to_vec(),
                    },
                }).collect::<Vec<_>>();
            let variables = (0u32..if matches!(profile, "wrong equality" | "wrong variable" | "wrong reflexivity") { 2 } else { 1 })
                .map(|id| KernelManifestEntry { entry_id: id, payload: id.to_be_bytes().to_vec() }).collect::<Vec<_>>();
            let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
                vc_set: &processed, vc, goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
                kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
                symbol_manifest: &symbols, variable_manifest: &variables, formula_payloads: &formulas,
                imported_formula_payloads: &[], substitutions: &[], formula_context: None, discharge_output: None,
            }).unwrap();
            let fp = handoff.canonical_evidence().target_vc();
            let mut target = TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone());
            let mut parse = FormulaEvidenceParseContext::v1(Fingerprint::new(fp.algorithm_id, fp.digest.clone()),
                KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject));
            parse.accepted_schema_versions.insert(2);
            // Literal schema-1 reflexivity instance: ID 1, equality symbol 0, variable 0.
            let mut reflexivity = vec![0, 0, 0, 1, 1, 0, 0, 0, 0, 1];
            reflexivity.extend(u32::from(profile == "wrong reflexivity").to_be_bytes());
            let instances = [reflexivity];
            let wire = handoff.encode_local_evidence((profile != "missing reflexivity").then_some(instances.as_slice())).unwrap();
            let parsed = parse_formula_evidence(&wire, &parse).unwrap();
            let entries = handoff.context_identity().entries().iter().map(|entry| {
                let mizar_vc::kernel_evidence_handoff::KernelContextIdentitySource::LocalHypothesis { local_context_id } = entry.source() else { panic!("only input guard") };
                let VcFormulaRef::Core(id) = entry.producer_formula_ref() else { panic!("Core input guard") };
                let fp = entry.formula_fingerprint();
                mizar_kernel::checker::KernelContextIdentityEntry::new(
                    mizar_kernel::checker::KernelContextIdentitySource::LocalHypothesis { local_context_id },
                    entry.formula_id(), Fingerprint::new(fp.algorithm_id, fp.digest.clone()), KernelFormulaProducerRef::Core(id))
            }).collect();
            let mut context_hash = *handoff.context_identity_hash().as_bytes();
            if profile == "wrong context" { context_hash[0] ^= 1; }
            let context = FormulaEvidenceContext::with_context_identity(Some(context_hash.to_vec()),
                vec![], vec![], Some(mizar_kernel::checker::KernelContextIdentityPayload::new(target.clone(),
                    handoff.canonical_hash(), mizar_session::Hash::from_bytes(context_hash), entries)), ImportedFactContextLimits::default()).unwrap();
            if profile == "wrong target" { target.digest[0] ^= 1; }
            let checked = check_kernel_evidence(KernelEvidenceCheckInput {
                target_vc_fingerprint: &target, evidence: &parsed,
                formula_context: Some(&context),
                check_kind: KernelEvidenceCheckKind::ProofObligation, policy: KernelCheckPolicy::default(),
                limits: KernelEvidenceCheckLimits::default(),
            });
            if profile == "genuine" {
                use mizar_artifact::{proof_witness::KernelAcceptanceMetadata,
                    registration_summary::{ArtifactHashClass, ArtifactHashRef}, store::SchemaVersion};
                assert_eq!(with_handoff.4, handoff);
                assert!(with_handoff.4.context_identity_is_consistent());
                let checked_context = context.context_identity().unwrap();
                assert_eq!(with_handoff.4.context_identity_hash(), checked_context.context_identity_hash());
                assert_eq!(with_handoff.4.canonical_hash(), checked_context.canonical_handoff_hash());
                assert_eq!(produced.2, wire);
                assert_eq!(trusted.1, wire);
                assert_eq!(checked, evidence.0);
                assert_eq!(parsed.schema_version(), 2);
                assert_ne!(parsed.schema_version(), handoff.canonical_evidence().schema_version());
                assert_eq!(checked.target_vc_fingerprint(), &TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone()));
                assert_ne!(checked.target_vc_fingerprint().digest.as_slice(), original.vc_fingerprint().as_bytes());
                let hash = |family: &str, major, digest| ArtifactHashRef {
                    class: ArtifactHashClass::Interface, schema_family: family.into(),
                    schema_version: SchemaVersion::new(major, 0), digest,
                };
                let components = handoff.local_evidence_component_hashes().unwrap();
                let accepted = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                    mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge).accepted_evidence_hash().unwrap();
                assert_eq!(with_metadata.3, Some(KernelAcceptanceMetadata {
                    kernel_profile_fingerprint: hash("mizar-vc/local-evidence-component/profile", 1, components[0]),
                    verifier_policy_fingerprint: hash("mizar-proof/verifier-policy", policy.schema_version(), policy.policy_fingerprint().hash()),
                    checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
                    evidence_schema_version: SchemaVersion::new(parsed.schema_version(), 0),
                    target_binding_hash: hash("mizar-vc/kernel-evidence-handoff-canonical", 1, handoff.canonical_hash()),
                    formula_evidence_hash: hash("mizar-vc/local-evidence-component/formula", 1, components[1]),
                    substitution_evidence_hash: hash("mizar-vc/local-evidence-component/substitutions", 1, components[2]),
                    provenance_hash: hash("mizar-vc/local-evidence-component/provenance", 1, components[3]),
                    formula_context_hash: None,
                    accepted_result_hash: hash("mizar-proof/kernel-accepted-evidence", 1, accepted),
                }));
                assert_eq!(Some(trusted.0.kernel_acceptance()), with_metadata.3.as_ref());
                let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                    mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                assert_eq!(trusted.0.trusted_kernel_evidence(),
                    &mizar_proof::selection::TrustedKernelEvidence::from_policy_input(&input).unwrap());
                assert_eq!(trusted.0.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
                assert_eq!(trusted.0.kernel_evidence_origin(), mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                assert_eq!(trusted.0.accepted_evidence_hash(), accepted);
                let decision = mizar_proof::policy::ProofPolicyEvaluator::new(policy.clone())
                    .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(
                        mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                            mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)));
                assert_eq!(decision, evidence.1);
            } else {
                assert_eq!(checked.status(), KernelCheckStatus::Rejected, "{profile}");
            }
        }
    }
    assert_eq!(canonical_ensures_e4(&source, &typed, symbols, &core, &request).unwrap(), raw);
    assert_eq!(produce_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), with_metadata);
    assert_eq!(produce_ensures_e4_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(), with_handoff);
    assert_eq!(produce_ensures_e4_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(), trusted);
    assert_eq!(consume_ensures_e4_checked_wire(
        &source, &typed, symbols, &core, &request, &policy, &produced.2).unwrap(), consumed);
    assert_eq!((evidence, produced, with_metadata, with_handoff, trusted), products_before);
    assert_eq!(association.descriptor(), &descriptor);
    assert_eq!(association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request).unwrap().unwrap(), identity);
    assert_eq!(native.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), identity);
    assert_eq!((source, typed, symbols.clone(), core, request, policy), before);
}

// Literal E4 field map, fed only by the independent role oracle below.
fn caller_ensures_metadata_oracle(
    handoff: &mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    schema: u16,
    checked: &mizar_kernel::checker::KernelCheckResult,
    policy: &mizar_proof::policy::VerifierPolicy,
) -> mizar_artifact::proof_witness::KernelAcceptanceMetadata {
    use mizar_artifact::{proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef}, store::SchemaVersion};
    use mizar_proof::policy::{AcceptedGoalPolarity, KernelEvidenceOrigin, KernelPolicyInput};
    assert_eq!(checked.status(), mizar_kernel::checker::KernelCheckStatus::Accepted);
    assert_eq!(checked.evidence_check_kind(), Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation));
    assert!(!checked.policy_taint());
    let input = KernelPolicyInput::from_kernel_result(checked, KernelEvidenceOrigin::BuiltinDischarge);
    assert_eq!(input.accepted_goal_polarity(), Some(AcceptedGoalPolarity::AssertFalseForRefutation));
    let accepted = input.accepted_evidence_hash().unwrap();
    let components = handoff.local_evidence_component_hashes().unwrap();
    let hash = |family: &str, major, digest| ArtifactHashRef {
        class: ArtifactHashClass::Interface, schema_family: family.into(),
        schema_version: SchemaVersion::new(major, 0), digest,
    };
    KernelAcceptanceMetadata {
        kernel_profile_fingerprint: hash("mizar-vc/local-evidence-component/profile", 1, components[0]),
        verifier_policy_fingerprint: hash("mizar-proof/verifier-policy", policy.schema_version(), policy.policy_fingerprint().hash()),
        checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
        evidence_schema_version: SchemaVersion::new(schema, 0),
        target_binding_hash: hash("mizar-vc/kernel-evidence-handoff-canonical", 1, handoff.canonical_hash()),
        formula_evidence_hash: hash("mizar-vc/local-evidence-component/formula", 1, components[1]),
        substitution_evidence_hash: hash("mizar-vc/local-evidence-component/substitutions", 1, components[2]),
        provenance_hash: hash("mizar-vc/local-evidence-component/provenance", 1, components[3]),
        formula_context_hash: None,
        accepted_result_hash: hash("mizar-proof/kernel-accepted-evidence", 1, accepted),
    }
}

#[test]
fn unary_caller_ensures_e2_evidence_checks_genuine_source() {
    use mizar_checker::type_checker::check_source_unary_child_call;
    use mizar_kernel::checker::{KernelCheckStatus, KernelEvidenceCheckKind};
    use mizar_proof::{policy::{CandidatePolicyClass, VerifierPolicy}, status::SourceUnaryCallerE2Association};
    for (source_skip, package, module, formal, actual, child, caller_name, flags, trivia) in [
        (0, "unary-child", "e2_evidence", "a", "b", "child", "caller", [false, false], " "),
        (1, "unary-child", "e2_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "e2_evidence", "a", "b", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "e2_evidence", "formal", "actual", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "e2_evidence", "same", "same", "child", "caller", [false, false], " "),
        (0, "other-package", "e2_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "other_module", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "e2_evidence", "a", "b", "renamed", "caller", [false, false], " "),
        (0, "unary-child", "e2_evidence", "a", "b", "child", "renamed", [false, false], " "),
        (0, "unary-child", "e2_evidence", "a", "b", "child", "caller", [true, false], " "),
        (0, "unary-child", "e2_evidence", "a", "b", "child", "caller", [false, true], " "),
        (0, "unary-child", "e2_evidence", "input", "arg", "renamed", "outer", [true, false], "\n:: clause trivia\n"),
        (0, "unary-child", "e2_evidence", "same", "same", "inner", "outer", [false, true], " "),
        (0, "unary-child", "e2_evidence", "a", "b", "child", "caller", [true, true], " "),
    ] {
        let flag = |yes| if yes { "terminating " } else { "" };
        let text = format!("definition let {formal} be object; {}algorithm {child}({formal}) -> object do return {formal}; end; end;{trivia}definition let {actual} be object; {}algorithm {caller_name}({actual}) -> object ensures result = {actual} do return {child}({actual}); end; end;", flag(flags[0]), flag(flags[1]));
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(&text, package, module, source_skip);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let (core, request) = mizar_core::elaborator::lower_source_unary_child_call(
        &check_source_unary_child_call(&source, symbols, &typed).unwrap(),
    ).unwrap();
    let policy = VerifierPolicy::default();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone(), policy.clone());
    let raw = canonical_caller_e2(&source, &typed, symbols, &core, &request).unwrap();
    let association = SourceUnaryCallerE2Association::from_source(&source, &typed, symbols, &core, &request).unwrap();
    let descriptor = association.descriptor().clone();
    let native = NativeE2::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let identity = native.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap();
    assert_eq!(identity.1, raw.3);
    let evidence = check_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(evidence.0.status(), KernelCheckStatus::Accepted);
    assert_eq!(evidence.0.evidence_check_kind(), Some(KernelEvidenceCheckKind::ProofObligation));
    assert!(!evidence.0.policy_taint());
    assert!(evidence.0.used_axioms().is_empty());
    assert!(evidence.0.checked_imports().is_empty());
    assert!(evidence.0.rejections().is_empty());
    assert_eq!(evidence.1.class, CandidatePolicyClass::DischargedBuiltin);
    assert_eq!(check_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(), evidence);
    assert_eq!(canonical_caller_e2(&source, &typed, symbols, &core, &request).unwrap(), raw);
    assert_eq!(association.descriptor(), &descriptor);
    assert_eq!(association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), identity);
    assert_eq!(native.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), identity);
    // Independent oracle: authenticated operational reduction gives r=a; prove (r=a) => (r=a).
    // Build the processed proposition literally, using Formula's canonical encoder.
    {
        use mizar_core::{control_flow::ObligationHandoffId, core_ir::{CoreNodeRef, CoreSourceRef,
            CoreTermKind, CoreVarId, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus}};
        use mizar_kernel::{certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
            checker::*, clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
            formula_evidence::{Formula, FormulaEvidenceParseContext, parse_formula_evidence},
            rejection::TargetVcFingerprint};
        use mizar_session::SessionIdAllocator;
        use mizar_vc::{kernel_evidence_handoff::*, vc_ir::*};
        let (original, slice) = identity.clone();
        let caller = core.algorithms().get(request.caller).unwrap();
        let flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller];
        let guard = caller.params[0].ty_guard.unwrap();
        let maximum = core.algorithms().iter().flat_map(|(_, a)| a.params.iter().chain(a.result.iter()))
            .map(|b| b.var.index()).chain(core.terms().iter().filter_map(|(_, t)| {
                if let CoreTermKind::Var(v) = t.kind { Some(v.index()) } else { None }
            })).max().unwrap();
        let input = VcProgramValue { var: caller.params[0].var, definition: None };
        let result = VcProgramValue { var: CoreVarId::new(maximum + 1), definition: None };
        assert_ne!(input.var, result.var);
        let callee_flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.callee];
        let target = (request.caller, flow, request.statement, (input.var, None), (result.var, None));
        let conclusion = [(result.var, None), (input.var, None)];
        assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
            target, result.var, conclusion, &[guard]), Some(1));
        assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
            target, result.var, [conclusion[1], conclusion[0]], &[guard]), None);
        assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
            target, input.var, conclusion, &[guard]), None);
        assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
            target, result.var, conclusion, &[]), None);
        assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, flow,
            target, result.var, conclusion, &[guard]), None);
        let context = LocalContext::try_new(vec![
            ContextEntry { id: ContextEntryId::new(0), sort_key: "unary-caller-e2-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact, formula: Some(VcFormulaRef::Core(guard)), provenance: vec![] },
            ContextEntry { id: ContextEntryId::new(1), sort_key: "unary-caller-e2-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration { var: result.var, role: "result".into() }, formula: None, provenance: vec![] },
        ], vec![]).unwrap();
        assert_eq!(descriptor.0, context);
        let reference = |id| VcFormulaRef::Generated(VcGeneratedFormulaId::new(id));
        let generated_formulas = [
            VcGeneratedFormulaShape::ProgramEquals { left: result, right: input },
            VcGeneratedFormulaShape::ProgramEquals { left: result, right: input },
            VcGeneratedFormulaShape::Implies { premise: reference(0), conclusion: reference(1) },
        ].into_iter().enumerate().map(|(index, shape)| VcGeneratedFormula {
            id: VcGeneratedFormulaId::new(index), kind: VcGeneratedFormulaKind::SplitGoal,
            shape, provenance: vec![],
        }).collect();
        let provenance = format!("source-unary-caller-ensures-e2-evidence-v1;original={original:?};slice={:?}", slice.fingerprint());
        let row = VcProvenance { phase: VcProvenancePhase::Generator, key: provenance.clone().into(), core: None };
        let vc = VcId::new(0);
        let handoff_id = ObligationHandoffId::new(0);
        let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}", mizar_session::lower_hex(original.obligation_fingerprint().as_bytes()))).unwrap();
        let parts = VcSetParts {
            schema_version: VcSchemaVersion::new("vc-v1"), snapshot,
            source: mizar_session::InMemorySessionIdAllocator::new().next_source_id(snapshot).unwrap(),
            module: VcModuleRef::new(format!("package={}:{};module={}:{}",
                core.module_id().package().as_str().len(), core.module_id().package().as_str(),
                core.module_id().path().as_str().len(), core.module_id().path().as_str())),
            generated_formulas,
            vcs: vec![VcIr {
                id: vc, kind: VcKind::AlgorithmPostcondition,
                source: VcSourceRef { primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(request.caller), kind: GeneratedOriginKind::TypePredicate,
                    key: original.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-return-postcondition".into(),
                }), related: vec![] },
                seed: SeedVcRef { handoff: handoff_id },
                anchor: ObligationAnchor {
                    owner: AnchorOwner::Algorithm(request.caller), kind: VcKind::AlgorithmPostcondition,
                    local_path: LocalProofOrProgramPath::new(original.obligation_anchor().as_str()), label: None,
                    semantic_origin: NormalizedSemanticOrigin::new("checked-unary-caller-return-postcondition"),
                    source_range: None, provenance: vec![row.clone()],
                    source_shape_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed source shape") },
                    canonical_goal_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed goal") },
                    canonical_context_hash: HashMarker::Available(original.local_context_fingerprint()),
                    generation_schema_version: GenerationSchemaVersion::new("unary-caller-ensures-e2-evidence-v1"),
                    completeness: AnchorCompleteness::Incomplete { missing: vec![AnchorIngredient::SourceShapeHash, AnchorIngredient::CanonicalGoalHash] },
                },
                local_context: context, premises: vec![], goal: reference(2), proof_hint: None,
                status: VcStatus::Open, provenance: vec![row],
            }],
            seed_accounting: vec![SeedAccounting { handoff: handoff_id,
                origin: SeedOriginRef::FlowDerived { flow, algorithm: request.caller },
                seed_status: ObligationSeedStatus::Active, mapping: SeedVcMapping::One { vc } }],
        };
        let atom = |kind: SymbolKind, symbol: u32, variables: &[u32]| {
            let formula = Formula::Atom(Atom::new(SymbolKey::new(kind, symbol),
                variables.iter().map(|id| Term::Variable(VariableId(*id))).collect()));
            let mut wire = vec![1, if kind == SymbolKind::Equality { 3 } else { 4 }];
            wire.extend(symbol.to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            for id in variables { wire.push(1); wire.extend(id.to_be_bytes()); }
            (formula, wire)
        };
        let symbols = [KernelManifestEntry { entry_id: 0, payload: vec![3, 0, 0, 0, 0] },
            KernelManifestEntry { entry_id: 1, payload: vec![4, 0, 0, 0, 1] }];
        for profile in ["genuine", "wrong equality", "wrong variable", "wrong goal", "wrong context", "wrong target"] {
            let processed = VcSet::try_new(parts.clone()).unwrap();
            let guard_atom = atom(SymbolKind::BuiltinRelation, 1, &[0]);
            let premise = atom(SymbolKind::Equality, 0, &[1, 0]);
            let conclusion = atom(SymbolKind::Equality, 0,
                if profile == "wrong equality" { &[0, 1] }
                else if profile == "wrong variable" { &[2, 0] } else { &[1, 0] });
            let mut goal_wire = vec![4, 0, 0, 0, 2, 2];
            goal_wire.extend(&premise.1);
            goal_wire.extend(&conclusion.1);
            let mut goal_formula = Formula::Or(vec![Formula::Not(Box::new(premise.0)), conclusion.0.clone()]);
            if profile == "wrong goal" { goal_formula = conclusion.0; goal_wire = conclusion.1; }
            let formulas = [(VcFormulaRef::Core(guard), guard_atom), (reference(2), (goal_formula, goal_wire))]
                .into_iter().map(|(formula_ref, (formula, formula_bytes))| KernelFormulaPayload {
                    formula_ref, projection: KernelFormulaProjection {
                        formula_fingerprint: KernelEvidenceFingerprint { algorithm_id: 2, digest: formula.canonical_hash_input().unwrap() },
                        formula_bytes, provenance_payload: provenance.as_bytes().to_vec(),
                    },
                }).collect::<Vec<_>>();
            let variables = (0u32..if profile == "wrong variable" { 3 } else { 2 })
                .map(|id| KernelManifestEntry { entry_id: id, payload: id.to_be_bytes().to_vec() }).collect::<Vec<_>>();
            let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
                vc_set: &processed, vc, goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
                kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
                symbol_manifest: &symbols, variable_manifest: &variables, formula_payloads: &formulas,
                imported_formula_payloads: &[], substitutions: &[], formula_context: None, discharge_output: None,
            }).unwrap();
            let fp = handoff.canonical_evidence().target_vc();
            let mut target = TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone());
            let parse = FormulaEvidenceParseContext::v1(Fingerprint::new(fp.algorithm_id, fp.digest.clone()),
                KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject));
            let wire = handoff.encode_local_evidence(None).unwrap();
            let parsed = parse_formula_evidence(&wire, &parse).unwrap();
            let entries = handoff.context_identity().entries().iter().map(|entry| {
                let mizar_vc::kernel_evidence_handoff::KernelContextIdentitySource::LocalHypothesis { local_context_id } = entry.source() else { panic!("only input guard") };
                let VcFormulaRef::Core(id) = entry.producer_formula_ref() else { panic!("Core input guard") };
                let fp = entry.formula_fingerprint();
                mizar_kernel::checker::KernelContextIdentityEntry::new(
                    mizar_kernel::checker::KernelContextIdentitySource::LocalHypothesis { local_context_id },
                    entry.formula_id(), Fingerprint::new(fp.algorithm_id, fp.digest.clone()), KernelFormulaProducerRef::Core(id))
            }).collect();
            let mut context_hash = *handoff.context_identity_hash().as_bytes();
            if profile == "wrong context" { context_hash[0] ^= 1; }
            let context = FormulaEvidenceContext::with_context_identity(Some(context_hash.to_vec()),
                vec![], vec![], Some(mizar_kernel::checker::KernelContextIdentityPayload::new(target.clone(),
                    handoff.canonical_hash(), mizar_session::Hash::from_bytes(context_hash), entries)), ImportedFactContextLimits::default()).unwrap();
            if profile == "wrong target" { target.digest[0] ^= 1; }
            let checked = check_kernel_evidence(KernelEvidenceCheckInput {
                target_vc_fingerprint: &target, evidence: &parsed,
                formula_context: Some(&context),
                check_kind: KernelEvidenceCheckKind::ProofObligation, policy: KernelCheckPolicy::default(),
                limits: KernelEvidenceCheckLimits::default(),
            });
            if profile == "genuine" {
                assert_eq!(checked, evidence.0);
                assert_eq!(parsed.schema_version(), 1);
                assert_eq!(checked.target_vc_fingerprint(), &TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone()));
                assert_ne!(checked.target_vc_fingerprint().digest.as_slice(), original.vc_fingerprint().as_bytes());
                let metadata_before = produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let trusted_before = produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let handoff_before = produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let mut extended = handoff_before.2.clone();
                extended.push(0);
                let mut prefix_changed = handoff_before.2.clone();
                prefix_changed[0] ^= 1;
                let mut tail_changed = handoff_before.2.clone();
                *tail_changed.last_mut().unwrap() ^= 1;
                for supplied in [&[][..], &handoff_before.2[..handoff_before.2.len() - 1], &extended, &prefix_changed, &tail_changed] {
                    let supplied_before = supplied.to_vec();
                    assert_eq!(consume_ensures_e2_checked_wire(
                        &source, &typed, collected.env(), &core, &request, &policy, supplied).unwrap_err(),
                        "algorithm.proof.caller_ensures_e2_wire_mismatch");
                    assert_eq!(supplied, supplied_before);
                }
                assert_eq!(consume_ensures_e2_checked_wire(
                    &source, &typed, collected.env(), &core, &request, &policy, &handoff_before.2).unwrap(),
                    (handoff_before.0.clone(), handoff_before.1.clone()));
                for current_policy in [
                    policy.clone(),
                    policy.clone().with_kernel_evidence_formats([mizar_proof::policy::KernelEvidenceFormat::BuiltinKernelEvidence]),
                    VerifierPolicy::development(),
                    VerifierPolicy::interactive(),
                    policy.clone().with_profile_id("caller-e2-current"),
                    policy.clone().with_schema_version(policy.schema_version() + 1),
                ] {
                    let produced = produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &produced.2).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produced.2, wire);
                    let decision = mizar_proof::policy::ProofPolicyEvaluator::new(current_policy.clone())
                        .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(
                            mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                                mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)));
                    assert_eq!((&produced.0, &produced.1), (&checked, &decision));
                    assert_eq!(check_ensures_e2(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), produced);
                    let metadata = produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&metadata.0, &metadata.1, &metadata.2), (&checked, &decision, &wire));
                    assert_eq!(metadata.3, Some(caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy)));
                    assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), metadata);
                    let with_handoff = produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&with_handoff.0, &with_handoff.1, &with_handoff.2, &with_handoff.3),
                        (&metadata.0, &metadata.1, &metadata.2, &metadata.3));
                    assert_eq!(with_handoff.4, handoff);
                    assert!(with_handoff.4.context_identity_is_consistent());
                    let checked_context = context.context_identity().unwrap();
                    assert_eq!(with_handoff.4.context_identity_hash(), checked_context.context_identity_hash());
                    assert_eq!(with_handoff.4.canonical_hash(), checked_context.canonical_handoff_hash());
                    assert_eq!(produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), with_handoff);
                    let trusted = produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(trusted.0.kernel_acceptance(),
                        &caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy));
                    let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                        mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.trusted_kernel_evidence(),
                        &mizar_proof::selection::TrustedKernelEvidence::from_policy_input(&input).unwrap());
                    assert_eq!(trusted.0.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
                    assert_eq!(trusted.0.kernel_evidence_origin(), mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.accepted_evidence_hash(), input.accepted_evidence_hash().unwrap());
                    assert_eq!(trusted.1, wire);
                    assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), trusted);
                }
                assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), metadata_before);
                assert_eq!(produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), handoff_before);
                assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), trusted_before);
            } else {
                assert_eq!(checked.status(), KernelCheckStatus::Rejected, "{profile}");
            }
        }
    }
    assert_eq!(canonical_caller_e2(&source, &typed, symbols, &core, &request).unwrap(), raw);
    assert_eq!(association.descriptor(), &descriptor);
    assert_eq!(native.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), identity);
    assert_eq!((source, typed, symbols.clone(), core, request, policy), before);
    }
}

#[test]
fn unary_caller_ensures_inhabitation_evidence_checks_genuine_source() {
    use mizar_checker::type_checker::check_source_unary_child_call;
    use mizar_kernel::checker::{KernelCheckStatus, KernelEvidenceCheckKind};
    use mizar_proof::{policy::{CandidatePolicyClass, VerifierPolicy}, status::{
        NativeUnaryCallerE1Inhabitation, SourceUnaryCallerE1InhabitationAssociation,
        check_source_unary_caller_ensures_e1_inhabitation,
    }};
    for (source_skip, package, module, formal, actual, child, caller_name, flags, trivia) in [
        (0, "unary-child", "inhabitation_evidence", "a", "b", "child", "caller", [false, false], " "),
        (1, "unary-child", "inhabitation_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "inhabitation_evidence", "a", "b", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "inhabitation_evidence", "formal", "actual", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "inhabitation_evidence", "same", "same", "child", "caller", [false, false], " "),
        (0, "other-package", "inhabitation_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "other_module", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "inhabitation_evidence", "a", "b", "renamed", "caller", [false, false], " "),
        (0, "unary-child", "inhabitation_evidence", "a", "b", "child", "renamed", [false, false], " "),
        (0, "unary-child", "inhabitation_evidence", "a", "b", "child", "caller", [true, false], " "),
        (0, "unary-child", "inhabitation_evidence", "a", "b", "child", "caller", [false, true], " "),
        (0, "unary-child", "inhabitation_evidence", "input", "arg", "renamed", "outer", [true, false], "\n:: clause trivia\n"),
        (0, "unary-child", "inhabitation_evidence", "same", "same", "inner", "outer", [false, true], " "),
        (0, "unary-child", "inhabitation_evidence", "a", "b", "child", "caller", [true, true], " "),
    ] {
        let flag = |yes| if yes { "terminating " } else { "" };
        let text = format!("definition let {formal} be object; {}algorithm {child}({formal}) -> object do return {formal}; end; end;{trivia}definition let {actual} be object; {}algorithm {caller_name}({actual}) -> object ensures result = {actual} do return {child}({actual}); end; end;", flag(flags[0]), flag(flags[1]));
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(&text, package, module, source_skip);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let (core, request) = mizar_core::elaborator::lower_source_unary_child_call(
        &check_source_unary_child_call(&source, symbols, &typed).unwrap(),
    ).unwrap();
    let policy = VerifierPolicy::default();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone(), policy.clone());
    let raw = canonical_ensures_inhabitation(&source, &typed, symbols, &core, &request).unwrap();
    let association = SourceUnaryCallerE1InhabitationAssociation::from_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap();
    let descriptor = association.descriptor().clone();
    let native = NativeUnaryCallerE1Inhabitation::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let identity = native.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap();
    assert_eq!(identity.1, raw.3);
    let evidence = check_source_unary_caller_ensures_e1_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(evidence.0.status(), KernelCheckStatus::Accepted);
    assert_eq!(evidence.0.evidence_check_kind(), Some(KernelEvidenceCheckKind::ProofObligation));
    assert!(!evidence.0.policy_taint());
    assert!(evidence.0.used_axioms().is_empty());
    assert!(evidence.0.checked_imports().is_empty());
    assert!(evidence.0.rejections().is_empty());
    assert_eq!(evidence.1.class, CandidatePolicyClass::DischargedBuiltin);
    assert_eq!(check_source_unary_caller_ensures_e1_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(), evidence);
    assert_eq!(canonical_ensures_inhabitation(&source, &typed, symbols, &core, &request).unwrap(), raw);
    assert_eq!(association.descriptor(), &descriptor);
    assert_eq!(association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request).unwrap().unwrap(), identity);
    assert_eq!(native.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), identity);
    // Independent oracle: existential introduction substitutes the actual input into object(result).
    // Build the processed proposition literally, using Formula's canonical encoder.
    {
        use mizar_core::{control_flow::ObligationHandoffId, core_ir::{CoreNodeRef, CoreSourceRef,
            CoreTermKind, CoreVarId, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus}};
        use mizar_kernel::{certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
            checker::*, clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
            formula_evidence::{Formula, FormulaEvidenceParseContext, parse_formula_evidence},
            rejection::TargetVcFingerprint};
        use mizar_session::SessionIdAllocator;
        use mizar_vc::{kernel_evidence_handoff::*, vc_ir::*};
        let (original, slice) = identity.clone();
        let caller = core.algorithms().get(request.caller).unwrap();
        let flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller];
        let guard = caller.params[0].ty_guard.unwrap();
        let maximum = core.algorithms().iter().flat_map(|(_, a)| a.params.iter().chain(a.result.iter()))
            .map(|b| b.var.index()).chain(core.terms().iter().filter_map(|(_, t)| {
                if let CoreTermKind::Var(v) = t.kind { Some(v.index()) } else { None }
            })).max().unwrap();
        let input = VcProgramValue { var: caller.params[0].var, definition: None };
        let result = VcProgramValue { var: CoreVarId::new(maximum + 1), definition: None };
        assert_ne!(input.var, result.var);
        let context = LocalContext::try_new(vec![
            ContextEntry { id: ContextEntryId::new(0), sort_key: "unary-caller-e2-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact, formula: Some(VcFormulaRef::Core(guard)), provenance: vec![] },
            ContextEntry { id: ContextEntryId::new(1), sort_key: "unary-caller-e2-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration { var: result.var, role: "result".into() }, formula: None, provenance: vec![] },
        ], vec![]).unwrap();
        assert_eq!(descriptor.0, context);
        let reference = |id| VcFormulaRef::Generated(VcGeneratedFormulaId::new(id));
        assert_eq!(descriptor.2, request.actual);
        assert_eq!(descriptor.1[0].shape, VcGeneratedFormulaShape::ProgramTypePredicate { subject: result, ty: "object".into() });
        assert_eq!(descriptor.1[1].shape, VcGeneratedFormulaShape::Quantified {
            kind: QuantifierKind::Exists, binders: vec![ContextEntryId::new(1)], body: reference(0) });
        assert!(check_object_inhabitation_result(&core, (result.var, result.var, "object"), request.actual, guard, &[guard]).is_some());
        for (target, witness, child, assumptions) in [
            ((result.var, input.var, "object"), request.actual, guard, vec![guard]),
            ((result.var, result.var, "set"), request.actual, guard, vec![guard]),
            ((input.var, input.var, "object"), request.actual, guard, vec![guard]),
            ((result.var, result.var, "object"), request.application, guard, vec![guard]),
            ((result.var, result.var, "object"), request.actual, core.algorithms().get(request.callee).unwrap().params[0].ty_guard.unwrap(), vec![guard]),
            ((result.var, result.var, "object"), request.actual, guard, vec![]),
        ] {
            assert!(check_object_inhabitation_result(&core, target, witness, child, &assumptions).is_none());
        }
        let generated_formulas = vec![VcGeneratedFormula {
            id: VcGeneratedFormulaId::new(0), kind: VcGeneratedFormulaKind::SplitGoal,
            shape: VcGeneratedFormulaShape::ProgramTypePredicate { subject: input, ty: "object".into() },
            provenance: vec![],
        }];
        let provenance = format!("source-unary-caller-ensures-e1-inhabitation-evidence-v1;original={original:?};slice={:?};substitution=result[0]->input[0]", slice.fingerprint());
        let row = VcProvenance { phase: VcProvenancePhase::Generator, key: provenance.clone().into(), core: None };
        let vc = VcId::new(0);
        let handoff_id = ObligationHandoffId::new(0);
        let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}", mizar_session::lower_hex(original.obligation_fingerprint().as_bytes()))).unwrap();
        let parts = VcSetParts {
            schema_version: VcSchemaVersion::new("vc-v1"), snapshot,
            source: mizar_session::InMemorySessionIdAllocator::new().next_source_id(snapshot).unwrap(),
            module: VcModuleRef::new(format!("package={}:{};module={}:{}",
                core.module_id().package().as_str().len(), core.module_id().package().as_str(),
                core.module_id().path().as_str().len(), core.module_id().path().as_str())),
            generated_formulas,
            vcs: vec![VcIr {
                id: vc, kind: VcKind::AlgorithmE1ResultInhabitation,
                source: VcSourceRef { primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(request.caller), kind: GeneratedOriginKind::TypePredicate,
                    key: original.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-object-inhabitation".into(),
                }), related: vec![] },
                seed: SeedVcRef { handoff: handoff_id },
                anchor: ObligationAnchor {
                    owner: AnchorOwner::Algorithm(request.caller), kind: VcKind::AlgorithmE1ResultInhabitation,
                    local_path: LocalProofOrProgramPath::new(original.obligation_anchor().as_str()), label: None,
                    semantic_origin: NormalizedSemanticOrigin::new("checked-unary-caller-object-inhabitation"),
                    source_range: None, provenance: vec![row.clone()],
                    source_shape_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed source shape") },
                    canonical_goal_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed goal") },
                    canonical_context_hash: HashMarker::Available(original.local_context_fingerprint()),
                    generation_schema_version: GenerationSchemaVersion::new("unary-caller-ensures-e1-inhabitation-evidence-v1"),
                    completeness: AnchorCompleteness::Incomplete { missing: vec![AnchorIngredient::SourceShapeHash, AnchorIngredient::CanonicalGoalHash] },
                },
                local_context: context, premises: vec![], goal: reference(0), proof_hint: None,
                status: VcStatus::Open, provenance: vec![row],
            }],
            seed_accounting: vec![SeedAccounting { handoff: handoff_id,
                origin: SeedOriginRef::FlowDerived { flow, algorithm: request.caller },
                seed_status: ObligationSeedStatus::Active, mapping: SeedVcMapping::One { vc } }],
        };
        let atom = |variable: u32| {
            let formula = Formula::Atom(Atom::new(SymbolKey::new(SymbolKind::BuiltinRelation, 1),
                vec![Term::Variable(VariableId(variable))]));
            let mut wire = vec![1, 4];
            wire.extend(1u32.to_be_bytes()); // object symbol
            wire.extend(1u32.to_be_bytes()); // arity
            wire.extend(1u32.to_be_bytes()); // argument count
            wire.push(1);
            wire.extend(variable.to_be_bytes());
            (formula, wire)
        };
        let symbols = [KernelManifestEntry { entry_id: 1, payload: vec![4, 0, 0, 0, 1] }];
        for profile in ["genuine", "missing guard", "wrong guard", "wrong goal", "wrong context", "wrong target"] {
            let mut changed = parts.clone();
            if profile == "missing guard" {
                let mut binder = changed.vcs[0].local_context.entries()[1].clone();
                binder.id = ContextEntryId::new(0);
                changed.vcs[0].local_context = LocalContext::try_new(vec![binder], vec![]).unwrap();
            }
            let processed = VcSet::try_new(changed).unwrap();
            let formulas = [(VcFormulaRef::Core(guard), atom(u32::from(profile == "wrong guard"))),
                (reference(0), atom(u32::from(profile == "wrong goal")))]
                .into_iter().filter(|(id, _)| profile != "missing guard" || *id != VcFormulaRef::Core(guard))
                .map(|(formula_ref, (formula, formula_bytes))| KernelFormulaPayload {
                    formula_ref, projection: KernelFormulaProjection {
                        formula_fingerprint: KernelEvidenceFingerprint { algorithm_id: 2, digest: formula.canonical_hash_input().unwrap() },
                        formula_bytes, provenance_payload: provenance.as_bytes().to_vec(),
                    },
                }).collect::<Vec<_>>();
            let variables = (0u32..if matches!(profile, "wrong guard" | "wrong goal") { 2 } else { 1 })
                .map(|id| KernelManifestEntry { entry_id: id, payload: id.to_be_bytes().to_vec() }).collect::<Vec<_>>();
            let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
                vc_set: &processed, vc, goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
                kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
                symbol_manifest: &symbols, variable_manifest: &variables, formula_payloads: &formulas,
                imported_formula_payloads: &[], substitutions: &[], formula_context: None, discharge_output: None,
            }).unwrap();
            let fp = handoff.canonical_evidence().target_vc();
            let mut target = TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone());
            let mut parse = FormulaEvidenceParseContext::v1(Fingerprint::new(fp.algorithm_id, fp.digest.clone()),
                KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject));
            parse.accepted_schema_versions.insert(2);
            let wire = handoff.encode_local_evidence(None).unwrap();
            let parsed = parse_formula_evidence(&wire, &parse).unwrap();
            let entries = handoff.context_identity().entries().iter().map(|entry| {
                let mizar_vc::kernel_evidence_handoff::KernelContextIdentitySource::LocalHypothesis { local_context_id } = entry.source() else { panic!("only input guard") };
                let VcFormulaRef::Core(id) = entry.producer_formula_ref() else { panic!("Core input guard") };
                let fp = entry.formula_fingerprint();
                mizar_kernel::checker::KernelContextIdentityEntry::new(
                    mizar_kernel::checker::KernelContextIdentitySource::LocalHypothesis { local_context_id },
                    entry.formula_id(), Fingerprint::new(fp.algorithm_id, fp.digest.clone()), KernelFormulaProducerRef::Core(id))
            }).collect();
            let mut context_hash = *handoff.context_identity_hash().as_bytes();
            if profile == "wrong context" { context_hash[0] ^= 1; }
            let context = FormulaEvidenceContext::with_context_identity(Some(context_hash.to_vec()),
                vec![], vec![], Some(mizar_kernel::checker::KernelContextIdentityPayload::new(target.clone(),
                    handoff.canonical_hash(), mizar_session::Hash::from_bytes(context_hash), entries)), ImportedFactContextLimits::default()).unwrap();
            if profile == "wrong target" { target.digest[0] ^= 1; }
            let checked = check_kernel_evidence(KernelEvidenceCheckInput {
                target_vc_fingerprint: &target, evidence: &parsed,
                formula_context: Some(&context),
                check_kind: KernelEvidenceCheckKind::ProofObligation, policy: KernelCheckPolicy::default(),
                limits: KernelEvidenceCheckLimits::default(),
            });
            if profile == "genuine" {
                assert_eq!(checked, evidence.0);
                assert_eq!(parsed.schema_version(), 1);
                assert_eq!(checked.target_vc_fingerprint(), &TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone()));
                assert_ne!(checked.target_vc_fingerprint().digest.as_slice(), original.vc_fingerprint().as_bytes());
                let metadata_before = produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let trusted_before = produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let handoff_before = produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let mut extended = handoff_before.2.clone();
                extended.push(0);
                let mut prefix_changed = handoff_before.2.clone();
                prefix_changed[0] ^= 1;
                let mut tail_changed = handoff_before.2.clone();
                *tail_changed.last_mut().unwrap() ^= 1;
                for supplied in [&[][..], &handoff_before.2[..handoff_before.2.len() - 1], &extended, &prefix_changed, &tail_changed] {
                    let supplied_before = supplied.to_vec();
                    assert_eq!(consume_ensures_inhabitation_checked_wire(
                        &source, &typed, collected.env(), &core, &request, &policy, supplied).unwrap_err(),
                        "algorithm.proof.caller_ensures_e1_inhabitation_wire_mismatch");
                    assert_eq!(supplied, supplied_before);
                }
                assert_eq!(consume_ensures_inhabitation_checked_wire(
                    &source, &typed, collected.env(), &core, &request, &policy, &handoff_before.2).unwrap(),
                    (handoff_before.0.clone(), handoff_before.1.clone()));
                for current_policy in [
                    policy.clone(),
                    policy.clone().with_kernel_evidence_formats([mizar_proof::policy::KernelEvidenceFormat::BuiltinKernelEvidence]),
                    VerifierPolicy::development(),
                    VerifierPolicy::interactive(),
                    policy.clone().with_profile_id("caller-e2-current"),
                    policy.clone().with_schema_version(policy.schema_version() + 1),
                ] {
                    let produced = produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &produced.2).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produced.2, wire);
                    let decision = mizar_proof::policy::ProofPolicyEvaluator::new(current_policy.clone())
                        .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(
                            mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                                mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)));
                    assert_eq!((&produced.0, &produced.1), (&checked, &decision));
                    assert_eq!(check_source_unary_caller_ensures_e1_inhabitation(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), produced);
                    let metadata = produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&metadata.0, &metadata.1, &metadata.2), (&checked, &decision, &wire));
                    assert_eq!(metadata.3, Some(caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy)));
                    assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), metadata);
                    let with_handoff = produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&with_handoff.0, &with_handoff.1, &with_handoff.2, &with_handoff.3),
                        (&metadata.0, &metadata.1, &metadata.2, &metadata.3));
                    assert_eq!(with_handoff.4, handoff);
                    assert!(with_handoff.4.context_identity_is_consistent());
                    let checked_context = context.context_identity().unwrap();
                    assert_eq!(with_handoff.4.context_identity_hash(), checked_context.context_identity_hash());
                    assert_eq!(with_handoff.4.canonical_hash(), checked_context.canonical_handoff_hash());
                    assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), with_handoff);
                    let trusted = produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(trusted.0.kernel_acceptance(),
                        &caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy));
                    let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                        mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.trusted_kernel_evidence(),
                        &mizar_proof::selection::TrustedKernelEvidence::from_policy_input(&input).unwrap());
                    assert_eq!(trusted.0.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
                    assert_eq!(trusted.0.kernel_evidence_origin(), mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.accepted_evidence_hash(), input.accepted_evidence_hash().unwrap());
                    assert_eq!(trusted.1, wire);
                    assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), trusted);
                }
                assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), metadata_before);
                assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), handoff_before);
                assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), trusted_before);
            } else {
                assert_eq!(checked.status(), KernelCheckStatus::Rejected, "{profile}");
            }
        }
    }
    assert_eq!((source, typed, symbols.clone(), core, request, policy), before);
    }
}

#[test]
fn unary_caller_ensures_single_valuedness_evidence_checks_genuine_source() {
    use mizar_checker::type_checker::check_source_unary_child_call;
    use mizar_kernel::checker::{KernelCheckStatus, KernelEvidenceCheckKind};
    use mizar_proof::{policy::{CandidatePolicyClass, VerifierPolicy}, status::{
        SourceUnaryCallerE1SingleValuednessAssociation,
        check_source_unary_caller_ensures_e1_single_valuedness,
    }};
    for (source_skip, package, module, formal, actual, child, caller_name, flags, trivia) in [
        (0, "unary-child", "single_valuedness_evidence", "a", "b", "child", "caller", [false, false], " "),
        (1, "unary-child", "single_valuedness_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "single_valuedness_evidence", "a", "b", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "single_valuedness_evidence", "formal", "actual", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "single_valuedness_evidence", "same", "same", "child", "caller", [false, false], " "),
        (0, "other-package", "single_valuedness_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "other_module", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "single_valuedness_evidence", "a", "b", "renamed", "caller", [false, false], " "),
        (0, "unary-child", "single_valuedness_evidence", "a", "b", "child", "renamed", [false, false], " "),
        (0, "unary-child", "single_valuedness_evidence", "a", "b", "child", "caller", [true, false], " "),
        (0, "unary-child", "single_valuedness_evidence", "a", "b", "child", "caller", [false, true], " "),
        (0, "unary-child", "single_valuedness_evidence", "input", "arg", "renamed", "outer", [true, false], "\n:: clause trivia\n"),
        (0, "unary-child", "single_valuedness_evidence", "same", "same", "inner", "outer", [false, true], " "),
        (0, "unary-child", "single_valuedness_evidence", "a", "b", "child", "caller", [true, true], " "),
    ] {
        let flag = |yes| if yes { "terminating " } else { "" };
        let text = format!("definition let {formal} be object; {}algorithm {child}({formal}) -> object do return {formal}; end; end;{trivia}definition let {actual} be object; {}algorithm {caller_name}({actual}) -> object ensures result = {actual} do return {child}({actual}); end; end;", flag(flags[0]), flag(flags[1]));
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(&text, package, module, source_skip);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let (core, request) = mizar_core::elaborator::lower_source_unary_child_call(
        &check_source_unary_child_call(&source, symbols, &typed).unwrap(),
    ).unwrap();
    let policy = VerifierPolicy::default();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone(), policy.clone());
    let raw = canonical_ensures_single(&source, &typed, symbols, &core, &request).unwrap();
    let (association, fingerprint) = consume_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let descriptor = association.descriptor().clone();
    let identity = association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request).unwrap();
    let evidence = check_source_unary_caller_ensures_e1_single_valuedness(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(evidence.0.status(), KernelCheckStatus::Accepted);
    assert_eq!(evidence.0.evidence_check_kind(), Some(KernelEvidenceCheckKind::ProofObligation));
    assert!(!evidence.0.policy_taint());
    assert!(evidence.0.used_axioms().is_empty());
    assert!(evidence.0.checked_imports().is_empty());
    assert!(evidence.0.rejections().is_empty());
    assert_eq!(evidence.1.class, CandidatePolicyClass::DischargedBuiltin);
    assert_eq!(check_source_unary_caller_ensures_e1_single_valuedness(&source, &typed, symbols, &core, &request, &policy).unwrap(), evidence);
    assert_eq!(canonical_ensures_single(&source, &typed, symbols, &core, &request).unwrap(), raw);
    assert_eq!(association.descriptor(), &descriptor);
    assert_eq!(association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request).unwrap(), identity);
    assert_eq!(SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap().descriptor(), &descriptor);
    assert_eq!(fingerprint, policy.policy_fingerprint());
    // Independent oracle: each source return reduces separately; equality composes them.
    // Build the processed proposition literally, using Formula's canonical encoder.
    {
        use mizar_core::{control_flow::ObligationHandoffId, core_ir::{CoreNodeRef, CoreSourceRef,
            CoreTermKind, CoreVarId, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus}};
        use mizar_kernel::{certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
            checker::*, clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
            formula_evidence::{Formula, FormulaEvidenceParseContext, parse_formula_evidence},
            rejection::TargetVcFingerprint};
        use mizar_session::SessionIdAllocator;
        use mizar_vc::{kernel_evidence_handoff::*, vc_ir::*};
        let (original, slice) = identity.clone().unwrap();
        let caller = core.algorithms().get(request.caller).unwrap();
        let flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller];
        let guard = caller.params[0].ty_guard.unwrap();
        let maximum = core.algorithms().iter().flat_map(|(_, a)| a.params.iter().chain(a.result.iter()))
            .map(|b| b.var.index()).chain(core.terms().iter().filter_map(|(_, t)| {
                if let CoreTermKind::Var(v) = t.kind { Some(v.index()) } else { None }
            })).max().unwrap();
        let input = VcProgramValue { var: caller.params[0].var, definition: None };
        let result = VcProgramValue { var: CoreVarId::new(maximum + 1), definition: None };
        let other = VcProgramValue { var: CoreVarId::new(maximum + 2), definition: None };
        assert_ne!(input.var, result.var);
        assert_ne!(input.var, other.var);
        assert_ne!(result.var, other.var);
        let callee_flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.callee];
        for returned in [result, other] {
            let target = (request.caller, flow, caller.statements[0], (input.var, None), (returned.var, None));
            let conclusion = [(returned.var, None), (input.var, None)];
            assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
                target, returned.var, conclusion, &[guard]), Some(1));
            assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
                target, returned.var, [conclusion[1], conclusion[0]], &[guard]), None);
            assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
                target, input.var, conclusion, &[guard]), None);
            assert_eq!(check_unary_caller_return_postcondition_schema(&core, &request, callee_flow,
                target, returned.var, conclusion, &[]), None);
        }
        let context = LocalContext::try_new(vec![
            ContextEntry { id: ContextEntryId::new(0), sort_key: "unary-caller-e2-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact, formula: Some(VcFormulaRef::Core(guard)), provenance: vec![] },
            ContextEntry { id: ContextEntryId::new(1), sort_key: "unary-caller-e2-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration { var: result.var, role: "result".into() }, formula: None, provenance: vec![] },
            ContextEntry { id: ContextEntryId::new(2), sort_key: "unary-child-result-0002".into(),
                kind: ContextEntryKind::BinderDeclaration { var: other.var, role: "result".into() }, formula: None, provenance: vec![] },
        ], vec![]).unwrap();
        assert_eq!(descriptor.0, context);
        let reference = |id| VcFormulaRef::Generated(VcGeneratedFormulaId::new(id));
        let generated_formulas = [
            VcGeneratedFormulaShape::ProgramEquals { left: result, right: input },
            VcGeneratedFormulaShape::ProgramEquals { left: other, right: input },
            VcGeneratedFormulaShape::And(vec![reference(0), reference(1)]),
            VcGeneratedFormulaShape::ProgramEquals { left: result, right: other },
            VcGeneratedFormulaShape::Implies { premise: reference(2), conclusion: reference(3) },
        ].into_iter().enumerate().map(|(index, shape)| VcGeneratedFormula {
            id: VcGeneratedFormulaId::new(index), kind: VcGeneratedFormulaKind::SplitGoal,
            shape, provenance: vec![],
        }).collect();
        let provenance = format!("source-unary-caller-ensures-e1-single-valuedness-evidence-v1;original={original:?};slice={:?}", slice.fingerprint());
        let row = VcProvenance { phase: VcProvenancePhase::Generator, key: provenance.clone().into(), core: None };
        let vc = VcId::new(0);
        let handoff_id = ObligationHandoffId::new(0);
        let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}", mizar_session::lower_hex(original.obligation_fingerprint().as_bytes()))).unwrap();
        let parts = VcSetParts {
            schema_version: VcSchemaVersion::new("vc-v1"), snapshot,
            source: mizar_session::InMemorySessionIdAllocator::new().next_source_id(snapshot).unwrap(),
            module: VcModuleRef::new(format!("package={}:{};module={}:{}",
                core.module_id().package().as_str().len(), core.module_id().package().as_str(),
                core.module_id().path().as_str().len(), core.module_id().path().as_str())),
            generated_formulas,
            vcs: vec![VcIr {
                id: vc, kind: VcKind::AlgorithmE1SingleValuedness,
                source: VcSourceRef { primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(request.caller), kind: GeneratedOriginKind::TypePredicate,
                    key: original.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-return-single-valuedness".into(),
                }), related: vec![] },
                seed: SeedVcRef { handoff: handoff_id },
                anchor: ObligationAnchor {
                    owner: AnchorOwner::Algorithm(request.caller), kind: VcKind::AlgorithmE1SingleValuedness,
                    local_path: LocalProofOrProgramPath::new(original.obligation_anchor().as_str()), label: None,
                    semantic_origin: NormalizedSemanticOrigin::new("checked-unary-caller-return-single-valuedness"),
                    source_range: None, provenance: vec![row.clone()],
                    source_shape_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed source shape") },
                    canonical_goal_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed goal") },
                    canonical_context_hash: HashMarker::Available(original.local_context_fingerprint()),
                    generation_schema_version: GenerationSchemaVersion::new("unary-caller-ensures-e1-single-valuedness-evidence-v1"),
                    completeness: AnchorCompleteness::Incomplete { missing: vec![AnchorIngredient::SourceShapeHash, AnchorIngredient::CanonicalGoalHash] },
                },
                local_context: context, premises: vec![], goal: reference(4), proof_hint: None,
                status: VcStatus::Open, provenance: vec![row],
            }],
            seed_accounting: vec![SeedAccounting { handoff: handoff_id,
                origin: SeedOriginRef::FlowDerived { flow, algorithm: request.caller },
                seed_status: ObligationSeedStatus::Active, mapping: SeedVcMapping::One { vc } }],
        };
        let atom = |kind: SymbolKind, symbol: u32, variables: &[u32]| {
            let formula = Formula::Atom(Atom::new(SymbolKey::new(kind, symbol),
                variables.iter().map(|id| Term::Variable(VariableId(*id))).collect()));
            let mut wire = vec![1, if kind == SymbolKind::Equality { 3 } else { 4 }];
            wire.extend(symbol.to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            for id in variables { wire.push(1); wire.extend(id.to_be_bytes()); }
            (formula, wire)
        };
        let symbols = [KernelManifestEntry { entry_id: 0, payload: vec![3, 0, 0, 0, 0] },
            KernelManifestEntry { entry_id: 1, payload: vec![4, 0, 0, 0, 1] }];
        // Fixed independent schema-2 symmetry and schema-3 transitivity wire literals.
        let instances = ["00000001020000000001000000020100000000",
            "000000020300000000010000000101000000000100000002"].map(|literal| {
                literal.as_bytes().as_chunks::<2>().0.iter()
                    .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>()
            });
        for profile in ["genuine", "wrong first equality", "wrong second equality", "missing symmetry", "missing transitivity", "wrong result", "wrong context", "wrong target"] {
            let processed = VcSet::try_new(parts.clone()).unwrap();
            let guard_atom = atom(SymbolKind::BuiltinRelation, 1, &[0]);
            let first = atom(SymbolKind::Equality, 0, &[if profile == "wrong first equality" { 3 } else { 1 }, 0]);
            let second = atom(SymbolKind::Equality, 0, &[if profile == "wrong second equality" { 3 } else { 2 }, 0]);
            let conclusion = atom(SymbolKind::Equality, 0, &[1, if profile == "wrong result" { 3 } else { 2 }]);
            let mut goal_wire = vec![4, 0, 0, 0, 2, 2, 3, 0, 0, 0, 2];
            goal_wire.extend(&first.1);
            goal_wire.extend(&second.1);
            goal_wire.extend(&conclusion.1);
            let goal_formula = Formula::Or(vec![Formula::Not(Box::new(Formula::And(vec![first.0, second.0]))), conclusion.0]);
            let formulas = [(VcFormulaRef::Core(guard), guard_atom), (reference(4), (goal_formula, goal_wire))]
                .into_iter().map(|(formula_ref, (formula, formula_bytes))| KernelFormulaPayload {
                    formula_ref, projection: KernelFormulaProjection {
                        formula_fingerprint: KernelEvidenceFingerprint { algorithm_id: 2, digest: formula.canonical_hash_input().unwrap() },
                        formula_bytes, provenance_payload: provenance.as_bytes().to_vec(),
                    },
                }).collect::<Vec<_>>();
            let variables = (0u32..if matches!(profile, "wrong first equality" | "wrong second equality" | "wrong result") { 4 } else { 3 })
                .map(|id| KernelManifestEntry { entry_id: id, payload: id.to_be_bytes().to_vec() }).collect::<Vec<_>>();
            let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
                vc_set: &processed, vc, goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
                kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
                symbol_manifest: &symbols, variable_manifest: &variables, formula_payloads: &formulas,
                imported_formula_payloads: &[], substitutions: &[], formula_context: None, discharge_output: None,
            }).unwrap();
            let fp = handoff.canonical_evidence().target_vc();
            let mut target = TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone());
            let mut parse = FormulaEvidenceParseContext::v1(Fingerprint::new(fp.algorithm_id, fp.digest.clone()),
                KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject));
            parse.accepted_schema_versions.insert(2);
            let names = instances.iter().enumerate()
                .filter(|(index, _)| !matches!((profile, *index), ("missing symmetry", 0) | ("missing transitivity", 1)))
                .map(|(_, instance)| instance.clone()).collect::<Vec<_>>();
            let wire = handoff.encode_local_evidence(Some(&names)).unwrap();
            let parsed = parse_formula_evidence(&wire, &parse).unwrap();
            let entries = handoff.context_identity().entries().iter().map(|entry| {
                let mizar_vc::kernel_evidence_handoff::KernelContextIdentitySource::LocalHypothesis { local_context_id } = entry.source() else { panic!("only input guard") };
                let VcFormulaRef::Core(id) = entry.producer_formula_ref() else { panic!("Core input guard") };
                let fp = entry.formula_fingerprint();
                mizar_kernel::checker::KernelContextIdentityEntry::new(
                    mizar_kernel::checker::KernelContextIdentitySource::LocalHypothesis { local_context_id },
                    entry.formula_id(), Fingerprint::new(fp.algorithm_id, fp.digest.clone()), KernelFormulaProducerRef::Core(id))
            }).collect();
            let mut context_hash = *handoff.context_identity_hash().as_bytes();
            if profile == "wrong context" { context_hash[0] ^= 1; }
            let context = FormulaEvidenceContext::with_context_identity(Some(context_hash.to_vec()),
                vec![], vec![], Some(mizar_kernel::checker::KernelContextIdentityPayload::new(target.clone(),
                    handoff.canonical_hash(), mizar_session::Hash::from_bytes(context_hash), entries)), ImportedFactContextLimits::default()).unwrap();
            if profile == "wrong target" { target.digest[0] ^= 1; }
            let checked = check_kernel_evidence(KernelEvidenceCheckInput {
                target_vc_fingerprint: &target, evidence: &parsed,
                formula_context: Some(&context),
                check_kind: KernelEvidenceCheckKind::ProofObligation, policy: KernelCheckPolicy::default(),
                limits: KernelEvidenceCheckLimits::default(),
            });
            if profile == "genuine" {
                assert_eq!(checked, evidence.0);
                assert_eq!(parsed.schema_version(), 2);
                assert_eq!(checked.target_vc_fingerprint(), &TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone()));
                assert_ne!(checked.target_vc_fingerprint().digest.as_slice(), original.vc_fingerprint().as_bytes());
                let metadata_before = produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let trusted_before = produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let handoff_before = produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let mut extended = handoff_before.2.clone();
                extended.push(0);
                let mut prefix_changed = handoff_before.2.clone();
                prefix_changed[0] ^= 1;
                let mut tail_changed = handoff_before.2.clone();
                *tail_changed.last_mut().unwrap() ^= 1;
                for supplied in [&[][..], &handoff_before.2[..handoff_before.2.len() - 1], &extended, &prefix_changed, &tail_changed] {
                    let supplied_before = supplied.to_vec();
                    assert_eq!(consume_ensures_single_checked_wire(
                        &source, &typed, collected.env(), &core, &request, &policy, supplied).unwrap_err(),
                        "algorithm.proof.caller_ensures_e1_single_valuedness_wire_mismatch");
                    assert_eq!(supplied, supplied_before);
                }
                assert_eq!(consume_ensures_single_checked_wire(
                    &source, &typed, collected.env(), &core, &request, &policy, &handoff_before.2).unwrap(),
                    (handoff_before.0.clone(), handoff_before.1.clone()));
                for current_policy in [
                    policy.clone(),
                    policy.clone().with_kernel_evidence_formats([mizar_proof::policy::KernelEvidenceFormat::BuiltinKernelEvidence]),
                    VerifierPolicy::development(),
                    VerifierPolicy::interactive(),
                    policy.clone().with_profile_id("caller-e2-current"),
                    policy.clone().with_schema_version(policy.schema_version() + 1),
                ] {
                    let produced = produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &produced.2).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produced.2, wire);
                    let decision = mizar_proof::policy::ProofPolicyEvaluator::new(current_policy.clone())
                        .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(
                            mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                                mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)));
                    assert_eq!((&produced.0, &produced.1), (&checked, &decision));
                    assert_eq!(check_source_unary_caller_ensures_e1_single_valuedness(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), produced);
                    let metadata = produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&metadata.0, &metadata.1, &metadata.2), (&checked, &decision, &wire));
                    assert_eq!(metadata.3, Some(caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy)));
                    assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), metadata);
                    let with_handoff = produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&with_handoff.0, &with_handoff.1, &with_handoff.2, &with_handoff.3),
                        (&metadata.0, &metadata.1, &metadata.2, &metadata.3));
                    assert_eq!(with_handoff.4, handoff);
                    assert!(with_handoff.4.context_identity_is_consistent());
                    let checked_context = context.context_identity().unwrap();
                    assert_eq!(with_handoff.4.context_identity_hash(), checked_context.context_identity_hash());
                    assert_eq!(with_handoff.4.canonical_hash(), checked_context.canonical_handoff_hash());
                    assert_eq!(produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), with_handoff);
                    let trusted = produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(trusted.0.kernel_acceptance(),
                        &caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy));
                    let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                        mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.trusted_kernel_evidence(),
                        &mizar_proof::selection::TrustedKernelEvidence::from_policy_input(&input).unwrap());
                    assert_eq!(trusted.0.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
                    assert_eq!(trusted.0.kernel_evidence_origin(), mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.accepted_evidence_hash(), input.accepted_evidence_hash().unwrap());
                    assert_eq!(trusted.1, wire);
                    assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), trusted);
                }
                assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), metadata_before);
                assert_eq!(produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), handoff_before);
                assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), trusted_before);
            } else {
                assert_eq!(checked.status(), KernelCheckStatus::Rejected, "{profile}");
            }
        }
    }
    assert_eq!((source, typed, symbols.clone(), core, request, policy), before);
    }
}

#[test]
fn unary_caller_ensures_typing_evidence_checks_genuine_source() {
    use mizar_checker::type_checker::check_source_unary_child_call;
    use mizar_kernel::checker::{KernelCheckStatus, KernelEvidenceCheckKind};
    use mizar_proof::{policy::{CandidatePolicyClass, VerifierPolicy}, status::{
        SourceUnaryCallerE1TypingAssociation,
        check_source_unary_caller_ensures_e1_typing,
    }};
    for (source_skip, package, module, formal, actual, child, caller_name, flags, trivia) in [
        (0, "unary-child", "typing_evidence", "a", "b", "child", "caller", [false, false], " "),
        (1, "unary-child", "typing_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "typing_evidence", "a", "b", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "typing_evidence", "formal", "actual", "child", "caller", [false, false], "\n:: clause trivia\n"),
        (0, "unary-child", "typing_evidence", "same", "same", "child", "caller", [false, false], " "),
        (0, "other-package", "typing_evidence", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "other_module", "a", "b", "child", "caller", [false, false], " "),
        (0, "unary-child", "typing_evidence", "a", "b", "renamed", "caller", [false, false], " "),
        (0, "unary-child", "typing_evidence", "a", "b", "child", "renamed", [false, false], " "),
        (0, "unary-child", "typing_evidence", "a", "b", "child", "caller", [true, false], " "),
        (0, "unary-child", "typing_evidence", "a", "b", "child", "caller", [false, true], " "),
        (0, "unary-child", "typing_evidence", "input", "arg", "renamed", "outer", [true, false], "\n:: clause trivia\n"),
        (0, "unary-child", "typing_evidence", "same", "same", "inner", "outer", [false, true], " "),
        (0, "unary-child", "typing_evidence", "a", "b", "child", "caller", [true, true], " "),
    ] {
        let flag = |yes| if yes { "terminating " } else { "" };
        let text = format!("definition let {formal} be object; {}algorithm {child}({formal}) -> object do return {formal}; end; end;{trivia}definition let {actual} be object; {}algorithm {caller_name}({actual}) -> object ensures result = {actual} do return {child}({actual}); end; end;", flag(flags[0]), flag(flags[1]));
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(&text, package, module, source_skip);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let (core, request) = mizar_core::elaborator::lower_source_unary_child_call(
        &check_source_unary_child_call(&source, symbols, &typed).unwrap(),
    ).unwrap();
    let policy = VerifierPolicy::default();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone(), policy.clone());
    let raw = canonical_ensures_typing(&source, &typed, symbols, &core, &request).unwrap();
    let (association, fingerprint) = consume_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let descriptor = association.descriptor().clone();
    let identity = association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request).unwrap();
    let evidence = check_source_unary_caller_ensures_e1_typing(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(evidence.0.status(), KernelCheckStatus::Accepted);
    assert_eq!(evidence.0.evidence_check_kind(), Some(KernelEvidenceCheckKind::ProofObligation));
    assert!(!evidence.0.policy_taint());
    assert!(evidence.0.used_axioms().is_empty());
    assert!(evidence.0.checked_imports().is_empty());
    assert!(evidence.0.rejections().is_empty());
    assert_eq!(evidence.1.class, CandidatePolicyClass::DischargedBuiltin);
    assert_eq!(check_source_unary_caller_ensures_e1_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(), evidence);
    assert_eq!(canonical_ensures_typing(&source, &typed, symbols, &core, &request).unwrap(), raw);
    assert_eq!(association.descriptor(), &descriptor);
    assert_eq!(association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request).unwrap(), identity);
    assert_eq!(SourceUnaryCallerE1TypingAssociation::from_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap().descriptor(), &descriptor);
    assert_eq!(fingerprint, policy.policy_fingerprint());
    // Independent oracle: the source body gives r=a; object(a) is the only guard.
    // Build the processed proposition literally, using Formula's canonical encoder.
    {
        use mizar_core::{control_flow::ObligationHandoffId, core_ir::{CoreNodeRef, CoreSourceRef,
            CoreTermKind, CoreVarId, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus}};
        use mizar_kernel::{certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
            checker::*, clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
            formula_evidence::{Formula, FormulaEvidenceParseContext, parse_formula_evidence},
            rejection::TargetVcFingerprint};
        use mizar_session::SessionIdAllocator;
        use mizar_vc::{kernel_evidence_handoff::*, vc_ir::*};
        let (original, slice) = identity.clone().unwrap();
        let caller = core.algorithms().get(request.caller).unwrap();
        let flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller];
        let guard = caller.params[0].ty_guard.unwrap();
        let maximum = core.algorithms().iter().flat_map(|(_, a)| a.params.iter().chain(a.result.iter()))
            .map(|b| b.var.index()).chain(core.terms().iter().filter_map(|(_, t)| {
                if let CoreTermKind::Var(v) = t.kind { Some(v.index()) } else { None }
            })).max().unwrap();
        let input = VcProgramValue { var: caller.params[0].var, definition: None };
        let result = VcProgramValue { var: CoreVarId::new(maximum + 1), definition: None };
        assert_ne!(input.var, result.var);
        let context = LocalContext::try_new(vec![
            ContextEntry { id: ContextEntryId::new(0), sort_key: "unary-caller-e2-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact, formula: Some(VcFormulaRef::Core(guard)), provenance: vec![] },
            ContextEntry { id: ContextEntryId::new(1), sort_key: "unary-caller-e2-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration { var: result.var, role: "result".into() }, formula: None, provenance: vec![] },
        ], vec![]).unwrap();
        assert_eq!(descriptor.0, context);
        let reference = |id| VcFormulaRef::Generated(VcGeneratedFormulaId::new(id));
        let generated_formulas = [
            VcGeneratedFormulaShape::ProgramEquals { left: result, right: input },
            VcGeneratedFormulaShape::ProgramTypePredicate { subject: result, ty: "object".into() },
            VcGeneratedFormulaShape::Implies { premise: reference(0), conclusion: reference(1) },
        ].into_iter().enumerate().map(|(index, shape)| VcGeneratedFormula {
            id: VcGeneratedFormulaId::new(index), kind: VcGeneratedFormulaKind::SplitGoal,
            shape, provenance: vec![],
        }).collect();
        let provenance = format!("source-unary-caller-ensures-e1-typing-evidence-v1;original={original:?};slice={:?}", slice.fingerprint());
        let row = VcProvenance { phase: VcProvenancePhase::Generator, key: provenance.clone().into(), core: None };
        let vc = VcId::new(0);
        let handoff_id = ObligationHandoffId::new(0);
        let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}", mizar_session::lower_hex(original.obligation_fingerprint().as_bytes()))).unwrap();
        let parts = VcSetParts {
            schema_version: VcSchemaVersion::new("vc-v1"), snapshot,
            source: mizar_session::InMemorySessionIdAllocator::new().next_source_id(snapshot).unwrap(),
            module: VcModuleRef::new(format!("package={}:{};module={}:{}",
                core.module_id().package().as_str().len(), core.module_id().package().as_str(),
                core.module_id().path().as_str().len(), core.module_id().path().as_str())),
            generated_formulas,
            vcs: vec![VcIr {
                id: vc, kind: VcKind::AlgorithmE1Typing,
                source: VcSourceRef { primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(request.caller), kind: GeneratedOriginKind::TypePredicate,
                    key: original.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-return-typing".into(),
                }), related: vec![] },
                seed: SeedVcRef { handoff: handoff_id },
                anchor: ObligationAnchor {
                    owner: AnchorOwner::Algorithm(request.caller), kind: VcKind::AlgorithmE1Typing,
                    local_path: LocalProofOrProgramPath::new(original.obligation_anchor().as_str()), label: None,
                    semantic_origin: NormalizedSemanticOrigin::new("checked-unary-caller-return-typing"),
                    source_range: None, provenance: vec![row.clone()],
                    source_shape_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed source shape") },
                    canonical_goal_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed goal") },
                    canonical_context_hash: HashMarker::Available(original.local_context_fingerprint()),
                    generation_schema_version: GenerationSchemaVersion::new("unary-caller-ensures-e1-typing-evidence-v1"),
                    completeness: AnchorCompleteness::Incomplete { missing: vec![AnchorIngredient::SourceShapeHash, AnchorIngredient::CanonicalGoalHash] },
                },
                local_context: context, premises: vec![], goal: reference(2), proof_hint: None,
                status: VcStatus::Open, provenance: vec![row],
            }],
            seed_accounting: vec![SeedAccounting { handoff: handoff_id,
                origin: SeedOriginRef::FlowDerived { flow, algorithm: request.caller },
                seed_status: ObligationSeedStatus::Active, mapping: SeedVcMapping::One { vc } }],
        };
        let atom = |kind: SymbolKind, symbol: u32, variables: &[u32]| {
            let formula = Formula::Atom(Atom::new(SymbolKey::new(kind, symbol),
                variables.iter().map(|id| Term::Variable(VariableId(*id))).collect()));
            let mut wire = vec![1, if kind == SymbolKind::Equality { 3 } else { 4 }];
            wire.extend(symbol.to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            wire.extend((variables.len() as u32).to_be_bytes());
            for id in variables { wire.push(1); wire.extend(id.to_be_bytes()); }
            (formula, wire)
        };
        let symbols = [KernelManifestEntry { entry_id: 0, payload: vec![3, 0, 0, 0, 0] },
            KernelManifestEntry { entry_id: 1, payload: vec![4, 0, 0, 0, 1] }];
        // Schema-5 predicate congruence, encoded independently as a fixed wire literal.
        let congruence = "000000010500000000040000000100000001000000010100000001000000010100000000";
        let congruence = congruence.as_bytes().as_chunks::<2>().0.iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
        for profile in ["genuine", "missing guard", "wrong guard", "wrong equality", "missing congruence", "wrong congruence", "wrong result", "wrong goal", "wrong context", "wrong target"] {
            let mut changed = parts.clone();
            if profile == "missing guard" {
                let mut binder = changed.vcs[0].local_context.entries()[1].clone();
                binder.id = ContextEntryId::new(0);
                changed.vcs[0].local_context = LocalContext::try_new(vec![binder], vec![]).unwrap();
            }
            let processed = VcSet::try_new(changed).unwrap();
            let guard_atom = atom(SymbolKind::BuiltinRelation, 1, &[if profile == "wrong guard" { 2 } else { 0 }]);
            let equality = atom(SymbolKind::Equality, 0, &[1, if profile == "wrong equality" { 1 } else { 0 }]);
            let typed_result = atom(SymbolKind::BuiltinRelation, 1, &[if profile == "wrong result" { 2 } else { 1 }]);
            let mut goal_wire = vec![4, 0, 0, 0, 2, 2];
            goal_wire.extend(&equality.1);
            goal_wire.extend(&typed_result.1);
            let mut goal_formula = Formula::Or(vec![Formula::Not(Box::new(equality.0)), typed_result.0.clone()]);
            if profile == "wrong goal" { goal_formula = typed_result.0; goal_wire = typed_result.1; }
            let formulas = [(VcFormulaRef::Core(guard), guard_atom), (reference(2), (goal_formula, goal_wire))]
                .into_iter().filter(|(id, _)| profile != "missing guard" || *id != VcFormulaRef::Core(guard))
                .map(|(formula_ref, (formula, formula_bytes))| KernelFormulaPayload {
                    formula_ref, projection: KernelFormulaProjection {
                        formula_fingerprint: KernelEvidenceFingerprint { algorithm_id: 2, digest: formula.canonical_hash_input().unwrap() },
                        formula_bytes, provenance_payload: provenance.as_bytes().to_vec(),
                    },
                }).collect::<Vec<_>>();
            let variables = (0u32..if matches!(profile, "wrong guard" | "wrong result") { 3 } else { 2 })
                .map(|id| KernelManifestEntry { entry_id: id, payload: id.to_be_bytes().to_vec() }).collect::<Vec<_>>();
            let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
                vc_set: &processed, vc, goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
                kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
                symbol_manifest: &symbols, variable_manifest: &variables, formula_payloads: &formulas,
                imported_formula_payloads: &[], substitutions: &[], formula_context: None, discharge_output: None,
            }).unwrap();
            let fp = handoff.canonical_evidence().target_vc();
            let mut target = TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone());
            let mut parse = FormulaEvidenceParseContext::v1(Fingerprint::new(fp.algorithm_id, fp.digest.clone()),
                KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject));
            parse.accepted_schema_versions.insert(2);
            let mut names = if profile == "missing congruence" { vec![] } else { vec![congruence.clone()] };
            if profile == "wrong congruence" { *names[0].last_mut().unwrap() = 1; }
            let wire = handoff.encode_local_evidence(Some(&names)).unwrap();
            let parsed = parse_formula_evidence(&wire, &parse).unwrap();
            let entries = handoff.context_identity().entries().iter().map(|entry| {
                let mizar_vc::kernel_evidence_handoff::KernelContextIdentitySource::LocalHypothesis { local_context_id } = entry.source() else { panic!("only input guard") };
                let VcFormulaRef::Core(id) = entry.producer_formula_ref() else { panic!("Core input guard") };
                let fp = entry.formula_fingerprint();
                mizar_kernel::checker::KernelContextIdentityEntry::new(
                    mizar_kernel::checker::KernelContextIdentitySource::LocalHypothesis { local_context_id },
                    entry.formula_id(), Fingerprint::new(fp.algorithm_id, fp.digest.clone()), KernelFormulaProducerRef::Core(id))
            }).collect();
            let mut context_hash = *handoff.context_identity_hash().as_bytes();
            if profile == "wrong context" { context_hash[0] ^= 1; }
            let context = FormulaEvidenceContext::with_context_identity(Some(context_hash.to_vec()),
                vec![], vec![], Some(mizar_kernel::checker::KernelContextIdentityPayload::new(target.clone(),
                    handoff.canonical_hash(), mizar_session::Hash::from_bytes(context_hash), entries)), ImportedFactContextLimits::default()).unwrap();
            if profile == "wrong target" { target.digest[0] ^= 1; }
            let checked = check_kernel_evidence(KernelEvidenceCheckInput {
                target_vc_fingerprint: &target, evidence: &parsed,
                formula_context: Some(&context),
                check_kind: KernelEvidenceCheckKind::ProofObligation, policy: KernelCheckPolicy::default(),
                limits: KernelEvidenceCheckLimits::default(),
            });
            if profile == "genuine" {
                assert_eq!(checked, evidence.0);
                assert_eq!(parsed.schema_version(), 2);
                assert_eq!(checked.target_vc_fingerprint(), &TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone()));
                assert_ne!(checked.target_vc_fingerprint().digest.as_slice(), original.vc_fingerprint().as_bytes());
                let metadata_before = produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let trusted_before = produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let handoff_before = produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
                let mut extended = handoff_before.2.clone();
                extended.push(0);
                let mut prefix_changed = handoff_before.2.clone();
                prefix_changed[0] ^= 1;
                let mut tail_changed = handoff_before.2.clone();
                *tail_changed.last_mut().unwrap() ^= 1;
                for supplied in [&[][..], &handoff_before.2[..handoff_before.2.len() - 1], &extended, &prefix_changed, &tail_changed] {
                    let supplied_before = supplied.to_vec();
                    assert_eq!(consume_ensures_typing_checked_wire(
                        &source, &typed, collected.env(), &core, &request, &policy, supplied).unwrap_err(),
                        "algorithm.proof.caller_ensures_e1_typing_wire_mismatch");
                    assert_eq!(supplied, supplied_before);
                }
                assert_eq!(consume_ensures_typing_checked_wire(
                    &source, &typed, collected.env(), &core, &request, &policy, &handoff_before.2).unwrap(),
                    (handoff_before.0.clone(), handoff_before.1.clone()));
                for current_policy in [
                    policy.clone(),
                    policy.clone().with_kernel_evidence_formats([mizar_proof::policy::KernelEvidenceFormat::BuiltinKernelEvidence]),
                    VerifierPolicy::development(),
                    VerifierPolicy::interactive(),
                    policy.clone().with_profile_id("caller-e2-current"),
                    policy.clone().with_schema_version(policy.schema_version() + 1),
                ] {
                    let produced = produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &produced.2).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produced.2, wire);
                    let decision = mizar_proof::policy::ProofPolicyEvaluator::new(current_policy.clone())
                        .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(
                            mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                                mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)));
                    assert_eq!((&produced.0, &produced.1), (&checked, &decision));
                    assert_eq!(check_source_unary_caller_ensures_e1_typing(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(),
                        (produced.0.clone(), produced.1.clone()));
                    assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), produced);
                    let metadata = produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&metadata.0, &metadata.1, &metadata.2), (&checked, &decision, &wire));
                    assert_eq!(metadata.3, Some(caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy)));
                    assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), metadata);
                    let with_handoff = produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!((&with_handoff.0, &with_handoff.1, &with_handoff.2, &with_handoff.3),
                        (&metadata.0, &metadata.1, &metadata.2, &metadata.3));
                    assert_eq!(with_handoff.4, handoff);
                    assert!(with_handoff.4.context_identity_is_consistent());
                    let checked_context = context.context_identity().unwrap();
                    assert_eq!(with_handoff.4.context_identity_hash(), checked_context.context_identity_hash());
                    assert_eq!(with_handoff.4.canonical_hash(), checked_context.canonical_handoff_hash());
                    assert_eq!(produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), with_handoff);
                    let trusted = produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap();
                    assert_eq!(trusted.0.kernel_acceptance(),
                        &caller_ensures_metadata_oracle(&handoff, parsed.schema_version(), &checked, &current_policy));
                    let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked,
                        mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.trusted_kernel_evidence(),
                        &mizar_proof::selection::TrustedKernelEvidence::from_policy_input(&input).unwrap());
                    assert_eq!(trusted.0.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
                    assert_eq!(trusted.0.kernel_evidence_origin(), mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(trusted.0.accepted_evidence_hash(), input.accepted_evidence_hash().unwrap());
                    assert_eq!(trusted.1, wire);
                    assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap(), trusted);
                }
                assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), metadata_before);
                assert_eq!(produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), handoff_before);
                assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), trusted_before);
            } else {
                assert_eq!(checked.status(), KernelCheckStatus::Rejected, "{profile}");
            }
        }
    }
    assert_eq!((source, typed, symbols.clone(), core, request, policy), before);
    }
}

#[test]
fn unary_call_identities_match_independent_canonical_and_raw_slice_oracles() {
    use mizar_artifact::store::{
        CanonicalHashDomain, CanonicalJson as J, HashClass, SchemaVersion,
    };
    use mizar_checker::type_checker::check_source_unary_child_call;
    use mizar_core::elaborator::lower_source_unary_child_call;
    use mizar_proof::{policy::VerifierPolicy, status::{NativeUnaryChildCallExistential, SourceUnaryCallerE4Association, SourceUnaryCallerE1InhabitationAssociation}};
    use mizar_session::{Hash, bridge_fingerprint_hash, lower_hex};
    use mizar_vc::{
        dependency_slice::{
            DependencyEntryClass as E, DependencySliceCompleteness as C,
            DependencyUnknownFamily as U,
        },
        vc_ir::{VcId, VcKind, VcStatus},
    };
    let text = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object do return child(b); end; end;";
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(text, "unary-child", "identity", 0);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let (core, request) = lower_source_unary_child_call(
        &check_source_unary_child_call(&source, symbols, &typed).unwrap(),
    ).unwrap();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone());
    assert_eq!(check_single_valuedness(&source, &typed, symbols, &core, &request).unwrap(), single_valuedness(&source, &typed, symbols, &core, &request).unwrap());
    assert_eq!(check_single_schema(&source, &typed, symbols, &core, &request).unwrap(), (single_valuedness(&source, &typed, symbols, &core, &request).unwrap(), 1));
    let mut child_identity = None;
    let mut caller_e4_identity = None;
    let mut caller_e1_identity = None;
    let mut caller_typing_identity = None;
    for profile in ["source-unary-child", "source-unary-caller-e4", "source-unary-caller-e1-inhabitation", "source-unary-caller-e1-typing", "source-unary-caller-e1-single-valuedness"] {
        let caller_profile = profile == "source-unary-caller-e4";
        let inhabitation_profile = profile == "source-unary-caller-e1-inhabitation";
        let typing_profile = profile == "source-unary-caller-e1-typing";
        let single_profile = profile == "source-unary-caller-e1-single-valuedness";
        // Each oracle is fixed before its corresponding identity API is called. Owner data comes
        // directly from the source environment; all semantic relationships are literal.
        let owners = ["child", "caller"].map(|spelling| {
            let entry = symbols.symbols().iter().find(|entry| entry.primary_spelling() == spelling).unwrap();
            ["unary-child", "identity", entry.namespace().as_str(), spelling,
                "algorithm", "public", "false"]
        });
        let frame = |component: &str, fields: &[&[u8]]| {
            let mut bytes = format!("mizar-vc/{profile}/{component}/v1\0").into_bytes();
            for field in fields {
                bytes.extend_from_slice(&u32::try_from(field.len()).unwrap().to_be_bytes());
                bytes.extend_from_slice(field);
            }
            bytes
        };
        let mut definition_fields = owners.iter().flatten().map(|field| field.as_bytes()).collect::<Vec<_>>();
        definition_fields.push(b"callee.parameter=p0;callee.result=r0;callee.return=p0;caller.parameter=p1;caller.result=r1;caller.return=Apply(callee,p1)");
        let definition = frame("definition", &definition_fields);
        let goal = frame("goal", &[
            &definition,
            if single_profile { b"forall caller-result-1,caller-result-2.((returns(caller,caller-parameter,caller-result-1)&returns(caller,caller-parameter,caller-result-2))->caller-result-1=caller-result-2)" } else if typing_profile { b"forall caller-result.(returns(caller,caller-parameter,caller-result)->object(caller-result))" } else if inhabitation_profile { b"exists caller-result.object(caller-result)" } else if caller_profile { b"exists caller-result.returns(caller,caller-parameter,caller-result)" } else { b"exists child-result.returns(callee,caller-parameter,child-result)" },
            b"caller-parameter",
        ]);
        let context = if single_profile {
            frame("context", &[b"object(caller-parameter)", b"caller-result-1:result", b"caller-result-2:result"])
        } else {
            frame("context", &[b"object(caller-parameter)", if caller_profile || inhabitation_profile || typing_profile { b"caller-result:result" } else { b"child-result:result" }])
        };
        let expected_goal = bridge_fingerprint_hash(&format!("mizar-vc/{profile}/goal/v1"), &goal);
        let expected_context = bridge_fingerprint_hash(&format!("mizar-vc/{profile}/context/v1"), &context);
        let vc = frame("vc", &[if single_profile { b"unary-caller-e1-single-valuedness" } else if typing_profile { b"unary-caller-e1-result-typing" } else if inhabitation_profile { b"unary-caller-e1-object-inhabitation" } else if caller_profile { b"unary-caller-e4-existential" } else { b"unary-child-existential" }, expected_goal.as_bytes(), expected_context.as_bytes()]);
        let expected_vc = bridge_fingerprint_hash(&format!("mizar-vc/{profile}/vc/v1"), &vc);
        let entries = [
            (E::LocalContext, format!("{profile}:context"), lower_hex(&context)),
            (E::GeneratedFormula, format!("{profile}:goal"), lower_hex(&goal)),
            (E::Definition, format!("{profile}:definition"), lower_hex(&definition)),
        ];
        let unknowns = [
            (U::DischargeEvidence, format!("{profile}:evidence"), if single_profile { "raw source unary caller E1 single-valuedness identity omits policy-approved evidence" } else if typing_profile { "raw source unary caller E1 typing identity omits policy-approved evidence" } else if inhabitation_profile { "raw source unary caller E1 inhabitation identity omits policy-approved evidence" } else if caller_profile { "raw source unary caller E4 identity omits policy-approved evidence" } else { "raw source unary child identity omits native evidence" }),
            (U::UpstreamPayload, format!("{profile}:footprint"), if single_profile { "source unary caller E1 single-valuedness dependency footprint is not collected" } else if typing_profile { "source unary caller E1 typing dependency footprint is not collected" } else if inhabitation_profile { "source unary caller E1 inhabitation dependency footprint is not collected" } else if caller_profile { "source unary caller E4 dependency footprint is not collected" } else { "source unary child dependency footprint is not collected" }),
        ];
        let kind = if single_profile { VcKind::AlgorithmE1SingleValuedness } else if typing_profile { VcKind::AlgorithmE1Typing } else if inhabitation_profile { VcKind::AlgorithmE1ResultInhabitation } else { VcKind::AlgorithmE4NormalReturn };
        let mut slice_payload = format!("dependency-slice-fingerprint-v1\nschema-version: mizar-vc-dependency-slice-v1\nkind: {kind:?}\nstatus: Open\ncompleteness: IncompleteUncacheable\n[entries]\n");
        for (class, _, payload) in &entries {
            slice_payload.push_str(&format!("{class:?}\t{payload}\n"));
        }
        slice_payload.push_str("[unknowns]\n");
        for (family, _, reason) in &unknowns {
            slice_payload.push_str(&format!("{family:?}\t{reason}\n"));
        }
        // Existing raw-slice fingerprint v1, independently applied to the literal
        // expected entries and unknowns rather than any returned slice fields.
        let mut lanes = [0x6d_69_7a_61_72_2d_76_63_u64, 0x64_65_70_2d_73_6c_69_63,
            0x65_2d_66_69_6e_67_65_72, 0x70_72_69_6e_74_2d_76_31];
        for (index, byte) in slice_payload.bytes().enumerate() {
            let lane = index % 4;
            lanes[lane] ^= u64::from(byte).wrapping_add(0x9e37_79b9_7f4a_7c15)
                .wrapping_add((index as u64).rotate_left(lane as u32 + 1));
            lanes[lane] = lanes[lane].rotate_left(11 + lane as u32).wrapping_mul(0x1000_0000_01b3);
        }
        lanes[0] ^= slice_payload.len() as u64;
        lanes[1] ^= (slice_payload.len() as u64).rotate_left(17);
        lanes[2] ^= lanes[0].rotate_left(7);
        lanes[3] ^= lanes[1].rotate_left(13);
        let mut bytes = [0; Hash::BYTE_LEN];
        for (chunk, lane) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(lanes) {
            chunk.copy_from_slice(&lane.to_be_bytes());
        }
        let expected_slice = Hash::from_bytes(bytes);
        let anchor = format!("{profile}-candidate-anchor-v1:{}", lower_hex(expected_vc.as_bytes()));
        let obligation = J::object([
            ("obligation_anchor", J::string(&anchor)),
            ("vc_fingerprint", J::string(lower_hex(expected_vc.as_bytes()))),
            ("canonical_goal_hash", J::string(lower_hex(expected_goal.as_bytes()))),
            ("local_context_fingerprint", J::string(lower_hex(expected_context.as_bytes()))),
            ("vc_local_dependency_slice_fingerprint", J::string(lower_hex(expected_slice.as_bytes()))),
        ]).unwrap();
        let expected_obligation = CanonicalHashDomain::new(
            HashClass::Interface, format!("mizar-proof/{profile}/obligation"), SchemaVersion::new(1, 0),
        ).hash(&obligation, &[]);
        let policy = VerifierPolicy::default();
        let descriptor_before = mizar_vc::generator::generate_source_unary_child_call_existential_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        let (_, retained) = mizar_vc::generator::check_source_unary_child_call_existential_result(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        let retained_before = (retained.target(), retained.witness(), retained.context().to_vec(), retained.checker_schema_version());
        let caller_e4 = mizar_vc::generator::generate_source_unary_child_call_caller_e4_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_ne!(caller_e4.1[0], descriptor_before.1[0]);
        let native = NativeUnaryChildCallExistential::from_source(
            &source, &typed, symbols, &core, &request, &policy,
        ).unwrap();
        let caller = SourceUnaryCallerE4Association::from_source(&source, &typed, symbols, &core, &request).unwrap();
        let caller_before = (caller.request().clone(), caller.descriptor().clone(), caller.result().target(), caller.result().witness(), caller.result().context().to_vec(), caller.result().checker_schema_version());
        let inhabitation = SourceUnaryCallerE1InhabitationAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
        let e1_before = (inhabitation.descriptor().clone(), inhabitation.result().binder(), inhabitation.result().context().to_vec(), inhabitation.result().checker_schema_version());
        let caller_typing = mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!(caller_typing.0, caller_e4.0);
        assert_eq!(caller_typing.1[0], caller_e4.1[0]);
        assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap(), caller_typing);
        assert!(mizar_kernel::checker::check_unary_caller_return_typing(
            &core, &request, retained.target().1, caller.result().target(), inhabitation.result().binder(),
            ((inhabitation.result().binder(), None), "object"), retained.context(),
        ));
        assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
            &source, &typed, symbols, &core, &request,
        ).unwrap(), (caller_typing.clone(), mizar_kernel::checker::check_unary_caller_return_typing_schema(
            &core, &request, retained.target().1, caller.result().target(), inhabitation.result().binder(),
            ((inhabitation.result().binder(), None), "object"), retained.context(),
        ).unwrap()));
        let (typing, association_schema) = mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source_with_schema(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!((typing.descriptor().clone(), association_schema), mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
            &source, &typed, symbols, &core, &request,
        ).unwrap());
        assert_eq!(typing.descriptor(), &caller_typing);
        let (consumed_typing, fingerprint) = consume_typing(&source, &typed, symbols, &core, &request, &policy).unwrap();
        assert_eq!(fingerprint, policy.policy_fingerprint());
        assert_eq!(consumed_typing.request(), &request);
        assert_eq!(consumed_typing.descriptor(), &caller_typing);
        assert_eq!(consumed_typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap());
        let native_typing = NativeTyping::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
        for _ in 0..2 {
            assert!(native_typing.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        }
        assert_eq!(caller_typing.1.len(), 4);
        let single = SingleAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
        let single_before = single.descriptor().clone();
        assert_eq!(single_before.1.len(), 6);
        let raw = if single_profile { canonical_caller_single(&source, &typed, symbols, &core, &request) } else if typing_profile { canonical_caller_typing(&source, &typed, symbols, &core, &request) } else if inhabitation_profile { canonical_caller_e1(&source, &typed, symbols, &core, &request) } else if caller_profile { canonical_caller_e4(&source, &typed, symbols, &core, &request) } else { canonical_unary_child(&source, &typed, symbols, &core, &request) }.unwrap();
        assert_eq!((raw.0, raw.1, raw.2), (expected_vc, expected_goal, expected_context));
        let (identity, slice) = if single_profile {
            single.obligation_identity(&source, &typed, symbols, &core, &request)
        } else if typing_profile {
            typing.obligation_identity(&source, &typed, symbols, &core, &request)
        } else if inhabitation_profile {
            inhabitation.obligation_identity(&source, &typed, symbols, &core, &request)
        } else if caller_profile {
            caller.obligation_identity(&source, &typed, symbols, &core, &request)
        } else {
            native.obligation_identity(&source, &typed, symbols, &core, &request, &policy)
        }.unwrap().unwrap();
        if single_profile {
            let native_single = NativeSingle::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
            for _ in 0..2 {
                assert!(native_single.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
                assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), (identity.clone(), slice.clone()));
            }
            let (consumed_single, fingerprint) = consume_single(&source, &typed, symbols, &core, &request, &policy).unwrap();
            assert_eq!(fingerprint, policy.policy_fingerprint());
            assert_eq!(consumed_single.request(), &request);
            assert_eq!(consumed_single.descriptor(), &single_before);
            assert_eq!(consumed_single.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), (identity.clone(), slice.clone()));
            assert_ne!(Some(&identity), child_identity.as_ref());
            assert_ne!(Some(&identity), caller_e4_identity.as_ref());
            assert_ne!(Some(&identity), caller_e1_identity.as_ref());
            assert_ne!(Some(&identity), caller_typing_identity.as_ref());
        } else if typing_profile {
            caller_typing_identity = Some(identity.clone());
            for _ in 0..2 {
                assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), (identity.clone(), slice.clone()));
            }
            assert_ne!(Some(&identity), child_identity.as_ref());
            assert_ne!(Some(&identity), caller_e4_identity.as_ref());
            assert_ne!(Some(&identity), caller_e1_identity.as_ref());
        } else if inhabitation_profile {
            caller_e1_identity = Some(identity.clone());
            let native_e1 = mizar_proof::status::NativeUnaryCallerE1Inhabitation::from_source(
                &source, &typed, symbols, &core, &request, &policy,
            ).unwrap();
            for _ in 0..2 {
                assert_eq!(native_e1.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), (identity.clone(), slice.clone()));
            }
            assert_ne!(Some(&identity), child_identity.as_ref());
            assert_ne!(Some(&identity), caller_e4_identity.as_ref());
        } else if caller_profile {
            caller_e4_identity = Some(identity.clone());
            assert_ne!(Some(&identity), child_identity.as_ref());
            let native_caller = mizar_proof::status::NativeUnaryCallerE4Existential::from_source(
                &source, &typed, symbols, &core, &request, &policy,
            ).unwrap();
            for _ in 0..2 {
                assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), (identity.clone(), slice.clone()));
            }
            let (consumed, fingerprint) = mizar_proof::status::consume_source_unary_caller_e4_existential(
                &source, &typed, symbols, &core, &request, &policy,
            ).unwrap();
            assert_eq!(fingerprint, policy.policy_fingerprint());
            assert_eq!(consumed.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), (identity.clone(), slice.clone()));
        } else {
            child_identity = Some(identity.clone());
        }
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap(), caller_typing);
        assert_eq!(typing.request(), &request);
        assert_eq!(typing.descriptor(), &caller_typing);
        assert_eq!(single.descriptor(), &single_before);
        assert_eq!(single_valuedness(&source, &typed, symbols, &core, &request).unwrap(), single_before);
        assert_eq!(slice, raw.3);
        assert_eq!(identity.obligation_id(), anchor);
        assert_eq!(identity.obligation_anchor().as_str(), anchor);
        assert_eq!(identity.obligation_fingerprint(), expected_obligation);
        assert_eq!(identity.vc_fingerprint(), expected_vc);
        assert_eq!(identity.local_context_fingerprint(), expected_context);
        assert_eq!(identity.dependency_slice_fingerprint(), expected_slice);
        assert_eq!(slice.fingerprint().hash(), expected_slice);
        assert_eq!(slice.vc(), VcId::new(0));
        assert_eq!(slice.kind(), &kind);
        assert_eq!(slice.status(), &VcStatus::Open);
        assert_eq!(slice.completeness(), C::IncompleteUncacheable);
        assert!(!slice.is_complete());
        assert!(slice.requires_cache_miss());
        assert_eq!(slice.entries().iter().map(|entry| (entry.class(), entry.local_key(), entry.payload())).collect::<Vec<_>>(), entries.iter().map(|(class, key, payload)| (*class, key.as_str(), payload.as_str())).collect::<Vec<_>>());
        assert_eq!(slice.unknowns().iter().map(|unknown| (unknown.family(), unknown.local_key(), unknown.reason())).collect::<Vec<_>>(), unknowns.iter().map(|(family, key, reason)| (*family, key.as_str(), *reason)).collect::<Vec<_>>());
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_existential_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap(), descriptor_before);
        assert_eq!((retained.target(), retained.witness(), retained.context().to_vec(), retained.checker_schema_version()), retained_before);
        assert!(std::ptr::eq(retained.core(), &core));
        assert!(core.generated().is_empty() && core.proofs().is_empty() && core.obligation_seeds().is_empty());
        assert_eq!((caller.request().clone(), caller.descriptor().clone(), caller.result().target(), caller.result().witness(), caller.result().context().to_vec(), caller.result().checker_schema_version()), caller_before);
        assert!(std::ptr::eq(caller.result().core(), &core));
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_inhabitation_request(&source, &typed, symbols, &core, &request).unwrap(), e1_before.0);
        assert_eq!((inhabitation.descriptor().clone(), inhabitation.result().binder(), inhabitation.result().context().to_vec(), inhabitation.result().checker_schema_version()), e1_before);
        assert!(std::ptr::eq(inhabitation.result().core(), &core));
    }
    assert_eq!((source, typed, symbols.clone(), core, request), before);
}

#[test]
fn unary_call_identities_normalize_binders_and_track_semantic_owners() {
    use mizar_checker::type_checker::check_source_unary_child_call;
    use mizar_core::elaborator::lower_source_unary_child_call;
    use mizar_proof::{policy::VerifierPolicy, status::{NativeUnaryCallerE4Existential, NativeUnaryChildCallExistential, SourceUnaryCallerE4Association, SourceUnaryCallerE1InhabitationAssociation}};
    let mut baseline = None;
    for (package, module, callee, caller, formal, actual, flags, trivia, invariant) in [
        ("unary-child", "identity", "child", "caller", "a", "b", [false, false], " ", true),
        ("unary-child", "identity", "child", "caller", "formal", "actual", [false, false], "\n:: trivia\n", true),
        ("unary-child", "identity", "child", "caller", "same", "same", [false, false], " ", true),
        ("other-package", "identity", "child", "caller", "a", "b", [false, false], " ", false),
        ("unary-child", "other", "child", "caller", "a", "b", [false, false], " ", false),
        ("unary-child", "identity", "renamed", "caller", "a", "b", [false, false], " ", false),
        ("unary-child", "identity", "child", "renamed", "a", "b", [false, false], " ", false),
        ("unary-child", "identity", "child", "caller", "a", "b", [true, false], " ", false),
        ("unary-child", "identity", "child", "caller", "a", "b", [false, true], " ", false),
    ] {
        let flag = |yes| if yes { "terminating " } else { "" };
        let text = format!("definition let {formal} be object; {}algorithm {callee}({formal}) -> object do return {formal}; end; end;{trivia}definition let {actual} be object; {}algorithm {caller}({actual}) -> object do return {callee}({actual}); end; end;", flag(flags[0]), flag(flags[1]));
        let (source, nodes, collected, _) = source_registration_formula_inputs(&text, package, module, 0);
        let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
        let symbols = collected.env();
        let (core, request) = lower_source_unary_child_call(
            &check_source_unary_child_call(&source, symbols, &typed).unwrap(),
        ).unwrap();
        let raw = canonical_unary_child(&source, &typed, symbols, &core, &request).unwrap();
        let policy = VerifierPolicy::default();
        let native = NativeUnaryChildCallExistential::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let identity = native.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap();
        assert_eq!(identity.1, raw.3);
        let caller = SourceUnaryCallerE4Association::from_source(&source, &typed, symbols, &core, &request).unwrap();
        let caller_raw = canonical_caller_e4(&source, &typed, symbols, &core, &request).unwrap();
        let caller_identity = caller.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(caller_identity.1, caller_raw.3);
        let e1_raw = canonical_caller_e1(&source, &typed, symbols, &core, &request).unwrap();
        let inhabitation = SourceUnaryCallerE1InhabitationAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
        let e1_identity = inhabitation.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(e1_identity.1, e1_raw.3);
        let typing_raw = canonical_caller_typing(&source, &typed, symbols, &core, &request).unwrap();
        let typing = mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
        let typing_identity = typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(typing_identity.1, typing_raw.3);
        let single_raw = canonical_caller_single(&source, &typed, symbols, &core, &request).unwrap();
        let single = SingleAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
        let single_identity = single.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(single_identity.1, single_raw.3);
        let native_single = NativeSingle::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let native_typing = NativeTyping::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let native_caller = NativeUnaryCallerE4Existential::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let native_e1 = mizar_proof::status::NativeUnaryCallerE1Inhabitation::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
        for _ in 0..2 {
            assert_eq!(canonical_caller_single(&source, &typed, symbols, &core, &request).unwrap(), single_raw);
            assert_eq!(single.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), single_identity);
            assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), single_identity);
            assert_eq!(canonical_caller_typing(&source, &typed, symbols, &core, &request).unwrap(), typing_raw);
            assert_eq!(typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), typing_identity);
            assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), typing_identity);
            assert_eq!(canonical_caller_e1(&source, &typed, symbols, &core, &request).unwrap(), e1_raw);
            assert_eq!(inhabitation.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), e1_identity);
            assert_eq!(native_e1.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), e1_identity);
            assert_eq!(canonical_caller_e4(&source, &typed, symbols, &core, &request).unwrap(), caller_raw);
            assert_eq!(caller.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), caller_identity);
            assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), caller_identity);
            assert_eq!(canonical_unary_child(&source, &typed, symbols, &core, &request).unwrap(), raw);
            assert_eq!(native.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), identity);
        }
        let (original_raw, original_identity, original_caller_raw, original_caller_identity, original_e1_raw, original_e1_identity, original_typing_raw, original_typing_identity, original_single_raw, original_single_identity) = baseline.get_or_insert_with(|| (raw.clone(), identity.clone(), caller_raw.clone(), caller_identity.clone(), e1_raw.clone(), e1_identity.clone(), typing_raw.clone(), typing_identity.clone(), single_raw.clone(), single_identity.clone()));
        if invariant {
            assert_eq!(&single_raw, original_single_raw);
            assert_eq!(&single_identity, original_single_identity);
            assert_eq!(&typing_raw, original_typing_raw);
            assert_eq!(&typing_identity, original_typing_identity);
            assert_eq!(&e1_raw, original_e1_raw);
            assert_eq!(&e1_identity, original_e1_identity);
            assert_eq!(&caller_raw, original_caller_raw);
            assert_eq!(&caller_identity, original_caller_identity);
            assert_eq!(&raw, original_raw);
            assert_eq!(&identity, original_identity);
        } else {
            assert_ne!(single_raw.0, original_single_raw.0);
            assert_ne!(single_raw.1, original_single_raw.1);
            assert_eq!(single_raw.2, original_single_raw.2);
            assert_ne!(single_raw.3.fingerprint(), original_single_raw.3.fingerprint());
            assert_ne!(&single_identity.0, &original_single_identity.0);
            assert_ne!(typing_raw.0, original_typing_raw.0);
            assert_ne!(typing_raw.1, original_typing_raw.1);
            assert_eq!(typing_raw.2, original_typing_raw.2);
            assert_ne!(typing_raw.3.fingerprint(), original_typing_raw.3.fingerprint());
            assert_ne!(&typing_identity.0, &original_typing_identity.0);
            assert_ne!(e1_raw.0, original_e1_raw.0);
            assert_ne!(e1_raw.1, original_e1_raw.1);
            assert_eq!(e1_raw.2, original_e1_raw.2);
            assert_ne!(e1_raw.3.fingerprint(), original_e1_raw.3.fingerprint());
            assert_ne!(&e1_identity.0, &original_e1_identity.0);
            assert_ne!(caller_raw.0, original_caller_raw.0);
            assert_ne!(caller_raw.1, original_caller_raw.1);
            assert_eq!(caller_raw.2, original_caller_raw.2);
            assert_ne!(caller_raw.3.fingerprint(), original_caller_raw.3.fingerprint());
            assert_ne!(&caller_identity.0, &original_caller_identity.0);
            assert_ne!(raw.0, original_raw.0);
            assert_ne!(raw.1, original_raw.1);
            assert_eq!(raw.2, original_raw.2);
            assert_ne!(raw.3.fingerprint(), original_raw.3.fingerprint());
            assert_ne!(&identity.0, &original_identity.0);
        }
        assert!(core.generated().is_empty() && core.proofs().is_empty() && core.obligation_seeds().is_empty());
        assert!(raw.3.requires_cache_miss());
        assert!(caller_raw.3.requires_cache_miss());
        assert!(e1_raw.3.requires_cache_miss());
        assert!(typing_raw.3.requires_cache_miss());
        assert!(single_raw.3.requires_cache_miss());
    }
}

#[test]
fn unary_caller_ensures_genuine_source_preserves_result_and_parameter() {
    use mizar_proof::status::NativeUnaryCallerE1Inhabitation as NativeE1;
    use mizar_proof::status::SourceUnaryCallerE1TypingAssociation as TypingAssociation;
    use mizar_proof::status::{SourceUnaryCallerE4Association as E4Association,
        NativeUnaryCallerE4Existential as NativeE4, consume_source_unary_caller_e4_existential as consume_e4};
    use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson as J, HashClass, SchemaVersion};
    use mizar_proof::status::SourceUnaryCallerE2Association as E2Association;
    use mizar_proof::status::SourceUnaryCallerE1InhabitationAssociation as E1Association;
    use mizar_proof::policy::{KernelEvidenceFormat as Format, VerifierPolicy as Policy};
    use mizar_checker::type_checker::{TermReference, check_source_algorithm_types, check_source_unary_child_call};
    use mizar_core::{
        core_ir::{CoreAlgorithmStmtKind, CoreFormulaKind, CoreProvenance, CoreProvenancePhase, CoreSourceAnchor, CoreTermKind},
        elaborator::{lower_source_algorithms, lower_source_unary_child_call},
    };
    use mizar_session::{Hash, SourceRange, bridge_fingerprint_hash, lower_hex};
    use mizar_vc::dependency_slice::{DependencyEntryClass as E, DependencySliceCompleteness as C, DependencyUnknownFamily as U};
    use mizar_vc::{generator::{generate_source_unary_child_call_caller_e2_request as generate,
        generate_source_unary_child_call_caller_ensures_e4_request as generate_e4,
        generate_source_unary_child_call_caller_ensures_e1_inhabitation_request as generate_e1,
        generate_source_unary_child_call_caller_ensures_e1_typing_request as generate_typing,
        generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request as generate_single,
        check_source_unary_child_call_caller_ensures_e1_single_valuedness_request as check_single,
        check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema as check_single_schema,
        check_source_unary_child_call_caller_ensures_e1_typing_request as check_typing,
        check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema as check_typing_schema,
        check_source_unary_child_call_caller_ensures_e1_inhabitation_result as check_e1,
        check_source_unary_child_call_caller_ensures_e4_result as check_e4},
        vc_ir::{ContextEntry, ContextEntryId, ContextEntryKind, LocalContext, QuantifierKind,
            VcFormulaRef, VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind,
            VcGeneratedFormulaShape as Shape, VcProgramValue}};

    let mut baseline = None;
    let mut evidence_target = None;
    let mut e2_evidence_target = None;
    let mut e4_evidence_target = None;
    let mut single_evidence_target = None;
    let mut inhabitation_evidence_target = None;
    let mut prerequisite_wire_baseline = None;
    let mut prerequisite_cross_wire_refused = [false; 4];
    let mut checked_wire_baseline = None;
    let mut cross_wire_refused = false;
    for (source_skip, package, module, formal, actual, child, caller_name, flags, trivia, equivalent) in [
        (0, "unary-child", "caller_ensures", "a", "b", "child", "caller", [false, false], " ", true),
        (1, "unary-child", "caller_ensures", "a", "b", "child", "caller", [false, false], " ", true),
        (0, "unary-child", "caller_ensures", "a", "b", "child", "caller", [false, false], "\n:: clause trivia\n", true),
        (0, "unary-child", "caller_ensures", "formal", "actual", "child", "caller", [false, false], "\n:: clause trivia\n", true),
        (0, "unary-child", "caller_ensures", "same", "same", "child", "caller", [false, false], " ", true),
        (0, "other-package", "caller_ensures", "a", "b", "child", "caller", [false, false], " ", false),
        (0, "unary-child", "other_module", "a", "b", "child", "caller", [false, false], " ", false),
        (0, "unary-child", "caller_ensures", "a", "b", "renamed", "caller", [false, false], " ", false),
        (0, "unary-child", "caller_ensures", "a", "b", "child", "renamed", [false, false], " ", false),
        (0, "unary-child", "caller_ensures", "a", "b", "child", "caller", [true, false], " ", false),
        (0, "unary-child", "caller_ensures", "a", "b", "child", "caller", [false, true], " ", false),
        (0, "unary-child", "caller_ensures", "input", "arg", "renamed", "outer", [true, false], "\n:: clause trivia\n", false),
        (0, "unary-child", "caller_ensures", "same", "same", "inner", "outer", [false, true], " ", false),
        (0, "unary-child", "caller_ensures", "a", "b", "child", "caller", [true, true], " ", false),
    ] {
        let flag = |yes| if yes { "terminating " } else { "" };
        let clause = format!("result = {actual}");
        let text = format!("definition let {formal} be object; {}algorithm {child}({formal}) -> object do return {formal}; end; end;{trivia}definition let {actual} be object; {}algorithm {caller_name}({actual}) -> object ensures {clause} do return {child}({actual}); end; end;", flag(flags[0]), flag(flags[1]));
        let (source, nodes, collected, _) =
            source_registration_formula_inputs(&text, package, module, source_skip);
        let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
        let before = (source.clone(), typed.clone(), collected.env().clone());
        let checked = check_source_unary_child_call(&source, collected.env(), &typed).unwrap();
        let checks = checked.algorithms();
        let inference = checks[1].inference();
        assert_eq!(checks[0].inference().formulas().len(), 0);
        assert_eq!((inference.terms().len(), inference.formulas().len()), (4, 1));
        let formula = inference.formulas().iter().next().unwrap().1;
        let range = |start, len| SourceRange { source_id: source.source_id(), start, end: start + len };
        assert_eq!(formula.source_range, range(text.find(&clause).unwrap(), clause.len()));
        assert_eq!(formula.terms.len(), 2);
        let mut bindings = Vec::new();
        for (ordinal, site) in formula.terms.iter().enumerate() {
            let term = inference.terms().iter().find(|(_, t)| &t.site == site).unwrap().1;
            let Some(TermReference::Binding(binding)) = term.reference else { panic!("authenticated operand binding") };
            bindings.push(binding);
            let entry = inference.type_entries().get(term.type_entry).unwrap();
            let mizar_checker::typed_ast::TypeEntryActual::Known(ty) = entry.actual else { panic!("object type") };
            assert_eq!(inference.normalized_types().get(ty).unwrap().head,
                mizar_checker::type_checker::TypeHeadRef::BuiltinObject);
            assert_eq!(checks[1].bindings().bindings().get(binding).unwrap().type_site,
                mizar_checker::binding_env::BindingTypeSite::Source(if ordinal == 0 {
                    range(text.rfind("-> object").unwrap() + 3, 6)
                } else { range(text.rfind("be object").unwrap() + 3, 6) }));
        }
        assert_ne!(bindings[0], bindings[1]);
        let (core, request) = lower_source_unary_child_call(&checked).unwrap();
        let inputs_before = (core.clone(), request.clone());
        let e2 = generate(&source, &typed, collected.env(), &core, &request).unwrap();
        let e4 = generate_e4(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let (checked_e4, checked_return) = check_e4(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let e4_association = E4Association::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let (consumed_e4, e4_fingerprint) = consume_ensures_e4(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
        let native_ensures_e4 = NativeE4::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
        let native_ensures_e1 = NativeE1::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
        let native_ensures_typing = NativeTyping::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
        let native_ensures_single = NativeSingle::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
        assert!(native_ensures_e4.adopt_original_request_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap());
        assert!(native_ensures_e1.adopt_original_request_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap());
        assert!(native_ensures_typing.adopt_original_request_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap());
        assert!(native_ensures_single.adopt_original_request_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap());
        assert!(accept_ensures_e1(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap());
        assert!(accept_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap());
        assert_eq!(consumed_e4.request(), e4_association.request());
        assert_eq!(consumed_e4.descriptor(), e4_association.descriptor());
        assert_eq!(e4_fingerprint, Policy::default().policy_fingerprint());
        assert!(std::ptr::eq(consumed_e4.result().core(), &core));
        assert_eq!(consumed_e4.result().target(), checked_return.target());
        assert_eq!(consumed_e4.result().witness(), checked_return.witness());
        assert_eq!(consumed_e4.result().context(), checked_return.context());
        assert_eq!(consumed_e4.result().checker_schema_version(), checked_return.checker_schema_version());
        assert_eq!(e4_association.request(), &request);
        assert_eq!(e4_association.descriptor(), &e4);
        assert!(e4_association.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
        assert!(std::ptr::eq(e4_association.result().core(), &core));
        assert_eq!(e4_association.result().target(), checked_return.target());
        assert_eq!(e4_association.result().witness(), checked_return.witness());
        assert_eq!(e4_association.result().context(), checked_return.context());
        assert_eq!(e4_association.result().checker_schema_version(), checked_return.checker_schema_version());
        assert_eq!(checked_e4, e4);
        assert!(std::ptr::eq(checked_return.core(), &core));
        assert_eq!(e4.0, e2.0);
        assert_eq!(e4.1[0], e2.1[0]);
        assert_eq!(e4.1[1], VcGeneratedFormula { id: VcGeneratedFormulaId::new(1),
            kind: VcGeneratedFormulaKind::SplitGoal,
            shape: Shape::Quantified { kind: QuantifierKind::Exists,
                binders: vec![ContextEntryId::new(1)], body: VcFormulaRef::Generated(VcGeneratedFormulaId::new(0)) },
            provenance: vec![] });
        assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request(
            &source, &typed, collected.env(), &core, &request).unwrap(), e2);
        let caller = core.algorithms().get(request.caller).unwrap();
        let guard = caller.params[0].ty_guard.unwrap();
        let CoreFormulaKind::TypePred { subject, ref ty } = core.formulas().get(guard).unwrap().kind else { panic!("caller object guard") };
        assert_eq!(ty.as_str(), "object");
        assert_eq!(core.terms().get(subject).unwrap().kind, CoreTermKind::Var(caller.params[0].var));
        let maximum = core.algorithms().iter().flat_map(|(_, a)| a.params.iter().chain(a.result.iter()))
            .map(|b| b.var.index()).chain(core.terms().iter().filter_map(|(_, t)| {
                if let CoreTermKind::Var(v) = t.kind { Some(v.index()) } else { None }
            })).max().unwrap();
        let result = VcProgramValue { var: mizar_core::core_ir::CoreVarId::new(maximum + 1), definition: None };
        let prior_products = (e2.clone(), e4.clone());
        let e1 = generate_e1(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let products_before_typing = (e2.clone(), e4.clone(), e1.clone());
        let typing = generate_typing(&source, &typed, collected.env(), &core, &request).unwrap();
        assert_eq!((e2.clone(), e4.clone(), e1.clone()), products_before_typing);
        let mut projected_typing = e2.clone();
        projected_typing.1[1].shape = Shape::ProgramTypePredicate { subject: result, ty: "object".into() };
        assert_eq!(typing, projected_typing);
        assert_eq!(check_typing(&source, &typed, collected.env(), &core, &request).unwrap(), typing);
        let typing_association = TypingAssociation::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let (schema_typing, typing_schema) = TypingAssociation::from_source_with_ensures_and_schema(
            &source, &typed, collected.env(), &core, &request).unwrap();
        assert_eq!(schema_typing.request(), typing_association.request());
        assert_eq!(schema_typing.descriptor(), typing_association.descriptor());
        let (consumed_typing, typing_fingerprint) = consume_ensures_typing(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
        assert_eq!(typing_fingerprint, Policy::default().policy_fingerprint());
        assert_eq!(consumed_typing.request(), &request);
        assert_eq!(consumed_typing.descriptor(), &typing);
        assert!(consumed_typing.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
        assert_eq!((schema_typing.descriptor().clone(), typing_schema),
            check_typing_schema(&source, &typed, collected.env(), &core, &request).unwrap());
        assert!(schema_typing.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
        assert_eq!(typing_association.request(), &request);
        assert_eq!(typing_association.descriptor(), &typing);
        assert!(typing_association.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
        let (checked_e1, checked_inhabitation) = check_e1(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let e1_association = E1Association::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap();
        assert_eq!(e1_association.request(), &request);
        assert_eq!(e1_association.descriptor(), &e1);
        assert!(e1_association.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
        assert!(std::ptr::eq(e1_association.result().core(), &core));
        assert_eq!(e1_association.result().binder(), checked_inhabitation.binder());
        assert_eq!(e1_association.result().context(), checked_inhabitation.context());
        assert_eq!(e1_association.result().checker_schema_version(), checked_inhabitation.checker_schema_version());
        assert_eq!(checked_e1, e1);
        assert!(std::ptr::eq(checked_inhabitation.core(), &core));
        assert_eq!(checked_inhabitation.binder(), result.var);
        assert_eq!(checked_inhabitation.context(), &[guard]);
        assert_eq!(checked_inhabitation.checker_schema_version(), 1);
        assert_ne!(e1.2, request.application);
        assert_eq!((e2.clone(), e4.clone()), prior_products);
        let input = VcProgramValue { var: caller.params[0].var, definition: None };
        let expected_context = LocalContext::try_new(vec![
            ContextEntry { id: ContextEntryId::new(0), sort_key: "unary-caller-e2-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact, formula: Some(VcFormulaRef::Core(guard)), provenance: vec![] },
            ContextEntry { id: ContextEntryId::new(1), sort_key: "unary-caller-e2-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration { var: result.var, role: "result".into() }, formula: None, provenance: vec![] },
        ], vec![]).unwrap();
        let reference = |id| VcFormulaRef::Generated(VcGeneratedFormulaId::new(id));
        let products_before_single = (e2.clone(), e4.clone(), e1.clone(), typing.clone());
        let single = generate_single(&source, &typed, collected.env(), &core, &request).unwrap();
        assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap(), single);
        let single_association = SingleAssociation::from_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let (schema_single, association_single_schema) = SingleAssociation::from_source_with_ensures_and_schema(
            &source, &typed, collected.env(), &core, &request).unwrap();
        assert_eq!(schema_single.request(), single_association.request());
        assert_eq!(schema_single.descriptor(), single_association.descriptor());
        let (consumed_single, single_fingerprint) = consume_ensures_single(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
        assert_eq!(single_fingerprint, Policy::default().policy_fingerprint());
        assert_eq!(consumed_single.request(), &request);
        assert_eq!(consumed_single.descriptor(), &single);
        assert!(consumed_single.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
        assert_eq!(single_association.request(), &request);
        assert_eq!(single_association.descriptor(), &single);
        assert!(single_association.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
        let [single_guard, first, second] = single.0.entries() else {
            panic!("sole caller input guard and two ordered result declarations")
        };
        assert_eq!([single_guard, first], [&expected_context.entries()[0], &expected_context.entries()[1]]);
        assert_eq!(single.0.policy_inputs(), e4.0.policy_inputs());
        let other = VcProgramValue { var: mizar_core::core_ir::CoreVarId::new(maximum + 2), definition: None };
        assert_ne!(other.var, result.var);
        assert_eq!(second.id, ContextEntryId::new(2));
        assert_ne!(second.sort_key, first.sort_key);
        assert_eq!(second.kind, ContextEntryKind::BinderDeclaration { var: other.var, role: "result".into() });
        assert!(second.formula.is_none() && second.provenance.is_empty());
        // The only premise is two caller returns on the same original actual input.
        // Fresh variables are fixed from Core slots above, independently of the producer.
        let single_shapes = [
            Shape::AlgorithmReturns { algorithm: request.caller,
                flow: mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
                statement: caller.statements[0], input, result },
            Shape::AlgorithmReturns { algorithm: request.caller,
                flow: mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
                statement: caller.statements[0], input, result: other },
            Shape::And(vec![reference(0), reference(1)]),
            Shape::ProgramEquals { left: result, right: other },
            Shape::Implies { premise: reference(2), conclusion: reference(3) },
            Shape::Quantified { kind: QuantifierKind::Forall,
                binders: vec![ContextEntryId::new(1), ContextEntryId::new(2)], body: reference(4) },
        ];
        let single_schema = mizar_kernel::checker::check_unary_caller_return_single_valuedness_schema(
            &core, &request, mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.callee],
            [result, other].map(|returned| (request.caller,
                mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
                caller.statements[0], (input.var, None), (returned.var, None))),
            [result.var, other.var], [(result.var, None), (other.var, None)], &[guard],
        ).unwrap();
        assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap(),
            (single.clone(), single_schema));
        assert_eq!((schema_single.descriptor().clone(), association_single_schema),
            (single.clone(), single_schema));
        assert_eq!(Policy::default().checker_schema_version(), single_schema);
        assert_eq!((e2.clone(), e4.clone(), e1.clone(), typing.clone()), products_before_single);
        for (index, shape) in single_shapes.into_iter().enumerate() {
            assert_eq!(single.1[index], VcGeneratedFormula { id: VcGeneratedFormulaId::new(index),
                kind: VcGeneratedFormulaKind::SplitGoal, shape, provenance: vec![] });
        }
        assert_eq!(single.1[0], e4.1[0]);
        assert_eq!(single.1[1].id, e4.1[1].id);
        assert_eq!(single.1[1].kind, e4.1[1].kind);
        assert_eq!(single.1[1].provenance, e4.1[1].provenance);
        let expected_rows = [
            Shape::AlgorithmReturns { algorithm: request.caller,
                flow: mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
                statement: request.statement, input, result },
            Shape::ProgramEquals { left: result, right: input },
            Shape::Implies { premise: reference(0), conclusion: reference(1) },
            Shape::Quantified { kind: QuantifierKind::Forall, binders: vec![ContextEntryId::new(1)], body: reference(2) },
        ];
        assert_eq!(e1, (expected_context.clone(), [
            VcGeneratedFormula { id: VcGeneratedFormulaId::new(0),
                kind: VcGeneratedFormulaKind::SplitGoal,
                shape: Shape::ProgramTypePredicate { subject: result, ty: "object".into() }, provenance: vec![] },
            VcGeneratedFormula { id: VcGeneratedFormulaId::new(1),
                kind: VcGeneratedFormulaKind::SplitGoal,
                shape: Shape::Quantified { kind: QuantifierKind::Exists,
                    binders: vec![ContextEntryId::new(1)], body: reference(0) }, provenance: vec![] },
        ], request.actual));
        let mut projected_e4 = e4.clone();
        projected_e4.1[0].shape = Shape::ProgramTypePredicate { subject: result, ty: "object".into() };
        assert_eq!((e1.0.clone(), e1.1.clone()), projected_e4);
        assert_eq!(core.terms().get(e1.2).unwrap().kind, CoreTermKind::Var(input.var));
        assert_ne!(input.var, request.formal);
        assert_ne!(input.var, request.caller_result);
        assert_eq!(e2.0, expected_context);
        assert_eq!(typing.0, expected_context);
        for (index, shape) in expected_rows.into_iter().enumerate() {
            assert_eq!(e2.1[index], VcGeneratedFormula { id: VcGeneratedFormulaId::new(index),
                kind: VcGeneratedFormulaKind::SplitGoal, shape: shape.clone(), provenance: vec![] });
            assert_eq!(typing.1[index], VcGeneratedFormula { id: VcGeneratedFormulaId::new(index),
                kind: VcGeneratedFormulaKind::SplitGoal,
                shape: if index == 1 { Shape::ProgramTypePredicate { subject: result, ty: "object".into() } } else { shape },
                provenance: vec![] });
        }
        assert_eq!(checked_return.target(), (request.caller,
            mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
            caller.statements[0], (caller.params[0].var, None), (result.var, None)));
        assert_eq!(checked_return.witness(), request.actual);
        assert_eq!(checked_return.context(), &[guard]);
        assert_eq!(checked_return.checker_schema_version(), 1);
        // Fix the complete oracle before its identity API runs. Slots and clause order
        // come from the frozen contract; no returned descriptor or hash supplies a field.
        let owners = [child, caller_name].into_iter().zip(flags).map(|(spelling, terminating)| {
            let entry = collected.env().symbols().iter().find(|entry| entry.primary_spelling() == spelling).unwrap();
            [package, module, entry.namespace().as_str(), spelling, "algorithm", "public", if terminating { "true" } else { "false" }]
        }).collect::<Vec<_>>();
        let association = E2Association::from_source(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let products = ["source-unary-caller-e2", "source-unary-caller-ensures-e4", "source-unary-caller-ensures-e1-typing", "source-unary-caller-ensures-e1-inhabitation", "source-unary-caller-ensures-e1-single-valuedness"].map(|profile| {
            let single_profile = profile == "source-unary-caller-ensures-e1-single-valuedness";
            let ensures_profile = profile == "source-unary-caller-ensures-e4";
            let typing_profile = profile == "source-unary-caller-ensures-e1-typing";
            let inhabitation_profile = profile == "source-unary-caller-ensures-e1-inhabitation";
            let frame = |component: &str, fields: &[&[u8]]| {
                let mut bytes = format!("mizar-vc/{profile}/{component}/v1\0").into_bytes();
                for field in fields {
                    bytes.extend_from_slice(&u32::try_from(field.len()).unwrap().to_be_bytes());
                    bytes.extend_from_slice(field);
                }
                bytes
            };
            let mut fields = owners.iter().flatten().map(|field| field.as_bytes()).collect::<Vec<_>>();
            fields.push(b"callee.parameter=p0;callee.result=r0;callee.return=p0;caller.parameter=p1;caller.result=r1;caller.return=Apply(callee,p1);caller.ensures=equals(caller.result,caller.parameter)");
            let definition = frame("definition", &fields);
            let goal = if single_profile {
                frame("goal", &[&definition, b"forall caller-result-1,caller-result-2.((returns(caller,caller-parameter,caller-result-1)&returns(caller,caller-parameter,caller-result-2))->caller-result-1=caller-result-2)", b"caller-parameter"])
            } else if inhabitation_profile {
                frame("goal", &[&definition, b"exists caller-result.object(caller-result)", b"caller-parameter"])
            } else if typing_profile {
                frame("goal", &[&definition, b"forall caller-result.(returns(caller,caller-parameter,caller-result)->object(caller-result))", b"caller-parameter"])
            } else if ensures_profile {
                frame("goal", &[&definition, b"exists caller-result.returns(caller,caller-parameter,caller-result)", b"caller-parameter"])
            } else {
                frame("goal", &[&definition, b"forall caller-result.(returns(caller,caller-parameter,caller-result)->equals(caller-result,caller-parameter))"])
            };
            let context = if single_profile {
                frame("context", &[b"object(caller-parameter)", b"caller-result-1:result", b"caller-result-2:result"])
            } else { frame("context", &[b"object(caller-parameter)", b"caller-result:result"]) };
            let expected_goal = bridge_fingerprint_hash(&format!("mizar-vc/{profile}/goal/v1"), &goal);
            let expected_context = bridge_fingerprint_hash(&format!("mizar-vc/{profile}/context/v1"), &context);
            let vc = frame("vc", &[if single_profile { b"unary-caller-ensures-e1-single-valuedness" } else if inhabitation_profile { b"unary-caller-ensures-e1-object-inhabitation" } else if typing_profile { b"unary-caller-ensures-e1-result-typing" } else if ensures_profile { b"unary-caller-ensures-e4-existential" } else { b"unary-caller-e2-postcondition" }, expected_goal.as_bytes(), expected_context.as_bytes()]);
            let expected_vc = bridge_fingerprint_hash(&format!("mizar-vc/{profile}/vc/v1"), &vc);
            let entries = [
                (E::LocalContext, format!("{profile}:context"), lower_hex(&context)),
                (E::GeneratedFormula, format!("{profile}:goal"), lower_hex(&goal)),
                (E::Definition, format!("{profile}:definition"), lower_hex(&definition)),
            ];
            let unknowns = [
                (U::DischargeEvidence, format!("{profile}:evidence"), if single_profile { "raw source unary caller ensures E1 single-valuedness identity omits policy-approved evidence" } else if inhabitation_profile { "raw source unary caller ensures E1 inhabitation identity omits policy-approved evidence" } else if typing_profile { "raw source unary caller ensures E1 typing identity omits policy-approved evidence" } else if ensures_profile { "raw source unary caller ensures E4 identity omits policy-approved evidence" } else { "raw source unary caller E2 identity omits policy-approved evidence" }),
                (U::UpstreamPayload, format!("{profile}:footprint"), if single_profile { "source unary caller ensures E1 single-valuedness dependency footprint is not collected" } else if inhabitation_profile { "source unary caller ensures E1 inhabitation dependency footprint is not collected" } else if typing_profile { "source unary caller ensures E1 typing dependency footprint is not collected" } else if ensures_profile { "source unary caller ensures E4 dependency footprint is not collected" } else { "source unary caller E2 dependency footprint is not collected" }),
            ];
            let kind = if single_profile { mizar_vc::vc_ir::VcKind::AlgorithmE1SingleValuedness } else if inhabitation_profile { mizar_vc::vc_ir::VcKind::AlgorithmE1ResultInhabitation } else if typing_profile { mizar_vc::vc_ir::VcKind::AlgorithmE1Typing } else if ensures_profile { mizar_vc::vc_ir::VcKind::AlgorithmE4NormalReturn } else { mizar_vc::vc_ir::VcKind::AlgorithmPostcondition };
            let mut payload = format!("dependency-slice-fingerprint-v1\nschema-version: mizar-vc-dependency-slice-v1\nkind: {kind:?}\nstatus: Open\ncompleteness: IncompleteUncacheable\n[entries]\n");
            for (class, _, value) in &entries { payload.push_str(&format!("{class:?}\t{value}\n")); }
            payload.push_str("[unknowns]\n");
            for (family, _, reason) in &unknowns { payload.push_str(&format!("{family:?}\t{reason}\n")); }
            let mut lanes = [0x6d_69_7a_61_72_2d_76_63_u64, 0x64_65_70_2d_73_6c_69_63,
                0x65_2d_66_69_6e_67_65_72, 0x70_72_69_6e_74_2d_76_31];
            for (index, byte) in payload.bytes().enumerate() {
                let lane = index % 4;
                lanes[lane] ^= u64::from(byte).wrapping_add(0x9e37_79b9_7f4a_7c15)
                    .wrapping_add((index as u64).rotate_left(lane as u32 + 1));
                lanes[lane] = lanes[lane].rotate_left(11 + lane as u32).wrapping_mul(0x1000_0000_01b3);
            }
            lanes[0] ^= payload.len() as u64;
            lanes[1] ^= (payload.len() as u64).rotate_left(17);
            lanes[2] ^= lanes[0].rotate_left(7);
            lanes[3] ^= lanes[1].rotate_left(13);
            let mut bytes = [0; Hash::BYTE_LEN];
            for (chunk, lane) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(lanes) { chunk.copy_from_slice(&lane.to_be_bytes()); }
            let expected_slice = Hash::from_bytes(bytes);
            let anchor = format!("{profile}-candidate-anchor-v1:{}", lower_hex(expected_vc.as_bytes()));
            let obligation = J::object([
                ("obligation_anchor", J::string(&anchor)),
                ("vc_fingerprint", J::string(lower_hex(expected_vc.as_bytes()))),
                ("canonical_goal_hash", J::string(lower_hex(expected_goal.as_bytes()))),
                ("local_context_fingerprint", J::string(lower_hex(expected_context.as_bytes()))),
                ("vc_local_dependency_slice_fingerprint", J::string(lower_hex(expected_slice.as_bytes()))),
            ]).unwrap();
            let expected_obligation = CanonicalHashDomain::new(HashClass::Interface,
                format!("mizar-proof/{profile}/obligation"), SchemaVersion::new(1, 0)).hash(&obligation, &[]);
            let raw = if single_profile {
                canonical_ensures_single(&source, &typed, collected.env(), &core, &request)
            } else if inhabitation_profile {
                canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request)
            } else if typing_profile {
                canonical_ensures_typing(&source, &typed, collected.env(), &core, &request)
            } else if ensures_profile {
                canonical_ensures_e4(&source, &typed, collected.env(), &core, &request)
            } else { canonical_caller_e2(&source, &typed, collected.env(), &core, &request) }.unwrap();
            assert_eq!((raw.0, raw.1, raw.2), (expected_vc, expected_goal, expected_context));
            let identity = if single_profile {
                single_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request)
            } else if inhabitation_profile {
                e1_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request)
            } else if typing_profile {
                typing_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request)
            } else if ensures_profile {
                e4_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request)
            } else { association.obligation_identity(&source, &typed, collected.env(), &core, &request) }.unwrap().unwrap();
            assert_eq!(identity.0.obligation_id(), anchor);
            assert_eq!(identity.0.obligation_anchor().as_str(), anchor);
            assert_eq!(identity.0.obligation_fingerprint(), expected_obligation);
            assert_eq!(identity.0.vc_fingerprint(), expected_vc);
            assert_eq!(identity.0.local_context_fingerprint(), expected_context);
            assert_eq!(identity.0.dependency_slice_fingerprint(), expected_slice);
            assert_eq!(identity.1, raw.3);
            assert_eq!(raw.3.fingerprint().hash(), expected_slice);
            assert_eq!(raw.3.vc(), mizar_vc::vc_ir::VcId::new(0));
            assert_eq!(raw.3.kind(), &kind);
            assert_eq!(raw.3.status(), &mizar_vc::vc_ir::VcStatus::Open);
            assert_eq!(raw.3.completeness(), C::IncompleteUncacheable);
            assert!(!raw.3.is_complete());
            assert!(raw.3.requires_cache_miss());
            assert_eq!(raw.3.entries().iter().map(|entry| (entry.class(), entry.local_key(), entry.payload())).collect::<Vec<_>>(), entries.iter().map(|(class, key, value)| (*class, key.as_str(), value.as_str())).collect::<Vec<_>>());
            assert_eq!(raw.3.unknowns().iter().map(|unknown| (unknown.family(), unknown.local_key(), unknown.reason())).collect::<Vec<_>>(), unknowns.iter().map(|(family, key, reason)| (*family, key.as_str(), *reason)).collect::<Vec<_>>());
            for role in ["source-unary-child", "source-unary-caller-e4", "source-unary-caller-e1-inhabitation", "source-unary-caller-e1-typing", "source-unary-caller-e1-single-valuedness"] {
                assert_ne!(expected_vc, bridge_fingerprint_hash(&format!("mizar-vc/{role}/vc/v1"), &vc));
                assert_ne!(expected_obligation, CanonicalHashDomain::new(HashClass::Interface,
                    format!("mizar-proof/{role}/obligation"), SchemaVersion::new(1, 0)).hash(&obligation, &[]));
            }
            (raw, identity)
        });
        let base = baseline.get_or_insert_with(|| products.clone());
        for (product, original) in products.iter().zip(base) {
            assert_eq!(product.0 == original.0, equivalent);
            assert_eq!(product.1 == original.1, equivalent);
        }
        let [(raw, identity), (ensures_raw, ensures_identity), (typing_raw, typing_identity), (inhabitation_raw, inhabitation_identity), (single_raw, single_identity)] = products;
        assert_ne!(single_raw.0, ensures_raw.0);
        assert_ne!(single_identity.0, ensures_identity.0);
        assert_ne!(inhabitation_raw.0, ensures_raw.0);
        assert_ne!(inhabitation_identity.0, ensures_identity.0);
        assert_ne!(inhabitation_raw.0, typing_raw.0);
        assert_ne!(inhabitation_identity.0, typing_identity.0);
        assert_ne!(typing_raw.0, ensures_raw.0);
        assert_ne!(typing_identity.0, ensures_identity.0);
        assert_eq!(canonical_ensures_typing(&source, &typed, collected.env(), &core, &request).unwrap(), typing_raw);
        assert_eq!(canonical_ensures_single(&source, &typed, collected.env(), &core, &request).unwrap(), single_raw);
        assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap(), inhabitation_raw);
        assert_eq!(typing_association.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), typing_identity);
        assert_eq!(single_association.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), single_identity);
        assert_eq!(e1_association.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), inhabitation_identity);
        assert_eq!(typing_association.descriptor(), &typing);
        assert_eq!(generate_typing(&source, &typed, collected.env(), &core, &request).unwrap(), typing);
        assert_eq!(native_ensures_e4.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap().unwrap(), ensures_identity);
        assert_eq!(native_ensures_typing.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap().unwrap(), typing_identity);
        assert_eq!(native_ensures_e1.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap().unwrap(), inhabitation_identity);
        assert_eq!(native_ensures_single.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap().unwrap(), single_identity);
        assert_ne!(ensures_raw.0, raw.0);
        assert_ne!(ensures_identity.0, identity.0);
        let (schema_association, association_schema) = E2Association::from_source_with_schema(
            &source, &typed, collected.env(), &core, &request).unwrap();
        let (expected_handoff, expected_wire, expected_checked) = {
            use mizar_core::{control_flow::ObligationHandoffId, core_ir::{CoreNodeRef, CoreSourceRef,
                GeneratedFrom, GeneratedOriginKind, LocalProofOrProgramPath, NormalizedSemanticOrigin,
                ObligationSeedStatus}};
            use mizar_kernel::{certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
                checker::*, clause::{Atom, SymbolKey, SymbolKind, Term, VariableId},
                formula_evidence::{Formula, FormulaEvidenceParseContext, parse_formula_evidence},
                rejection::TargetVcFingerprint};
            use mizar_session::SessionIdAllocator;
            use mizar_vc::{kernel_evidence_handoff::*, vc_ir::*};
            let (original, slice) = &ensures_identity;
            let flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller];
            let provenance = format!("source-unary-caller-ensures-e4-evidence-v1;original={original:?};slice={:?};substitution=result[0]->input[0]", slice.fingerprint());
            let row = VcProvenance { phase: VcProvenancePhase::Generator, key: provenance.clone().into(), core: None };
            let vc = VcId::new(0);
            let handoff_id = ObligationHandoffId::new(0);
            let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}", lower_hex(original.obligation_fingerprint().as_bytes()))).unwrap();
            let processed = VcSet::try_new(VcSetParts {
                schema_version: VcSchemaVersion::new("vc-v1"), snapshot,
                source: mizar_session::InMemorySessionIdAllocator::new().next_source_id(snapshot).unwrap(),
                module: VcModuleRef::new(format!("package={}:{};module={}:{}",
                    core.module_id().package().as_str().len(), core.module_id().package().as_str(),
                    core.module_id().path().as_str().len(), core.module_id().path().as_str())),
                generated_formulas: vec![VcGeneratedFormula {
                    id: VcGeneratedFormulaId::new(0), kind: VcGeneratedFormulaKind::SplitGoal,
                    shape: Shape::ProgramEquals { left: input, right: input }, provenance: vec![],
                }],
                vcs: vec![VcIr {
                    id: vc, kind: VcKind::AlgorithmE4NormalReturn,
                    source: VcSourceRef { primary: CoreSourceRef::generated(GeneratedFrom {
                        owner: CoreNodeRef::Algorithm(request.caller), kind: GeneratedOriginKind::TypePredicate,
                        key: original.obligation_anchor().as_str().into(),
                        reason: "checked-unary-caller-existential".into(),
                    }), related: vec![] },
                    seed: SeedVcRef { handoff: handoff_id },
                    anchor: ObligationAnchor {
                        owner: AnchorOwner::Algorithm(request.caller), kind: VcKind::AlgorithmE4NormalReturn,
                        local_path: LocalProofOrProgramPath::new(original.obligation_anchor().as_str()), label: None,
                        semantic_origin: NormalizedSemanticOrigin::new("checked-unary-caller-existential"),
                        source_range: None, provenance: vec![row.clone()],
                        source_shape_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed source shape") },
                        canonical_goal_hash: HashMarker::Unavailable { reason: AnchorUnavailableReason::new("private processed goal") },
                        canonical_context_hash: HashMarker::Available(original.local_context_fingerprint()),
                        generation_schema_version: GenerationSchemaVersion::new("unary-caller-ensures-e4-evidence-v1"),
                        completeness: AnchorCompleteness::Incomplete { missing: vec![AnchorIngredient::SourceShapeHash, AnchorIngredient::CanonicalGoalHash] },
                    },
                    local_context: expected_context.clone(), premises: vec![], goal: reference(0), proof_hint: None,
                    status: VcStatus::Open, provenance: vec![row],
                }],
                seed_accounting: vec![SeedAccounting { handoff: handoff_id,
                    origin: SeedOriginRef::FlowDerived { flow, algorithm: request.caller },
                    seed_status: ObligationSeedStatus::Active, mapping: SeedVcMapping::One { vc } }],
            }).unwrap();
            let formulas = [(VcFormulaRef::Core(guard), SymbolKind::BuiltinRelation, 1u32, vec![0u32]),
                (reference(0), SymbolKind::Equality, 0, vec![0, 0])]
                .into_iter().map(|(formula_ref, kind, symbol, variables)| {
                    let formula = Formula::Atom(Atom::new(SymbolKey::new(kind, symbol),
                        variables.iter().map(|id| Term::Variable(VariableId(*id))).collect()));
                    let mut formula_bytes = vec![1, if kind == SymbolKind::Equality { 3 } else { 4 }];
                    formula_bytes.extend(symbol.to_be_bytes());
                    formula_bytes.extend((variables.len() as u32).to_be_bytes());
                    formula_bytes.extend((variables.len() as u32).to_be_bytes());
                    for id in variables { formula_bytes.push(1); formula_bytes.extend(id.to_be_bytes()); }
                    KernelFormulaPayload { formula_ref, projection: KernelFormulaProjection {
                        formula_fingerprint: KernelEvidenceFingerprint { algorithm_id: 2, digest: formula.canonical_hash_input().unwrap() },
                        formula_bytes, provenance_payload: provenance.as_bytes().to_vec(),
                    } }
                }).collect::<Vec<_>>();
            let symbols = [KernelManifestEntry { entry_id: 0, payload: vec![3, 0, 0, 0, 0] },
                KernelManifestEntry { entry_id: 1, payload: vec![4, 0, 0, 0, 1] }];
            let variables = [KernelManifestEntry { entry_id: 0, payload: 0u32.to_be_bytes().to_vec() }];
            let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
                vc_set: &processed, vc, goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
                kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
                symbol_manifest: &symbols, variable_manifest: &variables, formula_payloads: &formulas,
                imported_formula_payloads: &[], substitutions: &[], formula_context: None, discharge_output: None,
            }).unwrap();
            let fp = handoff.canonical_evidence().target_vc();
            let target = TargetVcFingerprint::new(fp.algorithm_id, fp.digest.clone());
            let mut parse = FormulaEvidenceParseContext::v1(Fingerprint::new(fp.algorithm_id, fp.digest.clone()),
                KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject));
            parse.accepted_schema_versions.insert(2);
            // Schema-1 reflexivity instance: ID 1, equality symbol 0, variable 0.
            let wire = handoff.encode_local_evidence(Some(&[vec![0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0]])).unwrap();
            let parsed = parse_formula_evidence(&wire, &parse).unwrap();
            assert_eq!(parsed.schema_version(), 2);
            let entries = handoff.context_identity().entries().iter().map(|entry| {
                let mizar_vc::kernel_evidence_handoff::KernelContextIdentitySource::LocalHypothesis { local_context_id } = entry.source() else { panic!("only input guard") };
                let VcFormulaRef::Core(id) = entry.producer_formula_ref() else { panic!("Core input guard") };
                let fp = entry.formula_fingerprint();
                mizar_kernel::checker::KernelContextIdentityEntry::new(
                    mizar_kernel::checker::KernelContextIdentitySource::LocalHypothesis { local_context_id },
                    entry.formula_id(), Fingerprint::new(fp.algorithm_id, fp.digest.clone()), KernelFormulaProducerRef::Core(id))
            }).collect();
            let context = FormulaEvidenceContext::with_context_identity(Some(handoff.context_identity_hash().as_bytes().to_vec()),
                vec![], vec![], Some(mizar_kernel::checker::KernelContextIdentityPayload::new(target.clone(),
                    handoff.canonical_hash(), handoff.context_identity_hash(), entries)), ImportedFactContextLimits::default()).unwrap();
            let checked = check_kernel_evidence(KernelEvidenceCheckInput {
                target_vc_fingerprint: &target, evidence: &parsed, formula_context: Some(&context),
                check_kind: KernelEvidenceCheckKind::ProofObligation, policy: KernelCheckPolicy::default(),
                limits: KernelEvidenceCheckLimits::default(),
            });
            assert_eq!(checked.status(), KernelCheckStatus::Accepted);
            assert_ne!(target.digest.as_slice(), original.vc_fingerprint().as_bytes());
            (handoff, wire, checked)
        };
        let expected_components = expected_handoff.local_evidence_component_hashes().unwrap();
        let expected_accepted = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&expected_checked,
            mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge).accepted_evidence_hash().unwrap();
        let policy = Policy::default();
        let checked_e4 = check_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        let produced_e4 = produce_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        let handoff_e4 = produce_ensures_e4_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(consume_ensures_e4_checked_wire(
            &source, &typed, collected.env(), &core, &request, &policy, &handoff_e4.2).unwrap(), checked_e4);
        let baseline_wire = checked_wire_baseline.get_or_insert_with(|| handoff_e4.2.clone());
        if !cross_wire_refused && *baseline_wire != handoff_e4.2 {
            assert_eq!(consume_ensures_e4_checked_wire(
                &source, &typed, collected.env(), &core, &request, &policy, baseline_wire).unwrap_err(),
                "algorithm.proof.caller_ensures_e4_wire_mismatch");
            cross_wire_refused = true;
        }
        assert_eq!((&handoff_e4.0, &handoff_e4.1, &handoff_e4.2, &handoff_e4.3),
            (&produced_e4.0, &produced_e4.1, &produced_e4.2, &produced_e4.3));
        assert_eq!(handoff_e4.4, expected_handoff);
        assert_eq!(handoff_e4.2, expected_wire);
        assert_eq!(handoff_e4.0, expected_checked);
        assert!(handoff_e4.4.context_identity_is_consistent());
        let handoff_target = handoff_e4.4.canonical_evidence().target_vc();
        assert_eq!(handoff_e4.0.target_vc_fingerprint(), &mizar_kernel::rejection::TargetVcFingerprint::new(
            handoff_target.algorithm_id, handoff_target.digest.clone()));
        assert_eq!(handoff_e4.4.context_identity().target_vc(), handoff_target);
        assert_eq!(handoff_e4.3.as_ref().unwrap().target_binding_hash.digest, handoff_e4.4.canonical_hash());
        assert_ne!(handoff_target.digest.as_slice(), ensures_identity.0.vc_fingerprint().as_bytes());
        let trusted_e4 = produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(Some(trusted_e4.0.kernel_acceptance()), produced_e4.3.as_ref());
        assert_eq!(trusted_e4.1, produced_e4.2);
        assert_eq!(trusted_e4.0.trusted_kernel_evidence(),
            &mizar_proof::selection::TrustedKernelEvidence::from_policy_input(
                &mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked_e4.0,
                    mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)).unwrap());
        assert_eq!(trusted_e4.0.kernel_evidence_origin(), mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
        assert_eq!((&produced_e4.0, &produced_e4.1), (&checked_e4.0, &checked_e4.1));
        let legacy_e4 = produce_ensures_e4_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!((&produced_e4.0, &produced_e4.1, &produced_e4.2), (&legacy_e4.0, &legacy_e4.1, &legacy_e4.2));
        assert_eq!(produced_e4.3.as_ref().unwrap().evidence_schema_version, mizar_artifact::store::SchemaVersion::new(2, 0));
        assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), produced_e4);
        assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), trusted_e4);
        let e4_selection = select_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(select_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), e4_selection);
        let mut merged = merge_artifact_proof_selections([], [
            VcProofSelection::new(ensures_identity.1.vc(), e4_selection.clone())]).unwrap();
        assert_eq!(merged.len(), 1);
        let e4_projection = project_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(e4_projection, (project_status(ProofStatusProjectionInput::new(
            merged.remove(0), policy.clone(), ensures_identity.0.clone())).unwrap(), ensures_identity.1.clone()));
        assert_eq!(project_ensures_e4(&source.clone(), &typed.clone(), &collected.env().clone(),
            &core.clone(), &request.clone(), &policy.clone()).unwrap(), e4_projection);
        assert_eq!(checked_e4.0.status(), mizar_kernel::checker::KernelCheckStatus::Accepted);
        assert_eq!(checked_e4.1.class, mizar_proof::policy::CandidatePolicyClass::DischargedBuiltin);
        let e4_base_target = e4_evidence_target.get_or_insert_with(|| checked_e4.0.target_vc_fingerprint().clone());
        assert_eq!(checked_e4.0.target_vc_fingerprint() == e4_base_target, equivalent);
        let checked_e2 = check_ensures_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(checked_e2.0.status(), mizar_kernel::checker::KernelCheckStatus::Accepted);
        assert_eq!(checked_e2.1.class, mizar_proof::policy::CandidatePolicyClass::DischargedBuiltin);
        let e2_base_target = e2_evidence_target.get_or_insert_with(|| checked_e2.0.target_vc_fingerprint().clone());
        assert_eq!(checked_e2.0.target_vc_fingerprint() == e2_base_target, equivalent);
        let checked_typing = check_ensures_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(checked_typing.0.status(), mizar_kernel::checker::KernelCheckStatus::Accepted);
        assert_eq!(checked_typing.1.class, mizar_proof::policy::CandidatePolicyClass::DischargedBuiltin);
        assert_eq!(check_ensures_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), checked_typing);
        let checked_single = check_ensures_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(checked_single.0.status(), mizar_kernel::checker::KernelCheckStatus::Accepted);
        assert_eq!(checked_single.1.class, mizar_proof::policy::CandidatePolicyClass::DischargedBuiltin);
        assert_eq!(check_ensures_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), checked_single);
        let checked_inhabitation_evidence = check_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(checked_inhabitation_evidence.0.status(), mizar_kernel::checker::KernelCheckStatus::Accepted);
        assert_eq!(checked_inhabitation_evidence.1.class, mizar_proof::policy::CandidatePolicyClass::DischargedBuiltin);
        let inhabitation_base_target = inhabitation_evidence_target.get_or_insert_with(|| checked_inhabitation_evidence.0.target_vc_fingerprint().clone());
        assert_eq!(checked_inhabitation_evidence.0.target_vc_fingerprint() == inhabitation_base_target, equivalent);
        let single_base_target = single_evidence_target.get_or_insert_with(|| checked_single.0.target_vc_fingerprint().clone());
        assert_eq!(checked_single.0.target_vc_fingerprint() == single_base_target, equivalent);
        let base_target = evidence_target.get_or_insert_with(|| checked_typing.0.target_vc_fingerprint().clone());
        assert_eq!(checked_typing.0.target_vc_fingerprint() == base_target, equivalent);

        let produced_prerequisites = [
            produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
        ];
        let prerequisite_metadata = [
            produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
        ];
        let prerequisite_handoffs = [
            produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
        ];
        let prerequisite_trusted = [
            produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
        ];
        for (produced, checked) in produced_prerequisites.iter().zip([
            &checked_typing, &checked_single, &checked_inhabitation_evidence, &checked_e2,
        ]) {
            assert_eq!((&produced.0, &produced.1), (&checked.0, &checked.1));
        }
        let wires = produced_prerequisites.clone().map(|produced| produced.2);
        let baseline_wires = prerequisite_wire_baseline.get_or_insert_with(|| wires.clone());
        assert_eq!(wires == *baseline_wires, equivalent);
        assert_eq!([
            consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &wires[0]).unwrap(),
            consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &wires[1]).unwrap(),
            consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &wires[2]).unwrap(),
            consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &wires[3]).unwrap(),
        ], produced_prerequisites.clone().map(|produced| (produced.0, produced.1)));
        let cross_results = [
            consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &baseline_wires[0]),
            consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &baseline_wires[1]),
            consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &baseline_wires[2]),
            consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &policy, &baseline_wires[3]),
        ];
        for (index, (result, role)) in cross_results.into_iter().zip([
            "e1_typing", "e1_single_valuedness", "e1_inhabitation", "e2",
        ]).enumerate() {
            if wires[index] != baseline_wires[index] {
                assert_eq!(result.unwrap_err(), format!("algorithm.proof.caller_ensures_{role}_wire_mismatch"));
                prerequisite_cross_wire_refused[index] = true;
            } else {
                assert_eq!(result.unwrap(), (produced_prerequisites[index].0.clone(), produced_prerequisites[index].1.clone()));
            }
        }
        assert_eq!([
            produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
        ], produced_prerequisites);

        let prerequisite_projections = [
            project_ensures_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            project_ensures_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            project_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            project_ensures_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
        ];
        assert_eq!([
            project_ensures_typing(&source.clone(), &typed.clone(), &collected.env().clone(), &core.clone(), &request.clone(), &policy.clone()).unwrap(),
            project_ensures_single(&source.clone(), &typed.clone(), &collected.env().clone(), &core.clone(), &request.clone(), &policy.clone()).unwrap(),
            project_ensures_inhabitation(&source.clone(), &typed.clone(), &collected.env().clone(), &core.clone(), &request.clone(), &policy.clone()).unwrap(),
            project_ensures_e2(&source.clone(), &typed.clone(), &collected.env().clone(), &core.clone(), &request.clone(), &policy.clone()).unwrap(),
        ], prerequisite_projections);
        let projected_roles = project_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(projected_roles, (
            prerequisite_projections[0].clone(), prerequisite_projections[1].clone(),
            prerequisite_projections[2].clone(), prerequisite_projections[3].clone(), e4_projection.clone(),
        ));
        assert_eq!(project_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), projected_roles);
        assert_eq!(project_ensures(&source.clone(), &typed.clone(), &collected.env().clone(),
            &core.clone(), &request.clone(), &policy.clone()).unwrap(), projected_roles);
        let prerequisite_selections = [
            select_ensures_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            select_ensures_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            select_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            select_ensures_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
        ];
        let native = NativeE2::from_source(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert!(native.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
        assert_eq!(native.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), identity);
        let (consumed, fingerprint) = consume_e2(
            &source, &typed, collected.env(), &core, &request, &policy).unwrap();
        assert_eq!(fingerprint, policy.policy_fingerprint());
        for retained in [&association, &schema_association, &consumed] {
            assert_eq!(retained.request(), &request);
            assert_eq!(retained.descriptor(), &e2);
            assert!(retained.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
            assert_eq!(retained.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), identity);
        }
        let product_before = e2.clone();
        let e1_before = e1.clone();
        let Shape::AlgorithmReturns { algorithm, flow, statement, input, result } = e2.1[0].shape else { panic!("E2 caller relation") };
        let Shape::ProgramEquals { left, right } = e2.1[1].shape else { panic!("E2 equality") };
        let target = (algorithm, flow, statement, (input.var, input.definition), (result.var, result.definition));
        let equality = [(left.var, left.definition), (right.var, right.definition)];
        let callee_flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.callee];
        assert_eq!((schema_typing.descriptor().clone(), typing_schema),
            (typing.clone(), mizar_kernel::checker::check_unary_caller_return_typing_schema(
                &core, &request, callee_flow, target, result.var,
                ((result.var, result.definition), "object"), &[guard]).unwrap()));
        let cloned_core = core.clone();
        assert_eq!(cloned_core, core);
        for current in [&core, &cloned_core, &core] {
            let (fresh_single, fresh_single_schema) = SingleAssociation::from_source_with_ensures_and_schema(
                &source, &typed, collected.env(), current, &request).unwrap();
            assert_eq!((fresh_single.descriptor().clone(), fresh_single_schema),
                (single.clone(), single_schema));
            assert_eq!(fresh_single.request(), &request);
            assert_eq!(fresh_single.descriptor(), &single);
            assert_eq!(canonical_ensures_single(&source, &typed, collected.env(), current, &request).unwrap(), single_raw);
            assert_eq!(fresh_single.obligation_identity_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap().unwrap(), single_identity);
            assert!(fresh_single.matches_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap());
            for retained in [&single_association, &schema_single, &consumed_single] {
                assert_eq!(retained.matches_source_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap(), std::ptr::eq(current, &core));
                assert_eq!(retained.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap(),
                    std::ptr::eq(current, &core).then(|| single_identity.clone()));
            }
            assert_eq!(generate_e1(&source, &typed, collected.env(), current, &request).unwrap(), e1);
            assert_eq!(generate_typing(&source, &typed, collected.env(), current, &request).unwrap(), typing);
            assert_eq!(check_typing(&source, &typed, collected.env(), current, &request).unwrap(), typing);
            assert_eq!(check_typing_schema(&source, &typed, collected.env(), current, &request).unwrap(), (typing.clone(), 1));
            let (fresh_e1, fresh_inhabitation) = check_e1(
                &source, &typed, collected.env(), current, &request).unwrap();
            assert_eq!(fresh_e1, e1);
            assert!(std::ptr::eq(fresh_inhabitation.core(), current));
            assert_eq!(fresh_inhabitation.binder(), result.var);
            assert_eq!(fresh_inhabitation.context(), &[guard]);
            assert_eq!(fresh_inhabitation.checker_schema_version(), 1);
            let (fresh_typing, fresh_schema) = TypingAssociation::from_source_with_ensures_and_schema(
                &source, &typed, collected.env(), current, &request).unwrap();
            assert_eq!((fresh_typing.descriptor().clone(), fresh_schema),
                check_typing_schema(&source, &typed, collected.env(), current, &request).unwrap());
            for retained in [&typing_association, &schema_typing, &consumed_typing, &fresh_typing] {
                assert_eq!(retained.request(), &request);
                assert_eq!(retained.descriptor(), &typing);
            }
            assert!(fresh_typing.matches_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap());
            for retained in [&typing_association, &schema_typing, &consumed_typing] {
                assert_eq!(retained.matches_source_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap(), std::ptr::eq(current, &core));
            }
            let fresh_e1_association = E1Association::from_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap();
            assert_eq!(fresh_e1_association.request(), &request);
            assert_eq!(fresh_e1_association.descriptor(), &fresh_e1);
            assert!(fresh_e1_association.matches_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap());
            assert_eq!(e1_association.matches_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap(), std::ptr::eq(current, &core));
            assert!(std::ptr::eq(fresh_e1_association.result().core(), current));
            assert_eq!(fresh_e1_association.result().binder(), fresh_inhabitation.binder());
            assert_eq!(fresh_e1_association.result().context(), fresh_inhabitation.context());
            assert_eq!(fresh_e1_association.result().checker_schema_version(), fresh_inhabitation.checker_schema_version());
            let (fresh_e4, fresh_return) = check_e4(
                &source, &typed, collected.env(), current, &request).unwrap();
            assert_eq!(fresh_e4, e4);
            assert!(std::ptr::eq(fresh_return.core(), current));
            assert_eq!(std::ptr::eq(fresh_return.core(), checked_return.core()), std::ptr::eq(current, &core));
            assert_eq!(fresh_return.target(), checked_return.target());
            assert_eq!(fresh_return.witness(), request.actual);
            assert_eq!(fresh_return.context(), &[guard]);
            assert_eq!(fresh_return.checker_schema_version(), 1);
            let fresh_association = E4Association::from_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap();
            assert_eq!(fresh_association.request(), &request);
            assert_eq!(fresh_association.descriptor(), &e4);
            assert!(fresh_association.matches_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap());
            assert_eq!(e4_association.matches_source_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap(), std::ptr::eq(current, &core));
            assert!(std::ptr::eq(fresh_association.result().core(), current));
            assert_eq!(fresh_association.result().target(), target);
            assert_eq!(fresh_association.result().witness(), request.actual);
            assert_eq!(fresh_association.result().context(), &[guard]);
            assert_eq!(fresh_association.result().checker_schema_version(), 1);
            assert_eq!(canonical_caller_e2(&source, &typed, collected.env(), current, &request).unwrap(), raw);
            assert_eq!(canonical_ensures_typing(&source, &typed, collected.env(), current, &request).unwrap(), typing_raw);
            assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), current, &request).unwrap(), inhabitation_raw);
            assert_eq!(fresh_e1_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap().unwrap(), inhabitation_identity);
            assert_eq!(e1_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap(),
                std::ptr::eq(current, &core).then(|| inhabitation_identity.clone()));
            assert_eq!(fresh_typing.obligation_identity_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap().unwrap(), typing_identity);
            for retained in [&typing_association, &schema_typing, &consumed_typing] {
                assert_eq!(retained.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap(),
                    std::ptr::eq(current, &core).then(|| typing_identity.clone()));
            }
            assert_eq!(canonical_ensures_e4(&source, &typed, collected.env(), current, &request).unwrap(), ensures_raw);
            assert_eq!(fresh_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), current, &request).unwrap().unwrap(), ensures_identity);
            for retained in [&e4_association, &consumed_e4] {
                assert_eq!(retained.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap(),
                    std::ptr::eq(current, &core).then(|| ensures_identity.clone()));
            }
            let fresh = E2Association::from_source(&source, &typed, collected.env(), current, &request).unwrap();
            let (fresh_schema_association, fresh_schema) = E2Association::from_source_with_schema(
                &source, &typed, collected.env(), current, &request).unwrap();
            for current_policy in [
                policy.clone(),
                policy.clone().with_kernel_evidence_formats([Format::BuiltinKernelEvidence]),
                Policy::development(),
                Policy::interactive(),
                policy.clone().with_profile_id("caller-e2-current"),
                policy.clone().with_schema_version(policy.schema_version() + 1),
            ] {
                let policy_before = current_policy.clone();
                assert_eq!(project_ensures(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), (
                    project_ensures_typing(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    project_ensures_single(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    project_ensures_inhabitation(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    project_ensures_e2(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    project_ensures_e4(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                ));
                let evidence = check_ensures_e4(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                let produced = produce_ensures_e4(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                let handoff = produce_ensures_e4_handoff(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!(consume_ensures_e4_checked_wire(
                    &source, &typed, collected.env(), current, &request, &current_policy, &handoff.2).unwrap(), evidence);
                assert_eq!((&handoff.0, &handoff.1, &handoff.2, &handoff.3),
                    (&produced.0, &produced.1, &produced.2, &produced.3));
                assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), handoff);
                let trusted = produce_ensures_e4_trusted(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!((&produced.0, &produced.1), (&evidence.0, &evidence.1));
                assert_eq!(produced.2, produced_e4.2);
                let legacy = produce_ensures_e4_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!((&produced.0, &produced.1, &produced.2), (&legacy.0, &legacy.1, &legacy.2));
                let hash = |family: &str, major, digest| mizar_artifact::registration_summary::ArtifactHashRef {
                    class: mizar_artifact::registration_summary::ArtifactHashClass::Interface,
                    schema_family: family.into(), schema_version: SchemaVersion::new(major, 0), digest,
                };
                let expected_metadata = mizar_artifact::proof_witness::KernelAcceptanceMetadata {
                    kernel_profile_fingerprint: hash("mizar-vc/local-evidence-component/profile", 1, expected_components[0]),
                    verifier_policy_fingerprint: hash("mizar-proof/verifier-policy", current_policy.schema_version(), current_policy.policy_fingerprint().hash()),
                    checker_schema_version: SchemaVersion::new(current_policy.checker_schema_version(), 0),
                    evidence_schema_version: SchemaVersion::new(2, 0),
                    target_binding_hash: hash("mizar-vc/kernel-evidence-handoff-canonical", 1, expected_handoff.canonical_hash()),
                    formula_evidence_hash: hash("mizar-vc/local-evidence-component/formula", 1, expected_components[1]),
                    substitution_evidence_hash: hash("mizar-vc/local-evidence-component/substitutions", 1, expected_components[2]),
                    provenance_hash: hash("mizar-vc/local-evidence-component/provenance", 1, expected_components[3]),
                    formula_context_hash: None,
                    accepted_result_hash: hash("mizar-proof/kernel-accepted-evidence", 1, expected_accepted),
                };
                let expected_decision = mizar_proof::policy::ProofPolicyEvaluator::new(current_policy.clone())
                    .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(
                        mizar_proof::policy::KernelPolicyInput::from_kernel_result(&expected_checked,
                            mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)));
                assert_eq!(handoff, (expected_checked.clone(), expected_decision, expected_wire.clone(),
                    Some(expected_metadata.clone()), expected_handoff.clone()));
                assert_eq!(trusted.0.kernel_acceptance(), &expected_metadata);
                assert_eq!(produced.3, Some(expected_metadata));
                assert_eq!(trusted.1, produced_e4.2);
                assert_eq!(trusted.0.trusted_kernel_evidence(),
                    &mizar_proof::selection::TrustedKernelEvidence::from_policy_input(
                        &mizar_proof::policy::KernelPolicyInput::from_kernel_result(&checked_e4.0,
                            mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)).unwrap());
                assert_eq!(trusted.0.kernel_evidence_origin(), mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), produced);
                assert_eq!(evidence.0, checked_e4.0);
                let expected = mizar_proof::policy::ProofPolicyEvaluator::new(current_policy.clone())
                    .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(
                        mizar_proof::policy::KernelPolicyInput::from_kernel_result(&evidence.0,
                            mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)));
                assert_eq!(evidence.1, expected);
                let target = evidence.0.target_vc_fingerprint().sort_bytes();
                let candidate_id = CandidateSourceId::new(format!("source-unary-caller-ensures-e4-v1:{}",
                    target.iter().map(|byte| format!("{byte:02x}")).collect::<String>())).unwrap();
                let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id.clone(),
                    &mizar_proof::policy::KernelPolicyInput::from_kernel_result(&evidence.0,
                        mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge)).unwrap();
                let oracle = select_winner(&ProofEvidenceSet::new(target, None, current_policy.clone()).with_candidates([candidate]));
                let selection = select_ensures_e4(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!(selection, oracle);
                assert_eq!(selection.selected_candidate_id(), Some(&candidate_id));
                assert_eq!(selection.reuse_metadata().policy_fingerprint(), current_policy.policy_fingerprint());
                if current_policy == policy { assert_eq!(selection, e4_selection); }
                let original = fresh_association.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap().unwrap();
                let mut merged = merge_artifact_proof_selections([], [
                    VcProofSelection::new(original.1.vc(), selection)]).unwrap();
                assert_eq!(merged.len(), 1);
                let projected = project_ensures_e4(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!(projected, (project_status(ProofStatusProjectionInput::new(
                    merged.remove(0), current_policy.clone(), original.0)).unwrap(), original.1));
                assert_eq!(projected.0.reuse_metadata().policy_fingerprint(), current_policy.policy_fingerprint());
                assert!(!projected.0.reuse_metadata().cache_reuse_predicate_complete());
                if current_policy == policy { assert_eq!(projected, e4_projection); }
                let produced_prerequisite_variants = [
                    produce_ensures_typing_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_single_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_e2_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                ];
                let handoff_variants = [
                    produce_ensures_typing_handoff(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_single_handoff(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_e2_handoff(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                ];
                assert_eq!([
                    consume_ensures_typing_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy, &handoff_variants[0].2).unwrap(),
                    consume_ensures_single_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy, &handoff_variants[1].2).unwrap(),
                    consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy, &handoff_variants[2].2).unwrap(),
                    consume_ensures_e2_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy, &handoff_variants[3].2).unwrap(),
                ], handoff_variants.clone().map(|handoff| (handoff.0, handoff.1)));
                for ((handoff, original), schema) in handoff_variants.iter().zip(&prerequisite_handoffs).zip([2, 2, 1, 1]) {
                    assert_eq!(handoff.4, original.4);
                    assert_eq!(handoff.3, Some(caller_ensures_metadata_oracle(&original.4, schema, &handoff.0, &current_policy)));
                }
                assert_eq!([
                    produce_ensures_typing_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_single_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                    produce_ensures_e2_checked_wire(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                ], produced_prerequisite_variants);
                for (index, (prefix, evidence, selection, baseline, original, projected)) in [
                    ("source-unary-caller-ensures-e1-typing-v1:",
                        check_ensures_typing(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        select_ensures_typing(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), &checked_typing,
                        mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source_with_ensures(
                            &source, &typed, collected.env(), current, &request).unwrap().obligation_identity_with_ensures(
                            &source, &typed, collected.env(), current, &request).unwrap().unwrap(),
                        project_ensures_typing(&source, &typed, collected.env(), current, &request, &current_policy).unwrap()),
                    ("source-unary-caller-ensures-e1-single-valuedness-v1:",
                        check_ensures_single(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        select_ensures_single(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), &checked_single,
                        mizar_proof::status::SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures(
                            &source, &typed, collected.env(), current, &request).unwrap().obligation_identity_with_ensures(
                            &source, &typed, collected.env(), current, &request).unwrap().unwrap(),
                        project_ensures_single(&source, &typed, collected.env(), current, &request, &current_policy).unwrap()),
                    ("source-unary-caller-ensures-e1-inhabitation-v1:",
                        check_ensures_inhabitation(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        select_ensures_inhabitation(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), &checked_inhabitation_evidence,
                        mizar_proof::status::SourceUnaryCallerE1InhabitationAssociation::from_source_with_ensures(
                            &source, &typed, collected.env(), current, &request).unwrap().obligation_identity_with_ensures(
                            &source, &typed, collected.env(), current, &request).unwrap().unwrap(),
                        project_ensures_inhabitation(&source, &typed, collected.env(), current, &request, &current_policy).unwrap()),
                    ("source-unary-caller-ensures-e2-v1:",
                        check_ensures_e2(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        select_ensures_e2(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), &checked_e2,
                        mizar_proof::status::SourceUnaryCallerE2Association::from_source(
                            &source, &typed, collected.env(), current, &request).unwrap().obligation_identity(
                            &source, &typed, collected.env(), current, &request).unwrap().unwrap(),
                        project_ensures_e2(&source, &typed, collected.env(), current, &request, &current_policy).unwrap()),
                ].into_iter().enumerate() {
                    let produced = &produced_prerequisite_variants[index];
                    assert_eq!((&produced.0, &produced.1), (&evidence.0, &evidence.1));
                    assert_eq!(produced.2, produced_prerequisites[index].2);
                    assert_eq!(evidence.0, baseline.0);
                    let input = mizar_proof::policy::KernelPolicyInput::from_kernel_result(&evidence.0,
                        mizar_proof::policy::KernelEvidenceOrigin::BuiltinDischarge);
                    assert_eq!(evidence.1, mizar_proof::policy::ProofPolicyEvaluator::new(current_policy.clone())
                        .evaluate_candidate(&mizar_proof::policy::PolicyCandidate::KernelResult(input.clone())));
                    let target = evidence.0.target_vc_fingerprint().sort_bytes();
                    let candidate_id = CandidateSourceId::new(format!("{prefix}{}",
                        target.iter().map(|byte| format!("{byte:02x}")).collect::<String>())).unwrap();
                    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id.clone(), &input).unwrap();
                    let oracle = select_winner(&ProofEvidenceSet::new(target, None, current_policy.clone()).with_candidates([candidate]));
                    assert_eq!(selection, oracle);
                    assert_eq!(selection.selected_candidate_id(), Some(&candidate_id));
                    assert_eq!(selection.reuse_metadata().policy_fingerprint(), current_policy.policy_fingerprint());
                    if current_policy == policy { assert_eq!(selection, prerequisite_selections[index]); }
                    let mut merged = merge_artifact_proof_selections([], [
                        VcProofSelection::new(original.1.vc(), selection)]).unwrap();
                    assert_eq!(merged.len(), 1);
                    assert_eq!(projected, (project_status(ProofStatusProjectionInput::new(
                        merged.remove(0), current_policy.clone(), original.0)).unwrap(), original.1));
                    assert_eq!(projected.0.reuse_metadata().policy_fingerprint(), current_policy.policy_fingerprint());
                    assert!(!projected.0.reuse_metadata().cache_reuse_predicate_complete());
                    if current_policy == policy { assert_eq!(projected, prerequisite_projections[index]); }
                }

                let (current_single, current_fingerprint) = consume_ensures_single(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!(current_fingerprint, current_policy.policy_fingerprint());
                assert_eq!(current_single.request(), &request);
                assert_eq!(current_single.descriptor(), &single);
                assert!(current_single.matches_source_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap());
                let (current_typing, current_fingerprint) = consume_ensures_typing(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!(current_fingerprint, current_policy.policy_fingerprint());
                assert_eq!(current_typing.request(), &request);
                assert_eq!(current_typing.descriptor(), &typing);
                assert_eq!(current_typing.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap().unwrap(), typing_identity);
                assert!(current_typing.matches_source_with_ensures(
                    &source, &typed, collected.env(), current, &request).unwrap());
                let (current_e4, current_fingerprint) = consume_ensures_e4(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!(current_fingerprint, current_policy.policy_fingerprint());
                assert_eq!(current_e4.request(), fresh_association.request());
                assert_eq!(current_e4.descriptor(), fresh_association.descriptor());
                assert!(std::ptr::eq(current_e4.result().core(), current));
                assert_eq!(current_e4.result().target(), fresh_return.target());
                assert_eq!(current_e4.result().witness(), fresh_return.witness());
                assert_eq!(current_e4.result().context(), fresh_return.context());
                assert_eq!(current_e4.result().checker_schema_version(), fresh_return.checker_schema_version());
                assert!(current_e4.matches_source_with_ensures(&source, &typed, collected.env(), current, &request).unwrap());
                assert_eq!(consumed_e4.matches_source_with_ensures(&source, &typed, collected.env(), current, &request).unwrap(), std::ptr::eq(current, &core));
                let current_native_e4 = NativeE4::from_source_with_ensures(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                let current_native_e1 = NativeE1::from_source_with_ensures(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                let current_native_typing = NativeTyping::from_source_with_ensures(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                let current_native_single = NativeSingle::from_source_with_ensures(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                for _ in 0..2 {
                    assert!(current_native_e4.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap());
                    assert_eq!(current_native_e4.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap().unwrap(), ensures_identity);
                    assert_eq!(native_ensures_e4.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        std::ptr::eq(current, &core).then(|| ensures_identity.clone()));
                    assert!(current_native_e1.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap());
                    assert!(current_native_typing.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap());
                    assert_eq!(current_native_typing.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap().unwrap(), typing_identity);
                    assert_eq!(current_native_e1.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap().unwrap(), inhabitation_identity);
                    assert_eq!(native_ensures_typing.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        std::ptr::eq(current, &core).then(|| typing_identity.clone()));
                    assert_eq!(native_ensures_e1.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        std::ptr::eq(current, &core).then(|| inhabitation_identity.clone()));
                    assert!(current_native_single.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap());
                    assert_eq!(current_native_single.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap().unwrap(), single_identity);
                    assert_eq!(native_ensures_single.obligation_identity_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(),
                        std::ptr::eq(current, &core).then(|| single_identity.clone()));
                    assert!(accept_ensures_e1(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap());
                    assert!(accept_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap());
                    assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(), std::ptr::eq(current, &core));
                    assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(), std::ptr::eq(current, &core));
                    assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(), std::ptr::eq(current, &core));
                    assert_eq!(native_ensures_single.adopt_original_request_with_ensures(
                        &source, &typed, collected.env(), current, &request, &current_policy).unwrap(), std::ptr::eq(current, &core));
                }
                assert_eq!(consume_e4(&source, &typed, collected.env(), current, &request, &current_policy).err().unwrap(),
                    "algorithms.unary_child.invalid_request");
                assert_eq!(NativeE4::from_source(&source, &typed, collected.env(), current, &request, &current_policy).err().unwrap(),
                    "algorithms.unary_child.invalid_request");
                let current_native = NativeE2::from_source(&source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert!(current_native.adopt_original_request(&source, &typed, collected.env(), current, &request, &current_policy).unwrap());
                assert_eq!(native.adopt_original_request(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), std::ptr::eq(current, &core));
                assert_eq!(current_native.obligation_identity(&source, &typed, collected.env(), current, &request, &current_policy).unwrap().unwrap(), identity);
                assert_eq!(native.obligation_identity(&source, &typed, collected.env(), current, &request, &current_policy).unwrap(), std::ptr::eq(current, &core).then(|| identity.clone()));
                let (current_consumed, current_fingerprint) = consume_e2(
                    &source, &typed, collected.env(), current, &request, &current_policy).unwrap();
                assert_eq!(current_fingerprint, current_policy.policy_fingerprint());
                assert_eq!(current_consumed.request(), &request);
                assert_eq!(current_consumed.descriptor(), &e2);
                assert!(current_consumed.matches_source(&source, &typed, collected.env(), current, &request).unwrap());
                assert_eq!(current_consumed.obligation_identity(&source, &typed, collected.env(), current, &request).unwrap().unwrap(), identity);
                assert_eq!(current_policy, policy_before);
            }
            for retained in [&fresh, &fresh_schema_association] {
                assert_eq!(retained.request(), &request);
                assert_eq!(retained.descriptor(), &e2);
                assert!(retained.matches_source(&source, &typed, collected.env(), current, &request).unwrap());
                assert_eq!(retained.obligation_identity(&source, &typed, collected.env(), current, &request).unwrap().unwrap(), identity);
            }
            for retained in [&association, &schema_association, &consumed] {
                assert_eq!(retained.matches_source(&source, &typed, collected.env(), current, &request).unwrap(), std::ptr::eq(current, &core));
                assert_eq!(retained.obligation_identity(&source, &typed, collected.env(), current, &request).unwrap(), std::ptr::eq(current, &core).then(|| identity.clone()));
            }
            assert!(mizar_kernel::checker::check_unary_caller_return_postcondition(
                current, &request, callee_flow, target, result.var, equality, &[guard]));
            let schema = mizar_kernel::checker::check_unary_caller_return_postcondition_schema(
                current, &request, callee_flow, target, result.var, equality, &[guard]);
            assert_eq!(schema, Some(1));
            assert_eq!(association_schema, schema.unwrap());
            assert_eq!(policy.checker_schema_version(), schema.unwrap());
            assert_eq!(fresh_schema, schema.unwrap());
            assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), current, &request).unwrap(), (e2.clone(), schema.unwrap()));
            assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request(
                &source, &typed, collected.env(), current, &request).unwrap(), e2);
        }
        for denied in [
            policy.clone().with_kernel_evidence_formats([]),
            policy.clone().with_kernel_evidence_formats([Format::FormulaSubstitution]),
            policy.clone().with_checker_schema_version(association_schema - 1),
            policy.clone().with_kernel_evidence_formats([Format::BuiltinKernelEvidence])
                .with_checker_schema_version(association_schema + 1),
            policy.clone().with_kernel_evidence_formats([Format::BuiltinKernelEvidence, Format::FormulaSubstitution])
                .with_checker_schema_version(association_schema + 1),
        ] {
            let denied_before = denied.clone();
            assert_eq!(consume_ensures_typing(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(check_ensures_typing(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &denied, &[]).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(select_ensures_typing(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(project_ensures_typing(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(project_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(check_ensures_single(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &denied, &[]).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(select_ensures_single(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(project_ensures_single(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(check_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &denied, &[]).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(select_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(project_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(accept_ensures_e1(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(accept_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(consume_ensures_single(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(consume_ensures_e4(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(check_ensures_e4(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, collected.env(), &core, &request, &denied, &[]).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(select_ensures_e4(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(project_ensures_e4(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(typing_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), typing_identity);
            assert_eq!(single_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), single_identity);
            assert_eq!(e1_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), inhabitation_identity);
            assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert!(!native_ensures_e4.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap());
            assert_eq!(native_ensures_e4.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap(), None);
            assert!(!native_ensures_e1.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap());
            assert!(!native_ensures_typing.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap());
            assert_eq!(native_ensures_typing.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap(), None);
            assert_eq!(native_ensures_e1.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap(), None);
            assert!(!native_ensures_single.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap());
            assert_eq!(native_ensures_single.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap(), None);
            assert!(accept_ensures_e1(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap());
            assert!(accept_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap());
            let recovered_native_e4 = NativeE4::from_source_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            let recovered_native_e1 = NativeE1::from_source_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            let recovered_native_typing = NativeTyping::from_source_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            let recovered_native_single = NativeSingle::from_source_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            for product in [&native_ensures_e4, &recovered_native_e4] {
                assert!(product.adopt_original_request_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap());
                assert_eq!(product.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), ensures_identity);
            }
            for product in [&native_ensures_e1, &recovered_native_e1] {
                assert!(product.adopt_original_request_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap());
                assert_eq!(product.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), inhabitation_identity);
            }
            for product in [&native_ensures_typing, &recovered_native_typing] {
                assert!(product.adopt_original_request_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap());
                assert_eq!(product.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), typing_identity);
            }
            for product in [&native_ensures_single, &recovered_native_single] {
                assert!(product.adopt_original_request_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap());
                assert_eq!(product.obligation_identity_with_ensures(
                    &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), single_identity);
            }
            let (recovered_single, recovered_fingerprint) = consume_ensures_single(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            assert_eq!(recovered_fingerprint, single_fingerprint);
            for retained in [&consumed_single, &recovered_single] {
                assert_eq!(retained.request(), &request);
                assert_eq!(retained.descriptor(), &single);
                assert!(retained.matches_source_with_ensures(
                    &source, &typed, collected.env(), &core, &request).unwrap());
            }
            let (recovered_typing, recovered_fingerprint) = consume_ensures_typing(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            assert_eq!(recovered_fingerprint, typing_fingerprint);
            for retained in [&consumed_typing, &recovered_typing] {
                assert_eq!(retained.request(), &request);
                assert_eq!(retained.descriptor(), &typing);
                assert!(retained.matches_source_with_ensures(
                    &source, &typed, collected.env(), &core, &request).unwrap());
            }
            let (recovered_e4, recovered_fingerprint) = consume_ensures_e4(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            assert_eq!(recovered_fingerprint, e4_fingerprint);
            for retained in [&consumed_e4, &recovered_e4] {
                assert_eq!(retained.request(), &request);
                assert_eq!(retained.descriptor(), &e4);
                assert!(retained.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap());
            }
            assert_eq!(consume_e4(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithms.unary_child.invalid_request");
            assert_eq!(NativeE4::from_source(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithms.unary_child.invalid_request");
            assert_eq!(consume_e2(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(NativeE2::from_source(&source, &typed, collected.env(), &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(check_ensures_e2(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &denied, &[]).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(select_ensures_e2(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(project_ensures_e2(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(native.adopt_original_request(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert_eq!(native.obligation_identity(&source, &typed, collected.env(), &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e2_policy_rejected");
            assert!(!native.adopt_original_request(&source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap());
            assert_eq!(native.obligation_identity(&source, &typed, collected.env(), &cloned_core, &request, &denied).unwrap(), None);
            assert_eq!(association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), identity);
            let recovered_native = NativeE2::from_source(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
            for product in [&native, &recovered_native] {
                assert!(product.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
                assert_eq!(product.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), identity);
            }
            let (recovered, recovered_fingerprint) = consume_e2(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap();
            assert_eq!(recovered_fingerprint, fingerprint);
            for retained in [&consumed, &recovered] {
                assert_eq!(retained.request(), &request);
                assert_eq!(retained.descriptor(), &product_before);
                assert!(retained.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
            }
            assert_eq!(check_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), checked_e4);
            assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), produced_e4);
            assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), handoff_e4);
            assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), trusted_e4);
            assert_eq!([
                select_ensures_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                select_ensures_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                select_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                select_ensures_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            ], prerequisite_selections);
            assert_eq!(select_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), e4_selection);
            assert_eq!(project_ensures_e4(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), e4_projection);
            assert_eq!([
                project_ensures_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                project_ensures_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                project_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                project_ensures_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            ], prerequisite_projections);
            assert_eq!(project_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), projected_roles);
            assert_eq!(check_ensures_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), checked_e2);
            assert_eq!(check_ensures_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), checked_typing);
            assert_eq!(check_ensures_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), checked_single);
            assert_eq!(check_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &policy).unwrap(), checked_inhabitation_evidence);
            assert_eq!([
                produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            ], produced_prerequisites);
            assert_eq!([
                produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            ], prerequisite_metadata);
            assert_eq!([
                produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            ], prerequisite_handoffs);
            assert_eq!([
                produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
                produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &policy).unwrap(),
            ], prerequisite_trusted);
            assert_eq!(denied, denied_before);
        }
        assert_eq!(generate(&source, &typed, collected.env(), &core, &request).unwrap(), e2);
        assert_eq!(generate(&source, &typed, collected.env(), &core.clone(), &request).unwrap(), e2);
        assert_eq!(generate_e4(&source, &typed, collected.env(), &core, &request).unwrap(), e4);
        assert_eq!(generate_e4(&source, &typed, collected.env(), &core.clone(), &request).unwrap(), e4);
        assert_eq!((core.clone(), request.clone()), inputs_before);
        assert_eq!(e2, product_before);
        assert_eq!(e1, e1_before);
        assert_eq!(checked_e1, e1_before);
        assert!(std::ptr::eq(checked_inhabitation.core(), &core));
        assert_eq!(checked_inhabitation.binder(), result.var);
        assert_eq!(checked_inhabitation.context(), &[guard]);
        assert_eq!(checked_inhabitation.checker_schema_version(), 1);
        assert_eq!((e2.clone(), e4.clone()), prior_products);
        assert_eq!(e4_association.request(), &request);
        assert_eq!(e4_association.descriptor(), &e4);
        for retained in [&association, &schema_association, &consumed] {
            assert_eq!(retained.request(), &request);
            assert_eq!(retained.descriptor(), &product_before);
            assert!(retained.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
        }
        let callee = core.algorithms().get(request.callee).unwrap();
        assert_eq!((callee.declared_terminating, caller.declared_terminating), (flags[0], flags[1]));
        assert_eq!(caller.contracts.ensures.len(), 1);
        let equality_id = caller.contracts.ensures[0];
        let equality = core.formulas().get(equality_id).unwrap();
        let CoreFormulaKind::Equals { left, right } = equality.kind else { panic!("caller equality") };
        assert_ne!(request.caller_result, caller.params[0].var);
        assert_ne!(request.formal, caller.params[0].var);
        assert_eq!(equality.source.anchor, CoreSourceAnchor::SourceRange(formula.source_range));
        assert_eq!(equality.source.provenance, vec![CoreProvenance::new(CoreProvenancePhase::Checker,
            format!("algorithm/source-node#{}", formula.site.node().index()))]);
        assert_eq!(core.source_map().formula_sources.get(&equality_id), Some(&equality.source));
        for (id, var, site, spelling) in [(left, request.caller_result, &formula.terms[0], "result"), (right, caller.params[0].var, &formula.terms[1], actual)] {
            let term = core.terms().get(id).unwrap();
            assert_eq!(term.kind, CoreTermKind::Var(var));
            let start = if spelling == "result" { formula.source_range.start } else { formula.source_range.end - spelling.len() };
            assert_eq!(term.source.anchor, CoreSourceAnchor::SourceRange(range(start, spelling.len())));
            assert_eq!(term.source.provenance, vec![CoreProvenance::new(CoreProvenancePhase::Checker,
                format!("algorithm/source-node#{}", site.node().index()))]);
            assert_eq!(core.source_map().term_sources.get(&id), Some(&term.source));
        }
        assert_eq!(core.terms().get(request.application).unwrap().kind, CoreTermKind::Apply { functor: callee.symbol.clone(), args: vec![request.actual] });
        assert_eq!(core.terms().get(request.actual).unwrap().kind, CoreTermKind::Var(caller.params[0].var));
        assert_eq!(core.algorithm_statements().get(request.statement).unwrap().kind, CoreAlgorithmStmtKind::Return(Some(request.application)));
        assert_eq!(callee.contracts, Default::default());
        assert!(caller.contracts.requires.is_empty() && caller.contracts.invariants.is_empty()
            && caller.contracts.assertions.is_empty() && caller.contracts.decreasing.is_empty());
        assert!(core.obligation_seeds().is_empty() && core.generated().is_empty()
            && core.proofs().is_empty() && core.diagnostics().is_empty());
        for _ in 0..2 {
            for retained in [&single_association, &schema_single, &consumed_single] {
                assert_eq!(retained.request(), &request);
                assert_eq!(retained.descriptor(), &single);
                assert!(retained.matches_source_with_ensures(
                    &source, &typed, collected.env(), &core, &request).unwrap());
            }
            assert_eq!(generate_single(&source, &typed, collected.env(), &core, &request).unwrap(), single);
            assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap(), single);
            assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap(), (single.clone(), single_schema));
            assert_eq!(generate_single(&source, &typed, collected.env(), &core.clone(), &request).unwrap(), single);
            assert_eq!(check_single(&source, &typed, collected.env(), &core.clone(), &request).unwrap(), single);
            assert_eq!(check_single_schema(&source, &typed, collected.env(), &core.clone(), &request).unwrap(), (single.clone(), single_schema));
            assert!(e1_association.matches_source_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap());
            assert_eq!(e1_association.request(), &request);
            assert_eq!(e1_association.descriptor(), &e1_before);
            assert!(native_ensures_e4.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap());
            assert!(native_ensures_e1.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap());
            assert!(native_ensures_typing.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap());
            assert_eq!(native_ensures_typing.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), typing_identity);
            assert_eq!(native_ensures_e1.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), inhabitation_identity);
            assert!(native_ensures_single.adopt_original_request_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap());
            assert_eq!(native_ensures_single.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), single_identity);
            assert!(native.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
            assert_eq!(native.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), identity);
            assert_eq!(canonical_caller_e2(&source, &typed, collected.env(), &core, &request).unwrap(), raw);
            assert_eq!(canonical_ensures_typing(&source, &typed, collected.env(), &core, &request).unwrap(), typing_raw);
            assert_eq!(canonical_ensures_single(&source, &typed, collected.env(), &core, &request).unwrap(), single_raw);
            assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap(), inhabitation_raw);
            assert_eq!(typing_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), typing_identity);
            assert_eq!(single_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), single_identity);
            assert_eq!(e1_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), inhabitation_identity);
            assert_eq!(canonical_ensures_e4(&source, &typed, collected.env(), &core, &request).unwrap(), ensures_raw);
            assert_eq!(e4_association.obligation_identity_with_ensures(
                &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), ensures_identity);
            assert_eq!(association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), identity);
            assert_eq!(lower_source_unary_child_call(&check_source_unary_child_call(&source, collected.env(), &typed).unwrap()).unwrap(), (core.clone(), request.clone()));
        }
        assert!(check_source_algorithm_types(&source, typed.nodes(), collected.env()).is_err());
        assert!(lower_source_algorithms(&checks[1]).is_err());
        for algorithm in checks {
            assert!(mizar_vc::generator::generate_source_algorithm_direct_return_requests(&source, algorithm, collected.env(), &core,
                super::super::shared::snapshot_id(0), &mizar_vc::vc_ir::GenerationSchemaVersion::new("caller-ensures"),
                &mizar_vc::vc_ir::VcSchemaVersion::new("caller-ensures")).is_err());
        }
        let error = mizar_vc::generator::generate_source_unary_child_call_descriptor(&source, &typed, collected.env(), &core, &request).unwrap_err();
        assert_eq!(error, "algorithms.unary_child.invalid_request");
        assert_eq!(E4Association::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), error);
        assert_eq!(e4_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(e4_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(E1Association::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), error);
        assert_eq!(TypingAssociation::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), error);
        assert_eq!(e1_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(schema_typing.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(consumed_typing.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(consumed_typing.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(e1_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        for retained in [&single_association, &schema_single, &consumed_single] {
            assert_eq!(retained.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
            assert_eq!(retained.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        }
        assert_eq!(schema_typing.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(TypingAssociation::from_source_with_schema(
            &source, &typed, collected.env(), &core, &request).err().unwrap(),
            mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
        for current_policy in [&policy, &policy.clone().with_kernel_evidence_formats([])] {
            assert_eq!(NativeTyping::from_source(
                &source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error);
            assert_eq!(NativeSingle::from_source(
                &source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error);
            assert_eq!(consume_typing(
                &source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error);
            assert_eq!(mizar_proof::status::NativeUnaryCallerE1Inhabitation::from_source(
                &source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error);
            assert_eq!(native_ensures_e1.adopt_original_request(
                &source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_typing.adopt_original_request(
                &source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_single.adopt_original_request(
                &source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_e1.obligation_identity(
                &source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_typing.obligation_identity(
                &source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_single.obligation_identity(
                &source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error);
        }
        assert!(e1_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap());
        assert_eq!(native_ensures_e4.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap_err(), error);
        assert_eq!(native_ensures_e4.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap_err(), error);
        assert!(e4_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap());
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e4_request(
            &source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_inhabitation_request(
            &source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
            &source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(canonical_unary_child(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(canonical_caller_e4(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(canonical_caller_e1(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(canonical_caller_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(canonical_caller_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), error);
        assert_eq!(mizar_proof::status::SourceUnaryChildCallAssociation::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), error);
        assert_eq!(SingleAssociation::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), error);
        assert_eq!(consume_single(&source, &typed, collected.env(), &core, &request, &policy).err().unwrap(), error);
        assert_eq!((source, typed, collected.env().clone()), before);
    }
    assert!(cross_wire_refused);
    assert!(prerequisite_cross_wire_refused.into_iter().all(|refused| refused));
}

#[test]
fn unary_caller_e2_refuses_request_core_and_authentication_drift_atomically() {
    use mizar_proof::status::NativeUnaryCallerE1Inhabitation as NativeE1;
    use mizar_proof::status::SourceUnaryCallerE1TypingAssociation as TypingAssociation;
    use mizar_proof::status::{SourceUnaryCallerE1InhabitationAssociation as E1Association, SourceUnaryCallerE2Association as E2Association, SourceUnaryCallerE4Association as E4Association,
        NativeUnaryCallerE4Existential as NativeE4};
    use mizar_checker::{type_checker::check_source_unary_child_call as check,
        typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNodeKind}};
    use mizar_core::{core_ir::*, elaborator::lower_source_unary_child_call as lower};
    use mizar_vc::generator::{check_source_unary_child_call_caller_e2_request as check_e2,
        check_source_unary_child_call_caller_e2_request_with_schema as check_e2_schema,
        generate_source_unary_child_call_caller_e2_request as generate,
        generate_source_unary_child_call_caller_ensures_e4_request as generate_e4,
        generate_source_unary_child_call_caller_ensures_e1_inhabitation_request as generate_e1,
        generate_source_unary_child_call_caller_ensures_e1_typing_request as generate_typing,
        generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request as generate_single,
        check_source_unary_child_call_caller_ensures_e1_single_valuedness_request as check_single,
        check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema as check_single_schema,
        check_source_unary_child_call_caller_ensures_e1_typing_request as check_typing,
        check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema as check_typing_schema,
        check_source_unary_child_call_caller_ensures_e1_inhabitation_result as check_e1,
        check_source_unary_child_call_caller_ensures_e4_result as check_e4};
    let text = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object ensures result = b do return child(b); end; end;";
    let (source, nodes, collected, _) = source_registration_formula_inputs(text, "unary-child", "e2_drift", 0);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let checked = check(&source, symbols, &typed).unwrap();
    let (core, request) = lower(&checked).unwrap();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone());
    let genuine = generate(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_e4 = generate_e4(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_e1 = generate_e1(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_typing = generate_typing(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_single = generate_single(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(check_single(&source, &typed, symbols, &core, &request).unwrap(), genuine_single);
    assert_eq!(check_single_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine_single.clone(), 1));
    let old_single_association = SingleAssociation::from_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap();
    let (single_association, association_single_schema) = SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(single_association.request(), old_single_association.request());
    assert_eq!(single_association.descriptor(), old_single_association.descriptor());
    assert_eq!((single_association.descriptor().clone(), association_single_schema),
        check_single_schema(&source, &typed, symbols, &core, &request).unwrap());
    assert_eq!(check_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing);
    let e4_association = E4Association::from_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap();
    let e1_association = E1Association::from_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap();
    let (typing_association, typing_schema) = TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!((typing_association.descriptor().clone(), typing_schema),
        check_typing_schema(&source, &typed, symbols, &core, &request).unwrap());
    let policy = mizar_proof::policy::VerifierPolicy::default();
    let (consumed_single, single_fingerprint) = consume_ensures_single(
        &source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(single_fingerprint, policy.policy_fingerprint());
    assert_eq!(consumed_single.request(), &request);
    assert_eq!(consumed_single.descriptor(), &genuine_single);
    let (consumed_typing, typing_fingerprint) = consume_ensures_typing(
        &source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(typing_fingerprint, policy.policy_fingerprint());
    assert_eq!(consumed_typing.request(), &request);
    assert_eq!(consumed_typing.descriptor(), &genuine_typing);
    let denied = policy.clone().with_kernel_evidence_formats([]);
    let policies_before = (policy.clone(), denied.clone());
    let native_ensures_e4 = NativeE4::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let native_ensures_e1 = NativeE1::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let native_ensures_typing = NativeTyping::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let native_ensures_single = NativeSingle::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let original_e4_evidence = check_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let original_e4_wire = produce_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let original_e4_handoff = produce_ensures_e4_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!((&original_e4_handoff.0, &original_e4_handoff.1, &original_e4_handoff.2, &original_e4_handoff.3),
        (&original_e4_wire.0, &original_e4_wire.1, &original_e4_wire.2, &original_e4_wire.3));
    let original_e4_trusted = produce_ensures_e4_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!((&original_e4_wire.0, &original_e4_wire.1), (&original_e4_evidence.0, &original_e4_evidence.1));
    assert!(original_e4_wire.3.is_some());
    let original_prerequisite_selections = [
        select_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        select_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        select_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        select_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(),
    ];
    let original_e4_selection = select_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let original_e4_projection = project_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let original_prerequisite_projections = [
        project_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        project_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        project_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        project_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(),
    ];
    let original_roles = project_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(original_roles, (
        original_prerequisite_projections[0].clone(), original_prerequisite_projections[1].clone(),
        original_prerequisite_projections[2].clone(), original_prerequisite_projections[3].clone(), original_e4_projection.clone(),
    ));
    let original_checked_wires = [
        produce_ensures_typing_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_single_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_inhabitation_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_e2_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
    ];
    let original_metadata = [
        produce_ensures_typing_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_single_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_inhabitation_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_e2_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
    ];
    let original_handoffs = [
        produce_ensures_typing_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_single_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_inhabitation_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_e2_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
    ];
    let original_trusted = [
        produce_ensures_typing_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_single_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_inhabitation_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        produce_ensures_e2_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
    ];
    let original_evidence = check_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let native = NativeE2::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert!(native.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
    let (consumed, fingerprint) = consume_e2(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let association = E2Association::from_source(&source, &typed, symbols, &core, &request).unwrap();
    let (schema_association, schema) = E2Association::from_source_with_schema(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!((schema_association.descriptor().clone(), schema), check_e2_schema(&source, &typed, symbols, &core, &request).unwrap());
    let genuine_raw = canonical_caller_e2(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_ensures_raw = canonical_ensures_e4(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_typing_raw = canonical_ensures_typing(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_single_raw = canonical_ensures_single(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_inhabitation_raw = canonical_ensures_inhabitation(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_typing_identity = typing_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap();
    let genuine_single_identity = single_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap();
    let genuine_inhabitation_identity = e1_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap();
    let genuine_ensures_identity = e4_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap();
    let genuine_identity = association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
    let callee = core.algorithms().get(request.callee).unwrap();
    let caller = core.algorithms().get(request.caller).unwrap();
    let equality = caller.contracts.ensures[0];
    let mizar_vc::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns { algorithm, flow, statement, input, result } = genuine.1[0].shape else { panic!("caller E2 target") };
    let target = (algorithm, flow, statement, (input.var, input.definition), (result.var, result.definition));
    let conclusion = [target.4, target.3];
    let guard = caller.params[0].ty_guard.unwrap();
    let callee_flow = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.callee];
    assert!(mizar_kernel::checker::check_unary_caller_return_postcondition(&core, &request, callee_flow, target, result.var, conclusion, &[guard]));
    let invalid = "algorithms.unary_child.invalid_caller_e2_request";
    for mutation in 0..17 {
        let mut changed = request.clone();
        match mutation {
            0 => changed.callee = request.caller,
            1 => changed.caller = request.callee,
            2 => changed.application = request.actual,
            3 => changed.statement = callee.statements[0],
            4 => changed.actual = request.application,
            5 => changed.formal = request.callee_result,
            6 => changed.callee_result = request.formal,
            7 => changed.caller_result = request.formal,
            8 => changed.callee = CoreAlgorithmId::new(usize::MAX),
            9 => changed.caller = CoreAlgorithmId::new(usize::MAX),
            10 => changed.application = CoreTermId::new(usize::MAX),
            11 => changed.statement = CoreAlgorithmStmtId::new(usize::MAX),
            12 => changed.actual = CoreTermId::new(usize::MAX),
            13 => changed.formal = CoreVarId::new(usize::MAX),
            14 => changed.callee_result = CoreVarId::new(usize::MAX),
            15 => changed.caller_result = CoreVarId::new(usize::MAX),
            16 => { std::mem::swap(&mut changed.callee, &mut changed.caller); std::mem::swap(&mut changed.callee_result, &mut changed.caller_result); }
            _ => unreachable!(),
        }
        let changed_before = changed.clone();
        assert_eq!(generate(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(generate_e4(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(generate_e1(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(generate_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(generate_single(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(check_single(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(check_single_schema(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(check_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(check_typing_schema(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(check_e1(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(check_e4(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(E4Association::from_source_with_ensures(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(E1Association::from_source_with_ensures(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(TypingAssociation::from_source_with_ensures(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(SingleAssociation::from_source_with_ensures(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(e4_association.matches_source_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(canonical_ensures_e4(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(canonical_ensures_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(canonical_ensures_single(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(canonical_ensures_inhabitation(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(e4_association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(typing_association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(single_association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(e1_association.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(e1_association.matches_source_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(typing_association.matches_source_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(single_association.matches_source_with_ensures(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(check_e2(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(check_e2_schema(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(E2Association::from_source(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        assert_eq!(E2Association::from_source_with_schema(&source, &typed, symbols, &core, &changed).err().unwrap(), invalid, "request {mutation}");
        for current_policy in [&policy, &denied] {
            assert_eq!(consume_ensures_typing(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(check_ensures_typing(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, symbols, &core, &changed, current_policy, &[]).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_typing_metadata(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_typing_handoff(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_typing_trusted(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(select_ensures_typing(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(project_ensures_typing(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(project_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(check_ensures_single(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_single_checked_wire(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(consume_ensures_single_checked_wire(&source, &typed, symbols, &core, &changed, current_policy, &[]).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_single_metadata(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_single_handoff(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_single_trusted(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(select_ensures_single(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(project_ensures_single(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(check_ensures_inhabitation(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, symbols, &core, &changed, current_policy, &[]).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(select_ensures_inhabitation(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(project_ensures_inhabitation(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(accept_ensures_e1(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(accept_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(consume_ensures_single(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(consume_ensures_e4(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(check_ensures_e4(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_e4_handoff(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, symbols, &core, &changed, current_policy, &[]).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_e4(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_e4_trusted(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(select_ensures_e4(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(project_ensures_e4(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(consume_e2(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(NativeE2::from_source(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), invalid, "request {mutation}");
            assert_eq!(check_ensures_e2(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, symbols, &core, &changed, current_policy, &[]).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_e2_metadata(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_e2_handoff(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(produce_ensures_e2_trusted(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(select_ensures_e2(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(project_ensures_e2(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native.adopt_original_request(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
            assert_eq!(native.obligation_identity(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), invalid, "request {mutation}");
        }
        assert_eq!(association.matches_source(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(canonical_caller_e2(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert_eq!(association.obligation_identity(&source, &typed, symbols, &core, &changed).unwrap_err(), invalid, "request {mutation}");
        assert!(!mizar_kernel::checker::check_unary_caller_return_postcondition(&core, &changed, callee_flow, target, result.var, conclusion, &[guard]), "E2 request {mutation}");
        assert_eq!(mizar_kernel::checker::check_unary_caller_return_postcondition_schema(&core, &changed, callee_flow, target, result.var, conclusion, &[guard]), None, "E2 request {mutation}");
        assert_eq!(changed, changed_before);
    }
    let parts = CoreIrParts {
        source_id: core.source_id(), module_id: core.module_id().clone(), items: core.items().clone(),
        terms: core.terms().clone(), formulas: core.formulas().clone(), definitions: core.definitions().clone(),
        proofs: core.proofs().clone(), proof_nodes: core.proof_nodes().clone(), algorithms: core.algorithms().clone(),
        algorithm_statements: core.algorithm_statements().clone(), generated: core.generated().clone(),
        obligation_seeds: core.obligation_seeds().clone(), source_map: core.source_map().clone(), diagnostics: core.diagnostics().clone(),
    };
    let mut module_drift = parts.clone();
    module_drift.module_id = ResolverModuleId::new(core.module_id().package().clone(), mizar_session::ModulePath::new("foreign"));
    let mut structural_terms = vec![request.actual, request.application];
    let CoreAlgorithmStmtKind::Return(Some(returned)) = core.algorithm_statements().get(callee.statements[0]).unwrap().kind else { panic!("callee Return") };
    structural_terms.push(returned);
    for slot in callee.params.iter().chain(callee.result.iter()).chain(caller.params.iter()).chain(caller.result.iter()) {
        let CoreFormulaKind::TypePred { subject, .. } = core.formulas().get(slot.ty_guard.unwrap()).unwrap().kind else { panic!("object guard") };
        structural_terms.push(subject);
    }
    let mut changes = vec![(module_drift, true)];
    // Every retained slot, contract, statement and source participates in authentication.
    for (id, algorithm) in core.algorithms().iter() {
        for mutation in 0..24 {
            let mut p = parts.clone();
            let a = p.algorithms.get_mut(id).unwrap();
            match mutation {
                0 => a.declared_terminating = true,
                1 => a.item = if id == request.caller { callee.item } else { caller.item },
                2 => a.symbol = if id == request.caller { callee.symbol.clone() } else { caller.symbol.clone() },
                3 => a.params.clear(),
                4 => a.params[0].var = request.caller_result,
                5 => a.params[0].role = CoreVarRole::new("drift"),
                6 => a.params[0].ty_guard = None,
                7 => a.params[0].source_name = Some("drift".into()),
                8 => a.params[0].source.provenance.push(CoreProvenance::new(CoreProvenancePhase::Checker, "drift")),
                9 => a.result = None,
                10 => a.result.as_mut().unwrap().var = request.formal,
                11 => a.result.as_mut().unwrap().role = CoreVarRole::new("drift"),
                12 => a.result.as_mut().unwrap().ty_guard = None,
                13 => a.result.as_mut().unwrap().source_name = Some("drift".into()),
                14 => a.result.as_mut().unwrap().source.provenance.push(CoreProvenance::new(CoreProvenancePhase::Checker, "drift")),
                15 => a.contracts.requires.push(equality),
                16 => if id == request.caller { a.contracts.ensures.clear(); } else { a.contracts.ensures.push(equality); },
                17 => a.contracts.invariants.push(equality),
                18 => a.contracts.assertions.push(equality),
                19 => a.contracts.decreasing.push(request.actual),
                20 => a.statements.clear(),
                21 => a.ghost_effects.push("drift".into()),
                22 => a.source.provenance.push(CoreProvenance::new(CoreProvenancePhase::Checker, "drift")),
                23 => { let diagnostic = p.diagnostics.insert(CoreDiagnostic::error(CoreDiagnosticClass::UnresolvedSemanticInput, "drift", algorithm.source.clone())); a.diagnostics.push(diagnostic); }
                _ => unreachable!(),
            }
            let structural_success = matches!(mutation, 0 | 1 | 7 | 8 | 13..=19 | 22)
                || (mutation == 2 && id == request.caller);
            changes.push((p, structural_success));
        }
    }
    for (id, term) in core.terms().iter() {
        for source_only in [false, true] {
            let mut p = parts.clone();
            let t = p.terms.get_mut(id).unwrap();
            if source_only { t.source.provenance.push(CoreProvenance::new(CoreProvenancePhase::Checker, "drift")); p.source_map.term_sources.insert(id, t.source.clone()); }
            else { t.kind = CoreTermKind::Tuple(vec![]); }
            assert_ne!(t, term);
            changes.push((p, source_only || !structural_terms.contains(&id)));
        }
    }
    for (id, _) in core.formulas().iter() {
        for mutation in 0..3 {
            let mut p = parts.clone();
            let f = p.formulas.get_mut(id).unwrap();
            match mutation {
                0 => f.kind = CoreFormulaKind::True,
                1 => { f.source.provenance.push(CoreProvenance::new(CoreProvenancePhase::Checker, "drift")); p.source_map.formula_sources.insert(id, f.source.clone()); }
                2 => match &mut f.kind {
                    CoreFormulaKind::Equals { left, right } => std::mem::swap(left, right),
                    CoreFormulaKind::TypePred { ty, .. } => *ty = "set".into(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
            changes.push((p, mutation == 1 || id == equality));
        }
    }
    for (id, _) in core.algorithm_statements().iter() {
        for mutation in 0..3 {
            let mut p = parts.clone();
            let statement = p.algorithm_statements.get_mut(id).unwrap();
            match mutation {
                0 => statement.kind = CoreAlgorithmStmtKind::Return(None),
                1 => { statement.source.provenance.push(CoreProvenance::new(CoreProvenancePhase::Checker, "drift")); p.source_map.algorithm_sources.insert(id, statement.source.clone()); }
                2 => statement.diagnostics.push(p.diagnostics.insert(CoreDiagnostic::error(CoreDiagnosticClass::UnresolvedSemanticInput, "drift", statement.source.clone()))),
                _ => unreachable!(),
            }
            changes.push((p, mutation == 1));
        }
    }
    for (id, _) in core.items().iter() {
        for mutation in 0..7 {
            let mut p = parts.clone();
            let item = p.items.get_mut(id).unwrap();
            match mutation {
                0 => item.symbol = if id == caller.item { callee.symbol.clone() } else { caller.symbol.clone() },
                1 => item.kind = CoreItemKind::Theorem,
                2 => item.status = CoreItemStatus::Partial,
                3 => item.dependencies.push(id),
                4 => { item.source.provenance.push(CoreProvenance::new(CoreProvenancePhase::Checker, "drift")); p.source_map.item_sources.insert(id, item.source.clone()); }
                5 => item.diagnostics.push(p.diagnostics.insert(CoreDiagnostic::error(CoreDiagnosticClass::UnresolvedSemanticInput, "drift", item.source.clone()))),
                6 => item.visibility = "drift".into(),
                _ => unreachable!(),
            }
            changes.push((p, mutation != 5));
        }
    }
    for mutation in 0..5 {
        let mut p = parts.clone();
        match mutation {
            0 | 1 => { let CoreFormulaKind::Equals { left, right } = &mut p.formulas.get_mut(equality).unwrap().kind else { unreachable!() }; if mutation == 0 { *left = request.actual; } else { *right = request.application; } }
            2 | 3 => { let CoreTermKind::Apply { functor, args } = &mut p.terms.get_mut(request.application).unwrap().kind else { unreachable!() }; if mutation == 2 { *functor = caller.symbol.clone(); } else { args[0] = request.application; } }
            4 => {
                p.algorithm_statements.get_mut(request.statement).unwrap().owner = request.callee;
                p.algorithm_statements.get_mut(callee.statements[0]).unwrap().owner = request.caller;
                p.algorithms.get_mut(request.callee).unwrap().statements = caller.statements.clone();
                p.algorithms.get_mut(request.caller).unwrap().statements = callee.statements.clone();
            }
            _ => unreachable!(),
        }
        changes.push((p, mutation < 2));
    }
    // Otherwise empty tables are part of the whole-Core comparison as well.
    for mutation in 0..6 {
        let mut p = parts.clone();
        let source_ref = caller.source.clone();
        match mutation {
            0 => { let id = p.definitions.insert(CoreDefinition { owner: CoreDefinitionOwner::for_item(caller.item), symbol: caller.symbol.clone(), params: vec![], body: DefinitionBody::Term(request.actual), expansion: ExpansionPolicy::Opaque, correctness: vec![], generated_dependencies: vec![], source: source_ref.clone() }); p.source_map.definition_sources.insert(id, source_ref); }
            1 | 2 => {
                let node = p.proof_nodes.insert(CoreProofNode { kind: CoreProofNodeKind::Sequence { children: vec![] }, source: source_ref.clone(), diagnostics: vec![] });
                p.source_map.proof_sources.insert(node, source_ref.clone());
                if mutation == 2 { p.proofs.insert(CoreProof { item: caller.item, proposition: equality, root: node, status: CoreProofStatus::Open, source: source_ref }); }
            }
            3 => { let id = p.generated.insert(GeneratedOrigin { owner: caller.item, kind: GeneratedOriginKind::TypePredicate, key: "drift".into(), functor: None, params: vec![], evidence: vec![], source: source_ref.clone() }); p.source_map.generated_sources.insert(id, source_ref); }
            4 => { let id = p.obligation_seeds.insert(ObligationSeed { owner: caller.item, kind: ObligationSeedKind::AlgorithmContract, goal: Some(equality), context: vec![], local_path: "drift".into(), label: None, semantic_origin: "drift".into(), provenance: vec![], source: source_ref.clone(), core_refs: vec![], status: ObligationSeedStatus::Active, diagnostics: vec![] }); p.source_map.obligation_sources.insert(id, source_ref); }
            5 => { p.diagnostics.insert(CoreDiagnostic::error(CoreDiagnosticClass::UnresolvedSemanticInput, "drift", source_ref)); }
            _ => unreachable!(),
        }
        changes.push((p, mutation != 5));
    }
    let mut nodes: Vec<_> = typed.nodes().iter().map(|(_, node)| node.clone()).collect();
    nodes[checked.application().index()].kind = TypedNodeKind::new("ForgedApplication");
    let mut forged = TypedAst::try_new(TypedAstParts {
        source_id: typed.source_id(), module_id: typed.module_id().clone(), resolved_root: typed.resolved_root(),
        source_context: None, source_type: None, source_attribute: None,
        nodes: TypedArena::try_new(typed.nodes().root(), nodes).unwrap(),
        contexts: Default::default(), types: Default::default(), facts: Default::default(),
        coercions: Default::default(), initial_obligations: Default::default(), diagnostics: Default::default(),
    }).unwrap();
    let _ = forged.install_source_nodes(&source);
    let forged_before = forged.clone();
    let forged_error = check(&source, symbols, &forged).unwrap_err();
    let mut wrong_request = request.clone();
    wrong_request.caller = request.callee;
    assert_eq!(generate(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(generate_e4(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(generate_e1(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(generate_typing(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(generate_single(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(check_single(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(check_single_schema(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(check_typing(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(check_typing_schema(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(check_e1(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(check_e4(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(E4Association::from_source_with_ensures(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(E1Association::from_source_with_ensures(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(TypingAssociation::from_source_with_ensures(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(SingleAssociation::from_source_with_ensures(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(e4_association.matches_source_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(canonical_ensures_e4(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(canonical_ensures_typing(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(canonical_ensures_single(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(canonical_ensures_inhabitation(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(e4_association.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(typing_association.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(single_association.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(e1_association.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(e1_association.matches_source_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(typing_association.matches_source_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(single_association.matches_source_with_ensures(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(check_e2(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(check_e2_schema(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(E2Association::from_source(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    assert_eq!(E2Association::from_source_with_schema(&source, &forged, symbols, &core, &request).err().unwrap(), forged_error);
    for current_policy in [&policy, &denied] {
        assert_eq!(consume_ensures_typing(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(check_ensures_typing(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_typing_checked_wire(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(consume_ensures_typing_checked_wire(&source, &forged, symbols, &core, &request, current_policy, &[]).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_typing_metadata(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_typing_handoff(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_typing_trusted(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(select_ensures_typing(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(project_ensures_typing(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(project_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(check_ensures_single(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_single_checked_wire(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(consume_ensures_single_checked_wire(&source, &forged, symbols, &core, &request, current_policy, &[]).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_single_metadata(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_single_handoff(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_single_trusted(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(select_ensures_single(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(project_ensures_single(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(check_ensures_inhabitation(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &forged, symbols, &core, &request, current_policy, &[]).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_inhabitation_metadata(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_inhabitation_handoff(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_inhabitation_trusted(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(select_ensures_inhabitation(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(project_ensures_inhabitation(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(accept_ensures_e1(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(accept_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(consume_ensures_single(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(consume_ensures_e4(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(check_ensures_e4(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_e4_handoff(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(consume_ensures_e4_checked_wire(&source, &forged, symbols, &core, &request, current_policy, &[]).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_e4(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_e4_trusted(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(select_ensures_e4(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(project_ensures_e4(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(NativeE4::from_source_with_ensures(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(NativeE1::from_source_with_ensures(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(NativeTyping::from_source_with_ensures(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(NativeSingle::from_source_with_ensures(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(consume_e2(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(NativeE2::from_source(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), forged_error);
        assert_eq!(check_ensures_e2(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_e2_checked_wire(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(consume_ensures_e2_checked_wire(&source, &forged, symbols, &core, &request, current_policy, &[]).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_e2_metadata(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_e2_handoff(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(produce_ensures_e2_trusted(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(select_ensures_e2(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(project_ensures_e2(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native.adopt_original_request(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
        assert_eq!(native.obligation_identity(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), forged_error);
    }
    assert_eq!(association.matches_source(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(canonical_caller_e2(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    assert_eq!(association.obligation_identity(&source, &forged, symbols, &core, &request).unwrap_err(), forged_error);
    for (index, (p, structural_success)) in changes.into_iter().enumerate() {
        let changed = CoreIr::try_new(p).unwrap_or_else(|error| panic!("Core {index}: {error}"));
        assert_ne!(changed, core, "Core {index}");
        let changed_before = changed.clone();
        assert_eq!(generate(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(generate_e4(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(generate_e1(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(generate_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(generate_single(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(check_single(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(check_single_schema(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(check_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(check_typing_schema(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(check_e1(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(check_e4(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(E4Association::from_source_with_ensures(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(E1Association::from_source_with_ensures(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(TypingAssociation::from_source_with_ensures(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(SingleAssociation::from_source_with_ensures(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(e4_association.matches_source_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(canonical_ensures_e4(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(canonical_ensures_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(canonical_ensures_single(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(canonical_ensures_inhabitation(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(e4_association.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(typing_association.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(single_association.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(e1_association.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(e1_association.matches_source_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(typing_association.matches_source_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(single_association.matches_source_with_ensures(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(check_e2(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(check_e2_schema(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(E2Association::from_source(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(E2Association::from_source_with_schema(&source, &typed, symbols, &changed, &request).err().unwrap(), invalid, "Core {index}");
        assert_eq!(association.matches_source(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(canonical_caller_e2(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(association.obligation_identity(&source, &typed, symbols, &changed, &request).unwrap_err(), invalid, "Core {index}");
        assert_eq!(generate(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(generate_e4(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(generate_e1(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(generate_typing(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(generate_single(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(check_single(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(check_single_schema(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(check_typing(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(check_typing_schema(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(check_e1(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(check_e4(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(E4Association::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(E1Association::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(TypingAssociation::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(SingleAssociation::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(e4_association.matches_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(canonical_ensures_e4(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(canonical_ensures_typing(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(canonical_ensures_single(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(canonical_ensures_inhabitation(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(e4_association.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(typing_association.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(single_association.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(e1_association.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(e1_association.matches_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(typing_association.matches_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(single_association.matches_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(check_e2(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(check_e2_schema(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(E2Association::from_source(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        assert_eq!(E2Association::from_source_with_schema(&source, &forged, symbols, &changed, &wrong_request).err().unwrap(), forged_error, "combined {index}");
        for current_policy in [&policy, &denied] {
            assert_eq!(consume_ensures_typing(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(check_ensures_typing(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, symbols, &changed, &request, current_policy, &[]).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_typing_metadata(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_typing_handoff(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_typing_trusted(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(select_ensures_typing(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(project_ensures_typing(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(project_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(check_ensures_single(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_single_checked_wire(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_ensures_single_checked_wire(&source, &typed, symbols, &changed, &request, current_policy, &[]).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_single_metadata(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_single_handoff(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_single_trusted(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(select_ensures_single(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(project_ensures_single(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(check_ensures_inhabitation(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, symbols, &changed, &request, current_policy, &[]).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(select_ensures_inhabitation(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(project_ensures_inhabitation(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(accept_ensures_e1(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(accept_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_ensures_single(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(consume_ensures_e4(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(check_ensures_e4(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_e4_handoff(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, symbols, &changed, &request, current_policy, &[]).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_e4(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_e4_trusted(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(select_ensures_e4(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(project_ensures_e4(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_e2(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(NativeE2::from_source(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), invalid, "Core {index}");
            assert_eq!(check_ensures_e2(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, symbols, &changed, &request, current_policy, &[]).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_e2_metadata(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_e2_handoff(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(produce_ensures_e2_trusted(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(select_ensures_e2(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(project_ensures_e2(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native.adopt_original_request(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(native.obligation_identity(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), invalid, "Core {index}");
            assert_eq!(consume_ensures_typing(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(check_ensures_typing(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_typing_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(consume_ensures_typing_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy, &[]).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_typing_metadata(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_typing_handoff(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_typing_trusted(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(select_ensures_typing(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(project_ensures_typing(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(project_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(check_ensures_single(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_single_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(consume_ensures_single_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy, &[]).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_single_metadata(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_single_handoff(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_single_trusted(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(select_ensures_single(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(project_ensures_single(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(check_ensures_inhabitation(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy, &[]).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_inhabitation_metadata(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_inhabitation_handoff(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_inhabitation_trusted(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(select_ensures_inhabitation(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(project_ensures_inhabitation(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(accept_ensures_e1(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(accept_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(consume_ensures_single(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(consume_ensures_e4(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(check_ensures_e4(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_e4_handoff(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(consume_ensures_e4_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy, &[]).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_e4(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_e4_trusted(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(select_ensures_e4(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(project_ensures_e4(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(NativeE4::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(NativeE1::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(NativeTyping::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(NativeSingle::from_source_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(consume_e2(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(NativeE2::from_source(&source, &forged, symbols, &changed, &wrong_request, current_policy).err().unwrap(), forged_error, "combined {index}");
            assert_eq!(check_ensures_e2(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_e2_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(consume_ensures_e2_checked_wire(&source, &forged, symbols, &changed, &wrong_request, current_policy, &[]).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_e2_metadata(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_e2_handoff(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(produce_ensures_e2_trusted(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(select_ensures_e2(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(project_ensures_e2(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native.adopt_original_request(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
            assert_eq!(native.obligation_identity(&source, &forged, symbols, &changed, &wrong_request, current_policy).unwrap_err(), forged_error, "combined {index}");
        }
        assert_eq!(association.matches_source(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(canonical_caller_e2(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(association.obligation_identity(&source, &forged, symbols, &changed, &wrong_request).unwrap_err(), forged_error, "combined {index}");
        assert_eq!(mizar_kernel::checker::check_unary_caller_return_postcondition(&changed, &request, callee_flow, target, result.var, conclusion, &[guard]), structural_success, "E2 Core {index}");
        assert_eq!(mizar_kernel::checker::check_unary_caller_return_postcondition_schema(&changed, &request, callee_flow, target, result.var, conclusion, &[guard]), structural_success.then_some(1), "E2 Core {index}");
        assert_eq!(changed, changed_before);
    }
    assert!(mizar_kernel::checker::check_unary_caller_return_postcondition(&core, &request, callee_flow, target, result.var, conclusion, &[guard]));
    for (module, edited, known_valid) in [
        ("foreign", text.to_owned(), true),
        ("e2_drift", text.replace("child", "edited"), true),
        ("e2_drift", text.replace("let b be object", "let b be set"), false),
        ("e2_drift", text.replace("return child(b)", "return child(b,b)"), false),
        ("e2_drift", text.replace("return child(b)", "return caller(b)"), false),
        ("e2_drift", text.replace("return child(b);", "var c := b; return child(c);"), false),
    ] {
        let (other_source, nodes, other_collected, _) = source_registration_formula_inputs(&edited, "unary-child", module, 0);
        let other_typed = super::super::source_registration_receiver(&other_source, nodes).unwrap();
        let other_before = (other_source.clone(), other_typed.clone(), other_collected.env().clone());
        if known_valid {
            let checked = check(&other_source, other_collected.env(), &other_typed).unwrap();
            let (other_core, other_request) = lower(&checked).unwrap();
            assert_eq!(project_ensures(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(), (
                project_ensures_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                project_ensures_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                project_ensures_inhabitation(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                project_ensures_e2(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                project_ensures_e4(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
            ));
            assert_eq!(check_ensures_e4(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().0.status(),
                mizar_kernel::checker::KernelCheckStatus::Accepted);
            let fresh_selection = select_ensures_e4(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(fresh_selection.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
            assert_ne!(fresh_selection.selected_candidate_id(), original_e4_selection.selected_candidate_id());
            for ((selection, projected, identity), original) in [
                (select_ensures_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    project_ensures_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source_with_ensures(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().obligation_identity_with_ensures(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap()),
                (select_ensures_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    project_ensures_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    mizar_proof::status::SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().obligation_identity_with_ensures(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap()),
                (select_ensures_inhabitation(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    project_ensures_inhabitation(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    mizar_proof::status::SourceUnaryCallerE1InhabitationAssociation::from_source_with_ensures(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().obligation_identity_with_ensures(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap()),
                (select_ensures_e2(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    project_ensures_e2(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                    mizar_proof::status::SourceUnaryCallerE2Association::from_source(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().obligation_identity(
                        &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap()),
            ].into_iter().zip(&original_prerequisite_selections) {
                assert_eq!(selection.selected_class(), mizar_proof::selection::ProofWinnerClass::DischargedBuiltin);
                assert_ne!(selection.selected_candidate_id(), original.selected_candidate_id());
                let mut merged = merge_artifact_proof_selections([], [
                    VcProofSelection::new(identity.1.vc(), selection)]).unwrap();
                assert_eq!(merged.len(), 1);
                assert_eq!(projected, (project_status(ProofStatusProjectionInput::new(
                    merged.remove(0), policy.clone(), identity.0)).unwrap(), identity.1));
            }
            let original = E4Association::from_source_with_ensures(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap()
                .obligation_identity_with_ensures(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            let mut merged = merge_artifact_proof_selections([], [
                VcProofSelection::new(original.1.vc(), fresh_selection)]).unwrap();
            assert_eq!(merged.len(), 1);
            assert_eq!(project_ensures_e4(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap(),
                (project_status(ProofStatusProjectionInput::new(merged.remove(0), policy.clone(), original.0)).unwrap(), original.1));
            assert_eq!(check_ensures_e2(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().0.status(),
                mizar_kernel::checker::KernelCheckStatus::Accepted);
            assert_eq!(check_ensures_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().0.status(),
                mizar_kernel::checker::KernelCheckStatus::Accepted);
            assert_eq!(check_ensures_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().0.status(),
                mizar_kernel::checker::KernelCheckStatus::Accepted);
            assert_eq!(check_ensures_inhabitation(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().0.status(),
                mizar_kernel::checker::KernelCheckStatus::Accepted);

            assert!(generate(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).is_ok());
            let (fresh_single, fresh_single_schema) = SingleAssociation::from_source_with_ensures_and_schema(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!((fresh_single.descriptor().clone(), fresh_single_schema), check_single_schema(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert_eq!(fresh_single.request(), &other_request);
            assert_eq!(fresh_single.descriptor(), &check_single(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(fresh_single.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            for retained in [&old_single_association, &single_association] {
                assert!(!retained.matches_source_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            }
            let other_e4 = generate_e4(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_e1 = generate_e1(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_typing = generate_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert!(generate_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).is_ok());
            assert_eq!(check_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), generate_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert_eq!(check_single_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), (generate_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), 1));
            assert_eq!(check_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), other_typing);
            assert_eq!(check_typing_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), (other_typing.clone(), 1));
            let mut projected = other_e4.clone();
            let mizar_vc::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns { result, .. } = projected.1[0].shape else { panic!("caller returns") };
            projected.1[0].shape = mizar_vc::vc_ir::VcGeneratedFormulaShape::ProgramTypePredicate { subject: result, ty: "object".into() };
            assert_eq!(other_e1, (projected.0, projected.1, other_request.actual));
            let (checked_other_e1, other_inhabitation) = check_e1(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(checked_other_e1, other_e1);
            assert!(std::ptr::eq(other_inhabitation.core(), &other_core));
            assert_eq!(other_inhabitation.binder(), result.var);
            assert_eq!(other_inhabitation.context(), &[other_core.algorithms().get(other_request.caller).unwrap().params[0].ty_guard.unwrap()]);
            assert_eq!(other_inhabitation.checker_schema_version(), 1);
            let (fresh_typing, fresh_schema) = TypingAssociation::from_source_with_ensures_and_schema(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!((fresh_typing.descriptor().clone(), fresh_schema),
                check_typing_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert_eq!(fresh_typing.request(), &other_request);
            assert_eq!(fresh_typing.descriptor(), &other_typing);
            assert!(fresh_typing.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!typing_association.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!fresh_typing.matches_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap());
            let fresh_e1 = E1Association::from_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(fresh_e1.request(), &other_request);
            assert_eq!(fresh_e1.descriptor(), &checked_other_e1);
            assert!(fresh_e1.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!e1_association.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(std::ptr::eq(fresh_e1.result().core(), &other_core));
            assert_eq!(fresh_e1.result().binder(), other_inhabitation.binder());
            assert_eq!(fresh_e1.result().context(), other_inhabitation.context());
            assert_eq!(fresh_e1.result().checker_schema_version(), other_inhabitation.checker_schema_version());
            let own_inhabitation_raw = canonical_ensures_inhabitation(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let own_inhabitation_identity = fresh_e1.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_eq!(own_inhabitation_identity.0.vc_fingerprint(), own_inhabitation_raw.0);
            assert_eq!(own_inhabitation_identity.1, own_inhabitation_raw.3);
            assert_eq!(fresh_e1.obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap(), None);
            let (checked_other_e4, other_return) = check_e4(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(checked_other_e4, other_e4);
            let fresh_e4 = E4Association::from_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(fresh_e4.request(), &other_request);
            assert_eq!(fresh_e4.descriptor(), &other_e4);
            let (other_consumed_single, other_fingerprint) = consume_ensures_single(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(other_fingerprint, policy.policy_fingerprint());
            assert_eq!(other_consumed_single.request(), &other_request);
            assert_eq!(other_consumed_single.descriptor(), fresh_single.descriptor());
            assert!(other_consumed_single.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!consumed_single.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!other_consumed_single.matches_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap());
            let (other_consumed_typing, other_fingerprint) = consume_ensures_typing(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(other_fingerprint, policy.policy_fingerprint());
            assert_eq!(other_consumed_typing.request(), &other_request);
            assert_eq!(other_consumed_typing.descriptor(), &other_typing);
            assert!(other_consumed_typing.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!consumed_typing.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!other_consumed_typing.matches_source_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap());
            let (other_consumed, other_fingerprint) = consume_ensures_e4(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            let other_native_e4 = NativeE4::from_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            let other_native_e1 = NativeE1::from_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            let other_native_typing = NativeTyping::from_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            let other_native_single = NativeSingle::from_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert!(other_native_e4.adopt_original_request_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert!(other_native_e1.adopt_original_request_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert!(other_native_typing.adopt_original_request_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert!(other_native_single.adopt_original_request_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert!(accept_ensures_e1(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert!(accept_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            for current_policy in [&policy, &denied] {
                assert!(!native_ensures_e4.adopt_original_request_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert_eq!(native_ensures_e4.obligation_identity_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert!(!native_ensures_e1.adopt_original_request_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert!(!native_ensures_typing.adopt_original_request_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert_eq!(native_ensures_typing.obligation_identity_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert_eq!(native_ensures_e1.obligation_identity_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert!(!native_ensures_single.adopt_original_request_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert_eq!(native_ensures_single.obligation_identity_with_ensures(
                    &other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert!(!other_native_e4.adopt_original_request_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap());
                assert_eq!(other_native_e4.obligation_identity_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
                assert!(!other_native_e1.adopt_original_request_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap());
                assert!(!other_native_typing.adopt_original_request_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap());
                assert_eq!(other_native_typing.obligation_identity_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
                assert_eq!(other_native_e1.obligation_identity_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
                assert!(!other_native_single.adopt_original_request_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap());
                assert_eq!(other_native_single.obligation_identity_with_ensures(
                    &source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
            }
            assert_eq!(other_fingerprint, policy.policy_fingerprint());
            assert_eq!(other_consumed.request(), fresh_e4.request());
            assert_eq!(other_consumed.descriptor(), fresh_e4.descriptor());
            assert!(std::ptr::eq(other_consumed.result().core(), &other_core));
            assert_eq!(other_consumed.result().target(), other_return.target());
            assert_eq!(other_consumed.result().witness(), other_return.witness());
            assert_eq!(other_consumed.result().context(), other_return.context());
            assert_eq!(other_consumed.result().checker_schema_version(), other_return.checker_schema_version());
            assert!(fresh_e4.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!e4_association.matches_source_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            let own_single_raw = canonical_ensures_single(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let own_single_identity = fresh_single.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_eq!(own_single_identity.0.vc_fingerprint(), own_single_raw.0);
            assert_eq!(own_single_identity.1, own_single_raw.3);
            assert_eq!(other_native_single.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), own_single_identity);
            assert_eq!(fresh_single.obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap(), None);
            let own_typing_raw = canonical_ensures_typing(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let own_typing_identity = fresh_typing.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_eq!(own_typing_identity.0.vc_fingerprint(), own_typing_raw.0);
            assert_eq!(own_typing_identity.1, own_typing_raw.3);
            assert_eq!(other_consumed_typing.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap(), own_typing_identity);
            assert_eq!(other_native_typing.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), own_typing_identity);
            assert_eq!(other_native_e1.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), own_inhabitation_identity);
            assert_eq!(typing_association.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            assert_eq!(single_association.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            assert_eq!(e1_association.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            assert_eq!(fresh_typing.obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap(), None);
            let own_ensures_raw = canonical_ensures_e4(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let own_ensures_identity = fresh_e4.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_eq!(own_ensures_identity.0.vc_fingerprint(), own_ensures_raw.0);
            assert_eq!(own_ensures_identity.1, own_ensures_raw.3);
            assert_eq!(other_native_e4.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), own_ensures_identity);
            assert_eq!(e4_association.obligation_identity_with_ensures(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            assert_eq!(fresh_e4.obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request).unwrap(), None);
            assert!(std::ptr::eq(fresh_e4.result().core(), &other_core));
            assert_eq!(fresh_e4.result().target(), other_return.target());
            assert_eq!(fresh_e4.result().witness(), other_return.witness());
            assert_eq!(fresh_e4.result().context(), other_return.context());
            assert_eq!(fresh_e4.result().checker_schema_version(), other_return.checker_schema_version());
            assert!(std::ptr::eq(other_return.core(), &other_core));
            assert!(!std::ptr::eq(other_return.core(), &core));
            let other_caller = other_core.algorithms().get(other_request.caller).unwrap();
            assert_eq!(other_return.target().0, other_request.caller);
            assert_eq!(other_return.target().1, mizar_core::control_flow::build_control_flow_ir(&other_core).flow_map[&other_request.caller]);
            assert_eq!(other_return.target().2, other_caller.statements[0]);
            assert_eq!(other_return.target().3, (other_caller.params[0].var, None));
            assert_eq!(other_return.witness(), other_request.actual);
            assert_eq!(other_return.context(), &[other_caller.params[0].ty_guard.unwrap()]);
            assert_eq!(other_return.checker_schema_version(), 1);
            let other_e2 = generate(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let mut projected_typing = other_e2.clone();
            projected_typing.1[1].shape = mizar_vc::vc_ir::VcGeneratedFormulaShape::ProgramTypePredicate { subject: result, ty: "object".into() };
            assert_eq!(other_typing, projected_typing);
            assert_eq!(other_e4.0, other_e2.0);
            assert_eq!(other_e4.1[0], other_e2.1[0]);
            assert_eq!(check_e2(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(),
                generate(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert_eq!(check_e2_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(),
                (generate(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), 1));
            assert_eq!(generate(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(generate_e4(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(generate_e1(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(generate_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(generate_single(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(check_single(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(check_single_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(check_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(check_typing_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(check_e1(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(check_e4(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(E4Association::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(E1Association::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(TypingAssociation::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(SingleAssociation::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(e4_association.matches_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(canonical_ensures_e4(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(canonical_ensures_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(canonical_ensures_single(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(canonical_ensures_inhabitation(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(e4_association.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(typing_association.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(single_association.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(e1_association.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(e1_association.matches_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(typing_association.matches_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(single_association.matches_source_with_ensures(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(check_e2(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(check_e2_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            let fresh = E2Association::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let (fresh_schema_association, fresh_schema) = E2Association::from_source_with_schema(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let fresh_native = NativeE2::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert!(fresh_native.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            for current_policy in [&policy, &denied] {
                assert!(!native.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert_eq!(native.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
            }
            let (fresh_consumed, fresh_fingerprint) = consume_e2(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(fresh_fingerprint, policy.policy_fingerprint());
            assert_eq!((fresh_schema_association.descriptor().clone(), fresh_schema),
                check_e2_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            for retained in [&fresh, &fresh_schema_association, &fresh_consumed] {
                assert_eq!(retained.request(), &other_request);
                assert_eq!(retained.descriptor(), &check_e2(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
                assert!(retained.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
                let own = retained.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
                let own_raw = canonical_caller_e2(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
                assert_eq!(own.1, own_raw.3);
                assert_eq!(fresh_native.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), own);
                assert_ne!(own, genuine_identity);
            }
            for retained in [&association, &schema_association, &consumed] {
                assert!(!retained.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
                assert_eq!(retained.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            }
            assert_eq!(E2Association::from_source(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            assert_eq!(E2Association::from_source_with_schema(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), invalid);
            for current_policy in [&policy, &denied] {
                assert_eq!(consume_ensures_typing(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(check_ensures_typing(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy, &[]).unwrap_err(), invalid);
                assert_eq!(produce_ensures_typing_metadata(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_typing_handoff(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_typing_trusted(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(select_ensures_typing(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(project_ensures_typing(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(project_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(check_ensures_single(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_single_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(consume_ensures_single_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy, &[]).unwrap_err(), invalid);
                assert_eq!(produce_ensures_single_metadata(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_single_handoff(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_single_trusted(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(select_ensures_single(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(project_ensures_single(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(check_ensures_inhabitation(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy, &[]).unwrap_err(), invalid);
                assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(select_ensures_inhabitation(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(project_ensures_inhabitation(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(accept_ensures_e1(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(accept_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(consume_ensures_single(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(consume_ensures_e4(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(check_ensures_e4(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_e4_handoff(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy, &[]).unwrap_err(), invalid);
                assert_eq!(produce_ensures_e4(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_e4_trusted(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(select_ensures_e4(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(project_ensures_e4(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(consume_e2(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(NativeE2::from_source(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), invalid);
                assert_eq!(check_ensures_e2(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, symbols, &other_core, &other_request, current_policy, &[]).unwrap_err(), invalid);
                assert_eq!(produce_ensures_e2_metadata(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_e2_handoff(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(produce_ensures_e2_trusted(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(select_ensures_e2(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(project_ensures_e2(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native.adopt_original_request(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
                assert_eq!(native.obligation_identity(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), invalid);
            }
            assert_eq!(association.matches_source(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(canonical_caller_e2(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
            assert_eq!(association.obligation_identity(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), invalid);
        }
        for (s, t, e) in [(&other_source, &typed, symbols), (&source, &typed, other_collected.env()),
            (&source, &other_typed, symbols), (&other_source, &other_typed, other_collected.env())] {
            let expected = check(s, e, t).and_then(|checked| lower(&checked)).err().unwrap_or_else(|| invalid.into());
            assert_eq!(generate(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(generate_e4(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(generate_e1(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(generate_typing(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(generate_single(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(check_single(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(check_single_schema(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(check_typing(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(check_typing_schema(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(check_e1(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(check_e4(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(E4Association::from_source_with_ensures(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(E1Association::from_source_with_ensures(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(TypingAssociation::from_source_with_ensures(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(SingleAssociation::from_source_with_ensures(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(e4_association.matches_source_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_e4(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_typing(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_single(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_inhabitation(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(e4_association.obligation_identity_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(typing_association.obligation_identity_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(single_association.obligation_identity_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(e1_association.obligation_identity_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(e1_association.matches_source_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(typing_association.matches_source_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(single_association.matches_source_with_ensures(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(check_e2(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(check_e2_schema(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(E2Association::from_source(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(E2Association::from_source_with_schema(s, t, e, &core, &request).err().unwrap(), expected);
            assert_eq!(association.matches_source(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(canonical_caller_e2(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(association.obligation_identity(s, t, e, &core, &request).unwrap_err(), expected);
            assert_eq!(generate(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(generate_e4(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(generate_e1(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(generate_typing(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(generate_single(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(check_single(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(check_single_schema(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(check_typing(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(check_typing_schema(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(check_e1(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(check_e4(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(E4Association::from_source_with_ensures(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(E1Association::from_source_with_ensures(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(TypingAssociation::from_source_with_ensures(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(SingleAssociation::from_source_with_ensures(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(e4_association.matches_source_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_e4(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_typing(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_single(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(canonical_ensures_inhabitation(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(e4_association.obligation_identity_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(typing_association.obligation_identity_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(single_association.obligation_identity_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(e1_association.obligation_identity_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(e1_association.matches_source_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(typing_association.matches_source_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(single_association.matches_source_with_ensures(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(check_e2(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(check_e2_schema(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(E2Association::from_source(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            assert_eq!(E2Association::from_source_with_schema(s, t, e, &core, &wrong_request).err().unwrap(), expected);
            for current_policy in [&policy, &denied] {
                for current_request in [&request, &wrong_request] {
                    assert_eq!(consume_ensures_typing(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(check_ensures_typing(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_typing_checked_wire(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(consume_ensures_typing_checked_wire(s, t, e, &core, current_request, current_policy, &[]).unwrap_err(), expected);
                    assert_eq!(produce_ensures_typing_metadata(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_typing_handoff(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_typing_trusted(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(select_ensures_typing(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(project_ensures_typing(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(project_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(check_ensures_single(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_single_checked_wire(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(consume_ensures_single_checked_wire(s, t, e, &core, current_request, current_policy, &[]).unwrap_err(), expected);
                    assert_eq!(produce_ensures_single_metadata(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_single_handoff(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_single_trusted(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(select_ensures_single(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(project_ensures_single(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(check_ensures_inhabitation(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_inhabitation_checked_wire(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(consume_ensures_inhabitation_checked_wire(s, t, e, &core, current_request, current_policy, &[]).unwrap_err(), expected);
                    assert_eq!(produce_ensures_inhabitation_metadata(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_inhabitation_handoff(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_inhabitation_trusted(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(select_ensures_inhabitation(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(project_ensures_inhabitation(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(accept_ensures_e1(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(accept_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(consume_ensures_single(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(consume_ensures_e4(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(check_ensures_e4(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_e4_handoff(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(consume_ensures_e4_checked_wire(s, t, e, &core, current_request, current_policy, &[]).unwrap_err(), expected);
                    assert_eq!(produce_ensures_e4(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_e4_trusted(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(select_ensures_e4(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(project_ensures_e4(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(NativeE4::from_source_with_ensures(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(NativeE1::from_source_with_ensures(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(NativeTyping::from_source_with_ensures(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(NativeSingle::from_source_with_ensures(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native_ensures_e4.obligation_identity_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native_ensures_typing.obligation_identity_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native_ensures_e1.obligation_identity_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native_ensures_single.adopt_original_request_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native_ensures_single.obligation_identity_with_ensures(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(consume_e2(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(NativeE2::from_source(s, t, e, &core, current_request, current_policy).err().unwrap(), expected);
                    assert_eq!(check_ensures_e2(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_e2_checked_wire(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(consume_ensures_e2_checked_wire(s, t, e, &core, current_request, current_policy, &[]).unwrap_err(), expected);
                    assert_eq!(produce_ensures_e2_metadata(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_e2_handoff(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(produce_ensures_e2_trusted(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(select_ensures_e2(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(project_ensures_e2(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native.adopt_original_request(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                    assert_eq!(native.obligation_identity(s, t, e, &core, current_request, current_policy).unwrap_err(), expected);
                }
            }
            assert_eq!(association.matches_source(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(canonical_caller_e2(s, t, e, &core, &wrong_request).unwrap_err(), expected);
            assert_eq!(association.obligation_identity(s, t, e, &core, &wrong_request).unwrap_err(), expected);
        }
        assert_eq!((other_source, other_typed, other_collected.env().clone()), other_before);
        assert!(accept_ensures_e1(&source, &typed, symbols, &core, &request, &policy).unwrap());
        assert!(accept_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap());
        assert_eq!(generate(&source, &typed, symbols, &core, &request).unwrap(), genuine);
        assert_eq!(generate_e4(&source, &typed, symbols, &core, &request).unwrap(), genuine_e4);
        assert_eq!(generate_e1(&source, &typed, symbols, &core, &request).unwrap(), genuine_e1);
        assert_eq!(generate_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing);
        assert_eq!(generate_single(&source, &typed, symbols, &core, &request).unwrap(), genuine_single);
        assert_eq!(check_single(&source, &typed, symbols, &core, &request).unwrap(), genuine_single);
        assert_eq!(check_single_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine_single.clone(), 1));
        assert_eq!(check_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing);
        assert_eq!(check_typing_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine_typing.clone(), 1));
        let (recovered_e1, recovered_inhabitation) = check_e1(
            &source, &typed, symbols, &core, &request).unwrap();
        assert_eq!(recovered_e1, genuine_e1);
        assert!(std::ptr::eq(recovered_inhabitation.core(), &core));
        assert_eq!(recovered_inhabitation.binder(), result.var);
        assert_eq!(recovered_inhabitation.context(), &[guard]);
        assert_eq!(recovered_inhabitation.checker_schema_version(), 1);
        assert!(e1_association.matches_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(e1_association.request(), &request);
        assert_eq!(e1_association.descriptor(), &recovered_e1);
        let (recovered_single, recovered_single_schema) = SingleAssociation::from_source_with_ensures_and_schema(
            &source, &typed, symbols, &core, &request).unwrap();
        assert_eq!(recovered_single_schema, association_single_schema);
        let (recovered_consumed_single, recovered_fingerprint) = consume_ensures_single(
            &source, &typed, symbols, &core, &request, &policy).unwrap();
        assert_eq!(recovered_fingerprint, single_fingerprint);
        for retained in [&old_single_association, &single_association, &consumed_single,
            &recovered_single, &recovered_consumed_single] {
            assert_eq!(retained.request(), &request);
            assert_eq!(retained.descriptor(), &genuine_single);
            assert!(retained.matches_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap());
        }
        let (recovered_typing, recovered_schema) = TypingAssociation::from_source_with_ensures_and_schema(
            &source, &typed, symbols, &core, &request).unwrap();
        assert_eq!(recovered_schema, typing_schema);
        let (recovered_consumed_typing, recovered_fingerprint) = consume_ensures_typing(
            &source, &typed, symbols, &core, &request, &policy).unwrap();
        assert_eq!(recovered_fingerprint, typing_fingerprint);
        for retained in [&typing_association, &consumed_typing, &recovered_typing, &recovered_consumed_typing] {
            assert_eq!(retained.request(), &request);
            assert_eq!(retained.descriptor(), &genuine_typing);
            assert!(retained.matches_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap());
        }
        let recovered_e1_association = E1Association::from_source_with_ensures(
            &source, &typed, symbols, &core, &request).unwrap();
        assert_eq!(recovered_e1_association.descriptor(), &genuine_e1);
        let (recovered_e4, recovered_return) = check_e4(&source, &typed, symbols, &core, &request).unwrap();
        let (recovered_consumed, recovered_fingerprint) = consume_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let recovered_native_e4 = NativeE4::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let recovered_native_e1 = NativeE1::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let recovered_native_typing = NativeTyping::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
        let recovered_native_single = NativeSingle::from_source_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap();
        for product in [&native_ensures_e4, &recovered_native_e4] {
            assert!(product.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap());
            assert_eq!(product.obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_ensures_identity);
        }
        for product in [&native_ensures_e1, &recovered_native_e1] {
            assert!(product.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap());
            assert_eq!(product.obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_inhabitation_identity);
        }
        for product in [&native_ensures_typing, &recovered_native_typing] {
            assert!(product.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap());
            assert_eq!(product.obligation_identity_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_typing_identity);
        }
        for product in [&native_ensures_single, &recovered_native_single] {
            assert!(product.adopt_original_request_with_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap());
            assert_eq!(product.obligation_identity_with_ensures(
                &source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_single_identity);
        }
        assert_eq!(recovered_fingerprint, policy.policy_fingerprint());
        assert_eq!(recovered_consumed.request(), e4_association.request());
        assert_eq!(recovered_consumed.descriptor(), e4_association.descriptor());
        assert!(std::ptr::eq(recovered_consumed.result().core(), &core));
        assert_eq!(recovered_e4, genuine_e4);
        assert!(std::ptr::eq(recovered_return.core(), &core));
        assert_eq!(recovered_return.target(), target);
        assert_eq!(recovered_return.witness(), request.actual);
        assert_eq!(recovered_return.context(), &[guard]);
        assert_eq!(recovered_return.checker_schema_version(), 1);
        assert!(e4_association.matches_source_with_ensures(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(e4_association.request(), &request);
        assert_eq!(e4_association.descriptor(), &genuine_e4);
        assert!(std::ptr::eq(e4_association.result().core(), &core));
        assert_eq!(e4_association.result().target(), recovered_return.target());
        assert_eq!(e4_association.result().witness(), recovered_return.witness());
        assert_eq!(e4_association.result().context(), recovered_return.context());
        assert_eq!(e4_association.result().checker_schema_version(), recovered_return.checker_schema_version());
        assert_eq!(check_e2(&source, &typed, symbols, &core, &request).unwrap(), genuine);
        assert_eq!(check_e2_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine.clone(), 1));
        assert_eq!(check_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_e4_evidence);
        assert_eq!(produce_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_e4_wire);
        assert_eq!(produce_ensures_e4_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_e4_handoff);
        assert_eq!(consume_ensures_e4_checked_wire(
            &source, &typed, symbols, &core, &request, &policy, &original_e4_wire.2).unwrap(), original_e4_evidence);
        assert_eq!(produce_ensures_e4_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_e4_trusted);
        assert_eq!([
            select_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            select_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            select_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            select_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        ], original_prerequisite_selections);
        assert_eq!(select_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_e4_selection);
        assert_eq!(project_ensures_e4(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_e4_projection);
        assert_eq!([
            project_ensures_typing(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            project_ensures_single(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            project_ensures_inhabitation(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            project_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        ], original_prerequisite_projections);
        assert_eq!(project_ensures(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_roles);
        assert_eq!([
            produce_ensures_typing_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_single_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_e2_checked_wire(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        ], original_checked_wires);
        assert_eq!([
            produce_ensures_typing_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_single_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_e2_metadata(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        ], original_metadata);
        assert_eq!([
            produce_ensures_typing_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_single_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_e2_handoff(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        ], original_handoffs);
        assert_eq!([
            consume_ensures_typing_checked_wire(&source, &typed, symbols, &core, &request, &policy, &original_checked_wires[0].2).unwrap(),
            consume_ensures_single_checked_wire(&source, &typed, symbols, &core, &request, &policy, &original_checked_wires[1].2).unwrap(),
            consume_ensures_inhabitation_checked_wire(&source, &typed, symbols, &core, &request, &policy, &original_checked_wires[2].2).unwrap(),
            consume_ensures_e2_checked_wire(&source, &typed, symbols, &core, &request, &policy, &original_checked_wires[3].2).unwrap(),
        ], original_checked_wires.clone().map(|produced| (produced.0, produced.1)));
        assert_eq!([
            produce_ensures_typing_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_single_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_inhabitation_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
            produce_ensures_e2_trusted(&source, &typed, symbols, &core, &request, &policy).unwrap(),
        ], original_trusted);
        assert_eq!(check_ensures_e2(&source, &typed, symbols, &core, &request, &policy).unwrap(), original_evidence);
        let recovered_native = NativeE2::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
        for product in [&native, &recovered_native] {
            assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
            assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_identity);
        }
        let (recovered, recovered_fingerprint) = consume_e2(&source, &typed, symbols, &core, &request, &policy).unwrap();
        assert_eq!(recovered_fingerprint, fingerprint);
        for retained in [&association, &schema_association, &consumed, &recovered] {
            assert!(retained.matches_source(&source, &typed, symbols, &core, &request).unwrap());
            assert_eq!(retained.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_identity);
            assert_eq!(retained.request(), &request);
            assert_eq!(retained.descriptor(), &genuine);
        }
    }
    for retained in [&old_single_association, &single_association, &consumed_single] {
        assert_eq!(retained.obligation_identity_with_ensures(
            &source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_single_identity);
    }
    assert_eq!(canonical_caller_e2(&source, &typed, symbols, &core, &request).unwrap(), genuine_raw);
    assert_eq!(canonical_ensures_e4(&source, &typed, symbols, &core, &request).unwrap(), genuine_ensures_raw);
    assert_eq!(canonical_ensures_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing_raw);
    assert_eq!(canonical_ensures_single(&source, &typed, symbols, &core, &request).unwrap(), genuine_single_raw);
    assert_eq!(canonical_ensures_inhabitation(&source, &typed, symbols, &core, &request).unwrap(), genuine_inhabitation_raw);
    assert_eq!(typing_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_typing_identity);
    assert_eq!(e1_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_inhabitation_identity);
    assert_eq!(e4_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_ensures_identity);
    assert_eq!(association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_identity);
    assert_eq!(forged, forged_before);
    assert_eq!(fingerprint, policy.policy_fingerprint());
    assert_eq!((policy, denied), policies_before);
    assert_eq!((source, typed, symbols.clone(), core, request), before);
}

#[test]
fn unary_caller_ensures_refuses_unsupported_source_clauses() {
    use mizar_proof::status::NativeUnaryCallerE1Inhabitation as NativeE1;
    use mizar_proof::status::SourceUnaryCallerE1TypingAssociation as TypingAssociation;
    use mizar_proof::status::{SourceUnaryCallerE1InhabitationAssociation as E1Association, SourceUnaryCallerE2Association as E2Association, SourceUnaryCallerE4Association as E4Association,
        NativeUnaryCallerE4Existential as NativeE4};
    use mizar_checker::{type_checker::check_source_unary_child_call, typed_ast::{TypedArena, TypedNode, TypedNodeId}};
    use mizar_vc::generator::{generate_source_unary_child_call_caller_ensures_e4_request as generate_e4,
        generate_source_unary_child_call_caller_ensures_e1_inhabitation_request as generate_e1,
        generate_source_unary_child_call_caller_ensures_e1_typing_request as generate_typing,
        generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request as generate_single,
        check_source_unary_child_call_caller_ensures_e1_single_valuedness_request as check_single,
        check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema as check_single_schema,
        check_source_unary_child_call_caller_ensures_e1_typing_request as check_typing,
        check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema as check_typing_schema,
        check_source_unary_child_call_caller_ensures_e1_inhabitation_result as check_e1,
        check_source_unary_child_call_caller_ensures_e4_result as check_e4};
    let base = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object ensures result = b do return child(b); end; end;";
    let (source, nodes, collected, _) = source_registration_formula_inputs(base, "unary-child", "clauses", 0);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let (core, request) = mizar_core::elaborator::lower_source_unary_child_call(
        &check_source_unary_child_call(&source, collected.env(), &typed).unwrap()).unwrap();
    let before = (source.clone(), typed.clone(), collected.env().clone(), core.clone(), request.clone());
    let genuine_e1 = generate_e1(&source, &typed, collected.env(), &core, &request).unwrap();
    let genuine_typing = generate_typing(&source, &typed, collected.env(), &core, &request).unwrap();
    let genuine_single = generate_single(&source, &typed, collected.env(), &core, &request).unwrap();
    assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_single);
    assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap(), (genuine_single.clone(), 1));
    let old_single_association = SingleAssociation::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap();
    let (single_association, association_single_schema) = SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), &core, &request).unwrap();
    assert_eq!(single_association.request(), old_single_association.request());
    assert_eq!(single_association.descriptor(), old_single_association.descriptor());
    assert_eq!((single_association.descriptor().clone(), association_single_schema),
        check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap());
    let association = E2Association::from_source(&source, &typed, collected.env(), &core, &request).unwrap();
    let e4_association = E4Association::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap();
    let e1_association = E1Association::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap();
    let (typing_association, typing_schema) = TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), &core, &request).unwrap();
    assert_eq!((typing_association.descriptor().clone(), typing_schema),
        check_typing_schema(&source, &typed, collected.env(), &core, &request).unwrap());
    let genuine_identity = association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    let genuine_typing_raw = canonical_ensures_typing(&source, &typed, collected.env(), &core, &request).unwrap();
    let genuine_single_raw = canonical_ensures_single(&source, &typed, collected.env(), &core, &request).unwrap();
    let genuine_inhabitation_raw = canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap();
    let genuine_typing_identity = typing_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    let genuine_single_identity = single_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    let genuine_inhabitation_identity = e1_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    let genuine_ensures_identity = e4_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    let policy = mizar_proof::policy::VerifierPolicy::default();
    let denied = policy.clone().with_kernel_evidence_formats([]);
    let native_ensures_e4 = NativeE4::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    let native_ensures_e1 = NativeE1::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    let native_ensures_typing = NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    let native_ensures_single = NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    let native = NativeE2::from_source(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    assert!(native.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
    let (consumed, fingerprint) = consume_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    for (label, text) in [
        ("requires", base.replace("ensures result = b", "requires b = b")),
        ("callee_clause", base.replace("child(a) -> object do", "child(a) -> object ensures result = a do")),
        ("duplicate", base.replace("ensures result = b", "ensures result = b ensures result = b")),
        ("reversed", base.replace("result = b", "b = result")),
        ("other_equality", base.replace("result = b", "b = b")),
        ("result_rhs", base.replace("result = b", "result = result")),
        ("non_equality", base.replace("result = b", "result <> b")),
        ("compound", base.replace("result = b", "result = b & b = b")),
        ("grouped", base.replace("result = b", "(result = b)")),
        ("unknown", base.replace("result = b", "result = unknown")),
        ("foreign_formal", base.replace("result = b", "result = a")),
        ("result_shadow", base.replace("let b ", "let result ").replace("caller(b)", "caller(result)").replace("result = b", "result = result").replace("child(b)", "child(result)")),
    ] {
        let (frontend, source, collected) = source_registration_owner_inputs(&text, "unary-child", "clauses", 0);
        if label == "duplicate" {
            assert_eq!(frontend.diagnostics.len(), 1);
            assert_eq!(frontend.diagnostics[0].message.as_ref(), "duplicate or out-of-order algorithm verification clause");
        } else {
            assert!(frontend.diagnostics.is_empty(), "{label}: {:?}", frontend.diagnostics);
        }
        let nodes = TypedArena::try_new(Some(TypedNodeId::new(source.arena().root().index())),
            source.arena().iter().map(|(id, node)| TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
                .with_resolved_node(id).with_children(node.children().iter().map(|child| TypedNodeId::new(child.index())).collect())).collect()).unwrap();
        let received = super::super::source_registration_receiver(&source, nodes);
        if label == "duplicate" {
            assert_eq!(received.err().unwrap(), "typed AST source statement handoff is inconsistent");
            let error = generate_e4(&source, &typed, collected.env(), &core, &request).unwrap_err();
            assert_eq!(generate_e1(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(generate_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(generate_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_typing_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_e1(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(E4Association::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(E1Association::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(TypingAssociation::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(SingleAssociation::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            for current_policy in [&policy, &denied] {
                assert_eq!(consume_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(check_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(check_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(check_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(check_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(accept_ensures_e1(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(accept_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(consume_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(check_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
            }
            assert_eq!(e4_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_e4(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(e4_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(typing_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(single_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(e1_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(e1_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(typing_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(single_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
        } else {
            let typed = received.unwrap();
            let error = check_source_unary_child_call(&source, collected.env(), &typed).unwrap_err();
            assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e2_request(
                &source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(generate_e4(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(generate_e1(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(generate_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(generate_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_typing_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(check_e1(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(check_e4(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(E4Association::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(E1Association::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(TypingAssociation::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(SingleAssociation::from_source_with_ensures(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(e4_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_e4(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(e4_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(typing_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(single_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(e1_association.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(e1_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(typing_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(single_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request(
                &source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(E2Association::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            assert_eq!(E2Association::from_source_with_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(), error, "{label}");
            for current_policy in [&policy, &denied] {
                assert_eq!(consume_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(check_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(check_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(check_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(accept_ensures_e1(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(accept_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(consume_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(check_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_e2(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(NativeE2::from_source(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), error, "{label}");
                assert_eq!(check_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(select_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(project_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native.adopt_original_request(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
                assert_eq!(native.obligation_identity(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), error, "{label}");
            }
            assert_eq!(association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(canonical_caller_e2(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
            assert_eq!(association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), error, "{label}");
        }
    }
    for (no_clause, text) in [(true, base.replace(" ensures result = b", "")), (false, base.replace("return child(b)", "return b"))] {
        let (source, nodes, collected, _) = source_registration_formula_inputs(&text, "unary-child", "clauses", 0);
        let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
        let fresh = no_clause.then(|| mizar_core::elaborator::lower_source_unary_child_call(
            &check_source_unary_child_call(&source, collected.env(), &typed).unwrap()).unwrap());
        let (current_core, current_request) = fresh.as_ref().map_or((&core, &request), |(core, request)| (core, request));
        if no_clause {
            assert!(current_core.algorithms().get(current_request.caller).unwrap().contracts.ensures.is_empty());
        }
        let error = mizar_vc::generator::generate_source_unary_child_call_caller_e2_request(
            &source, &typed, collected.env(), current_core, current_request).unwrap_err();
        assert_eq!(generate_e4(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(generate_e1(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(generate_typing(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(generate_single(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(check_single(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(check_single_schema(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(check_typing(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(check_typing_schema(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(check_e1(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(check_e4(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(E4Association::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(E1Association::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(TypingAssociation::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(SingleAssociation::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(&source, &typed, collected.env(), current_core, current_request).err().unwrap(), error);
        assert_eq!(e4_association.matches_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(canonical_ensures_e4(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(canonical_ensures_typing(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(canonical_ensures_single(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(e4_association.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(typing_association.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(single_association.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(e1_association.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(e1_association.matches_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(typing_association.matches_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(single_association.matches_source_with_ensures(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        if no_clause { assert_eq!(error, "algorithms.unary_child.invalid_caller_e2_request"); }
        assert_eq!(canonical_caller_e2(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        assert_eq!(association.obligation_identity(&source, &typed, collected.env(), current_core, current_request).unwrap_err(), error);
        for current_policy in [&policy, &denied] {
            assert_eq!(consume_ensures_typing(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(check_ensures_typing(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy, &[]).unwrap_err(), error);
            assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_typing_handoff(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(select_ensures_typing(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(project_ensures_typing(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(project_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(check_ensures_single(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_single_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(consume_ensures_single_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy, &[]).unwrap_err(), error);
            assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_single_handoff(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(select_ensures_single(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(project_ensures_single(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(check_ensures_inhabitation(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy, &[]).unwrap_err(), error);
            assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_inhabitation_handoff(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(select_ensures_inhabitation(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(project_ensures_inhabitation(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(accept_ensures_e1(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(accept_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(consume_ensures_single(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(consume_ensures_e4(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(check_ensures_e4(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy, &[]).unwrap_err(), error);
            assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(select_ensures_e4(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(project_ensures_e4(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(native_ensures_e4.adopt_original_request_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_e4.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_e1.adopt_original_request_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_typing.adopt_original_request_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_typing.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_e1.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_single.adopt_original_request_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native_ensures_single.obligation_identity_with_ensures(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(NativeE2::from_source(&source, &typed, collected.env(), current_core, current_request, current_policy).err().unwrap(), error);
            assert_eq!(check_ensures_e2(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, collected.env(), current_core, current_request, current_policy, &[]).unwrap_err(), error);
            assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_e2_handoff(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(select_ensures_e2(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(project_ensures_e2(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native.adopt_original_request(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
            assert_eq!(native.obligation_identity(&source, &typed, collected.env(), current_core, current_request, current_policy).unwrap_err(), error);
        }
    }
    assert!(accept_ensures_e1(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
    assert!(accept_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
    assert_eq!(generate_e1(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_e1);
    assert_eq!(generate_typing(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_typing);
    assert_eq!(generate_single(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_single);
    assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_single);
    assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap(), (genuine_single.clone(), 1));
    let (recovered_single, recovered_single_schema) = SingleAssociation::from_source_with_ensures_and_schema(
        &source, &typed, collected.env(), &core, &request).unwrap();
    assert_eq!(recovered_single_schema, association_single_schema);
    for retained in [&old_single_association, &single_association, &recovered_single] {
        assert_eq!(retained.request(), &request);
        assert_eq!(retained.descriptor(), &genuine_single);
        assert!(retained.matches_source_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap());
    }
    assert_eq!(check_typing(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_typing);
    assert_eq!(check_typing_schema(&source, &typed, collected.env(), &core, &request).unwrap(), (genuine_typing.clone(), 1));
    assert_eq!(check_e1(&source, &typed, collected.env(), &core, &request).unwrap().0, genuine_e1);
    assert!(e1_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap());
    assert_eq!(e1_association.request(), &request);
    assert_eq!(e1_association.descriptor(), &genuine_e1);
    let (recovered_typing, recovered_schema) = TypingAssociation::from_source_with_ensures_and_schema(
        &source, &typed, collected.env(), &core, &request).unwrap();
    assert_eq!(recovered_schema, typing_schema);
    for retained in [&typing_association, &recovered_typing] {
        assert_eq!(retained.request(), &request);
        assert_eq!(retained.descriptor(), &genuine_typing);
        assert_eq!(retained.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), genuine_typing_identity);
        assert!(retained.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap());
    }
    assert_eq!(E1Association::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap().descriptor(), &genuine_e1);
    assert!(e4_association.matches_source_with_ensures(&source, &typed, collected.env(), &core, &request).unwrap());
    assert_eq!(e4_association.request(), &request);
    assert_eq!(e4_association.descriptor(), &generate_e4(&source, &typed, collected.env(), &core, &request).unwrap());
    let recovered_native_e4 = NativeE4::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    let recovered_native_e1 = NativeE1::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    let recovered_native_typing = NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    let recovered_native_single = NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    for product in [&native_ensures_e4, &recovered_native_e4] {
        assert!(product.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), genuine_ensures_identity);
    }
    for product in [&native_ensures_e1, &recovered_native_e1] {
        assert!(product.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), genuine_inhabitation_identity);
    }
    for product in [&native_ensures_typing, &recovered_native_typing] {
        assert!(product.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), genuine_typing_identity);
    }
    for product in [&native_ensures_single, &recovered_native_single] {
        assert!(product.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity_with_ensures(
            &source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), genuine_single_identity);
    }
    let recovered_native = NativeE2::from_source(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    for product in [&native, &recovered_native] {
        assert!(product.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), genuine_identity);
    }
    let (recovered, recovered_fingerprint) = consume_e2(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    assert_eq!(recovered_fingerprint, fingerprint);
    for retained in [&association, &consumed, &recovered] {
        assert!(retained.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
        assert_eq!(retained.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), genuine_identity);
        assert_eq!(retained.request(), &request);
        assert_eq!(retained.descriptor(), &mizar_vc::generator::check_source_unary_child_call_caller_e2_request(
            &source, &typed, collected.env(), &core, &request).unwrap());
    }
    assert_eq!(canonical_ensures_typing(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_typing_raw);
    assert_eq!(canonical_ensures_single(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_single_raw);
    assert_eq!(single_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), genuine_single_identity);
    assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap(), genuine_inhabitation_raw);
    assert_eq!(e1_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap().unwrap(), genuine_inhabitation_identity);
    assert_eq!((source, typed, collected.env().clone(), core, request), before);
}

#[test]
fn unary_child_request_preserves_real_joins_renames_scopes_and_intent() {
    use mizar_checker::{
        type_checker::{TermReference, TypeHeadRef, check_source_unary_child_call},
        typed_ast::{TypeEntryActual, TypedSiteRef},
    };
    use mizar_core::{
        core_ir::{
            CoreAlgorithmStmtKind as S, CoreFormulaKind as F, CoreSourceAnchor, CoreTermKind as T,
        },
        elaborator::lower_source_unary_child_call,
    };
    use mizar_session::{SourceAnchor, SourceRange};
    use mizar_proof::{
        policy::{KernelEvidenceFormat as Format, VerifierPolicy as Policy},
        status::{NativeUnaryCallerE1Inhabitation as NativeInhabitation, SourceUnaryCallerE1InhabitationAssociation as InhabitationAssociation, NativeUnaryCallerE4Existential as NativeCaller, NativeUnaryChildCallExistential as Native, consume_source_unary_child_call_existential as consume, consume_source_unary_caller_e4_existential as consume_caller},
    };
    for (callee, caller, formal, actual, flags, trivia) in [
        ("child", "caller", "a", "b", [false, false], " "),
        (
            "renamed",
            "outer",
            "input",
            "arg",
            [true, false],
            "\n:: boundary trivia\n",
        ),
        ("inner", "outer", "same", "same", [false, true], " "),
        ("child", "caller", "a", "b", [true, true], " "),
    ] {
        let flag = |yes| if yes { "terminating " } else { "" };
        let text = format!(
            "definition let {formal} be object; {}algorithm {callee}({formal}) -> object do return {formal}; end; end;{trivia}definition let {actual} be object; {}algorithm {caller}({actual}) -> object do return {callee}({actual}); end; end;",
            flag(flags[0]),
            flag(flags[1])
        );
        let (source, nodes, collected, _) =
            source_registration_formula_inputs(&text, "unary-child", "joins", 0);
        let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
        let symbols = collected.env();
        let before = (source.clone(), typed.clone(), symbols.clone());
        let checked = check_source_unary_child_call(&source, symbols, &typed).unwrap();
        let checks = checked.algorithms();
        let range = |start, len| SourceRange {
            source_id: source.source_id(),
            start,
            end: start + len,
        };
        let algorithms = [
            format!(
                "{}algorithm {callee}({formal}) -> object do return {formal}; end;",
                flag(flags[0])
            ),
            format!(
                "{}algorithm {caller}({actual}) -> object do return {callee}({actual}); end;",
                flag(flags[1])
            ),
        ]
        .map(|part| range(text.find(&part).unwrap(), part.len()));
        let declarations = [
            range(text.find("let ").unwrap() + 4, formal.len()),
            range(text.rfind("let ").unwrap() + 4, actual.len()),
        ];
        let parameter_types = [
            range(text.find("be object").unwrap() + 3, 6),
            range(text.rfind("be object").unwrap() + 3, 6),
        ];
        let result_types = [
            range(text.find("-> object").unwrap() + 3, 6),
            range(text.rfind("-> object").unwrap() + 3, 6),
        ];
        let headers = [
            range(
                text.find(&format!("{callee}({formal})")).unwrap() + callee.len() + 1,
                formal.len(),
            ),
            range(
                text.find(&format!("{caller}({actual})")).unwrap() + caller.len() + 1,
                actual.len(),
            ),
        ];
        let application_range = range(
            text.rfind(&format!("{callee}({actual})")).unwrap(),
            callee.len() + actual.len() + 2,
        );
        let arguments = [
            range(text.find("return ").unwrap() + 7, formal.len()),
            range(application_range.start + callee.len() + 1, actual.len()),
        ];
        let returns = [
            range(text.find("return ").unwrap(), formal.len() + 8),
            range(
                text.rfind("return ").unwrap(),
                application_range.end - text.rfind("return ").unwrap() + 1,
            ),
        ];
        let checked_range = |id| {
            let SourceAnchor::Range(range) = typed.nodes().node(id).unwrap().anchor else {
                panic!("actual source range")
            };
            range
        };
        assert_eq!(checked_range(checked.application()), application_range);
        assert_eq!(checked.arguments().map(checked_range), arguments);
        assert_eq!(checked.returns().map(checked_range), returns);
        let mut binding_ids = Vec::new();
        for (ordinal, check) in checks.iter().enumerate() {
            assert_eq!(check.declared_terminating(), flags[ordinal]);
            assert_eq!(checked_range(check.algorithm().0), algorithms[ordinal]);
            let declared = symbols
                .symbols()
                .iter()
                .find(|entry| entry.symbol() == &check.algorithm().1)
                .unwrap();
            assert_eq!(declared.primary_spelling(), [callee, caller][ordinal]);
            assert_eq!(
                declared.origin().anchor(),
                &typed.nodes().node(check.algorithm().0).unwrap().anchor
            );
            let inference = check.inference();
            assert!(
                inference.diagnostics().is_empty()
                    && inference.facts().is_empty()
                    && inference.candidate_sets().is_empty()
            );
            let mut references = Vec::new();
            for (_, term) in inference.terms().iter() {
                let Some(TermReference::Binding(binding)) = term.reference else {
                    panic!("real parameter binding")
                };
                references.push(binding);
                let entry = inference.type_entries().get(term.type_entry).unwrap();
                let TypeEntryActual::Known(ty) = entry.actual else {
                    panic!("authenticated actual type")
                };
                assert_eq!(
                    inference.normalized_types().get(ty).unwrap().head,
                    TypeHeadRef::BuiltinObject
                );
                assert_eq!(
                    inference.normalized_types().get(ty).unwrap().source.range,
                    parameter_types[ordinal]
                );
                assert_eq!(
                    inference
                        .normalized_types()
                        .get(entry.expected.unwrap())
                        .unwrap()
                        .head,
                    TypeHeadRef::BuiltinObject
                );
                assert_eq!(entry.owner, term.site);
                assert_eq!(entry.expected, term.expected_type);
                assert!(
                    [headers[ordinal], arguments[ordinal]]
                        .contains(&checked_range(term.site.node()))
                );
                for role in ["algorithm.actual", "algorithm.return"] {
                    let expected_owner = TypedSiteRef::Role {
                        node: term.site.node(),
                        role: role.into(),
                    };
                    let type_entry = inference
                        .type_entries()
                        .iter()
                        .find(|(_, entry)| entry.owner == expected_owner)
                        .unwrap()
                        .1;
                    assert_eq!(
                        type_entry.actual,
                        TypeEntryActual::Known(if role == "algorithm.actual" {
                            ty
                        } else {
                            entry.expected.unwrap()
                        })
                    );
                }
            }
            assert_eq!(references.len(), 2);
            assert_eq!(references[0], references[1]);
            binding_ids.push(references[0]);
        }
        assert_ne!(binding_ids[0], binding_ids[1]);
        let first = checks[0].bindings().bindings().get(binding_ids[0]).unwrap();
        let second = checks[1].bindings().bindings().get(binding_ids[1]).unwrap();
        assert_ne!(first.declaration_range, second.declaration_range);
        for (ordinal, binding) in [first, second].into_iter().enumerate() {
            assert_eq!(binding.declaration_range, declarations[ordinal]);
            assert_eq!(
                binding.type_site,
                mizar_checker::binding_env::BindingTypeSite::Source(parameter_types[ordinal])
            );
        }
        let (core, request) = lower_source_unary_child_call(&checked).unwrap();
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e4_request(
            &source, &typed, symbols, &core, &request).unwrap_err(), "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e1_inhabitation_request(
            &source, &typed, symbols, &core, &request).unwrap_err(), "algorithms.unary_child.invalid_caller_e2_request");
        let callee_row = core.algorithms().get(request.callee).unwrap();
        let caller_row = core.algorithms().get(request.caller).unwrap();
        assert_eq!(core.algorithms().len(), 2);
        assert_eq!(
            (&callee_row.symbol, &caller_row.symbol),
            (&checks[0].algorithm().1, &checks[1].algorithm().1)
        );
        assert_eq!(
            callee_row.source.anchor,
            CoreSourceAnchor::SourceRange(algorithms[0])
        );
        assert_eq!(
            caller_row.source.anchor,
            CoreSourceAnchor::SourceRange(algorithms[1])
        );
        assert_eq!(
            (
                callee_row.declared_terminating,
                caller_row.declared_terminating
            ),
            (flags[0], flags[1])
        );
        assert_eq!(callee_row.params[0].var, request.formal);
        assert_eq!(
            callee_row.result.as_ref().unwrap().var,
            request.callee_result
        );
        assert_eq!(
            caller_row.result.as_ref().unwrap().var,
            request.caller_result
        );
        let vars = [
            request.formal,
            caller_row.params[0].var,
            request.callee_result,
            request.caller_result,
        ];
        assert_eq!(
            vars.into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            4
        );
        for (binder, expected_range) in [
            (&callee_row.params[0], declarations[0]),
            (&caller_row.params[0], declarations[1]),
            (callee_row.result.as_ref().unwrap(), result_types[0]),
            (caller_row.result.as_ref().unwrap(), result_types[1]),
        ] {
            assert_eq!(
                binder.source.anchor,
                CoreSourceAnchor::SourceRange(expected_range)
            );
            let F::TypePred { subject, ty } =
                &core.formulas().get(binder.ty_guard.unwrap()).unwrap().kind
            else {
                panic!("authenticated object guard")
            };
            assert_eq!(ty.as_str(), "object");
            assert_eq!(core.terms().get(*subject).unwrap().kind, T::Var(binder.var));
        }
        let application = core.terms().get(request.application).unwrap();
        assert_eq!(
            application.kind,
            T::Apply {
                functor: callee_row.symbol.clone(),
                args: vec![request.actual]
            }
        );
        assert_eq!(
            application.source.anchor,
            CoreSourceAnchor::SourceRange(application_range)
        );
        assert_eq!(
            core.source_map().term_sources.get(&request.application),
            Some(&application.source)
        );
        let actual_row = core.terms().get(request.actual).unwrap();
        assert_eq!(actual_row.kind, T::Var(caller_row.params[0].var));
        assert_eq!(
            actual_row.source.anchor,
            CoreSourceAnchor::SourceRange(arguments[1])
        );
        assert_eq!(
            core.source_map().term_sources.get(&request.actual),
            Some(&actual_row.source)
        );
        assert_eq!(caller_row.statements, vec![request.statement]);
        for (ordinal, owner, row) in [
            (0, request.callee, callee_row),
            (1, request.caller, caller_row),
        ] {
            let statement = core.algorithm_statements().get(row.statements[0]).unwrap();
            assert_eq!(statement.owner, owner);
            assert_eq!(
                statement.source.anchor,
                CoreSourceAnchor::SourceRange(returns[ordinal])
            );
            assert_eq!(
                core.source_map().algorithm_sources.get(&row.statements[0]),
                Some(&statement.source)
            );
            let S::Return(Some(value)) = statement.kind else {
                panic!("sole actual Return")
            };
            if ordinal == 0 {
                assert_eq!(
                    core.terms().get(value).unwrap().kind,
                    T::Var(request.formal)
                );
                assert_eq!(
                    core.terms().get(value).unwrap().source.anchor,
                    CoreSourceAnchor::SourceRange(arguments[0])
                );
            } else {
                assert_eq!(value, request.application);
            }
        }
        assert!(
            core.obligation_seeds().is_empty()
                && core.generated().is_empty()
                && core.proofs().is_empty()
                && core.diagnostics().is_empty()
        );
        let core_before = (core.clone(), request.clone());
        let expected = (
            (request.formal, request.actual),
            (
                callee_row.params[0].ty_guard.unwrap(),
                caller_row.params[0].ty_guard.unwrap(),
            ),
            (request.callee_result, request.caller_result),
        );
        for _ in 0..2 {
            assert_eq!(
                mizar_vc::generator::generate_source_unary_child_call_descriptor(
                    &source, &typed, symbols, &core, &request,
                )
                .unwrap(),
                expected
            );
        }
        let existential = mizar_vc::generator::generate_source_unary_child_call_existential_request(
            &source, &typed, symbols, &core, &request,
        )
        .unwrap();
        let (context, rows, witness) = &existential;
        use mizar_vc::vc_ir::{
            ContextEntryKind, QuantifierKind, VcFormulaRef, VcGeneratedFormulaId,
            VcGeneratedFormulaShape as Shape,
        };
        let [guard, binder] = context.entries() else {
            panic!("sole caller guard and fresh result binder")
        };
        assert_eq!(guard.kind, ContextEntryKind::CheckerFact);
        assert_eq!(guard.formula, Some(VcFormulaRef::Core(expected.1.1)));
        assert!(context.policy_inputs().is_empty());
        let ContextEntryKind::BinderDeclaration { var, role } = &binder.kind else {
            panic!("result binder")
        };
        assert_eq!(role.as_str(), "result");
        assert!(binder.formula.is_none());
        assert!(!vars.contains(var));
        assert_eq!(*witness, request.actual);
        let Shape::AlgorithmReturns {
            algorithm, flow, statement, input, result,
        } = rows[0].shape else {
            panic!("original child return relation")
        };
        assert_eq!(rows[0].id, VcGeneratedFormulaId::new(0));
        assert_eq!(algorithm, request.callee);
        assert_eq!(flow, mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.callee]);
        assert_eq!(statement, callee_row.statements[0]);
        assert_eq!((input.var, input.definition), (caller_row.params[0].var, None));
        assert_eq!((result.var, result.definition), (*var, None));
        assert_eq!(rows[1].id, VcGeneratedFormulaId::new(1));
        assert_eq!(rows[1].shape, Shape::Quantified {
            kind: QuantifierKind::Exists,
            binders: vec![binder.id],
            body: VcFormulaRef::Generated(rows[0].id),
        });
        let caller_e1 = mizar_vc::generator::generate_source_unary_child_call_caller_e1_inhabitation_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!(&caller_e1.0, context);
        assert_eq!(caller_e1.2, request.actual);
        assert_ne!(caller_e1.2, request.application);
        assert_eq!(caller_e1.1[0].id, VcGeneratedFormulaId::new(0));
        assert_eq!(caller_e1.1[0].kind, rows[0].kind);
        assert_eq!(caller_e1.1[0].provenance, rows[0].provenance);
        assert_eq!(caller_e1.1[0].shape, Shape::ProgramTypePredicate {
            subject: mizar_vc::vc_ir::VcProgramValue { var: *var, definition: None },
            ty: "object".into(),
        });
        assert_eq!(caller_e1.1[1], rows[1]);
        let (checked_caller_e1, inhabited) =
            mizar_vc::generator::check_source_unary_child_call_caller_e1_inhabitation_result(
                &source, &typed, symbols, &core, &request,
            ).unwrap();
        assert_eq!(checked_caller_e1, caller_e1);
        assert!(std::ptr::eq(inhabited.core(), &core));
        assert_eq!(inhabited.binder(), *var);
        assert_eq!(inhabited.context(), [expected.1.1]);
        assert_eq!(inhabited.checker_schema_version(), 1);
        let inhabitation_association = InhabitationAssociation::from_source(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert!(inhabitation_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(inhabitation_association.request(), &request);
        assert_eq!(inhabitation_association.descriptor(), &caller_e1);
        let e1_raw = canonical_caller_e1(&source, &typed, symbols, &core, &request).unwrap();
        let e1_identity = inhabitation_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(e1_identity.1, e1_raw.3);
        let native_inhabitation = NativeInhabitation::from_source(
            &source, &typed, symbols, &core, &request, &Policy::default(),
        ).unwrap();
        assert!(native_inhabitation.adopt_original_request(&source, &typed, symbols, &core, &request, &Policy::default()).unwrap());
        assert_eq!(native_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request, &Policy::default()).unwrap().unwrap(), e1_identity);
        let kernel_inhabited = mizar_kernel::checker::check_object_inhabitation_result(
            &core, (*var, *var, "object"), request.actual, expected.1.1, &[expected.1.1],
        ).unwrap();
        assert!(std::ptr::eq(inhabitation_association.result().core(), kernel_inhabited.core()));
        assert_eq!(inhabitation_association.result().binder(), kernel_inhabited.binder());
        assert_eq!(inhabitation_association.result().context(), kernel_inhabited.context());
        assert_eq!(inhabitation_association.result().checker_schema_version(), kernel_inhabited.checker_schema_version());
        let caller_e4 = mizar_vc::generator::generate_source_unary_child_call_caller_e4_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!(&caller_e4.0, context);
        assert_eq!(caller_e4.1[0].id, VcGeneratedFormulaId::new(0));
        assert_eq!(caller_e4.1[0].kind, rows[0].kind);
        assert_eq!(caller_e4.1[0].provenance, rows[0].provenance);
        assert_eq!(caller_e4.1[0].shape, Shape::AlgorithmReturns {
            algorithm: request.caller,
            flow: mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
            statement: request.statement,
            input,
            result,
        });
        assert_ne!(algorithm, request.caller);
        assert_ne!(flow, mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller]);
        assert_ne!(statement, request.statement);
        assert_eq!(caller_e4.1[1], rows[1]);
        let single = single_valuedness(&source, &typed, symbols, &core, &request).unwrap();
        let [single_guard, first, second] = single.0.entries() else {
            panic!("sole original guard and two ordered result declarations")
        };
        assert_eq!([single_guard, first], [guard, binder]);
        assert_eq!(single.0.policy_inputs(), context.policy_inputs());
        let first_var = mizar_core::core_ir::CoreVarId::new(
            vars.iter().map(|var| var.index()).max().unwrap() + 1,
        );
        let second_var = mizar_core::core_ir::CoreVarId::new(first_var.index() + 1);
        assert_eq!(*var, first_var);
        assert_ne!(second.sort_key, first.sort_key);
        assert_eq!(second.id, mizar_vc::vc_ir::ContextEntryId::new(2));
        assert_eq!(second.kind, ContextEntryKind::BinderDeclaration {
            var: second_var,
            role: "result".into(),
        });
        assert!(second.formula.is_none() && second.provenance.is_empty());
        let value = |var| mizar_vc::vc_ir::VcProgramValue { var, definition: None };
        let reference = |id| VcFormulaRef::Generated(VcGeneratedFormulaId::new(id));
        let expected_shapes = [
            Shape::AlgorithmReturns {
                algorithm: request.caller,
                flow: mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
                statement: caller_row.statements[0],
                input: value(caller_row.params[0].var),
                result: value(first_var),
            },
            Shape::AlgorithmReturns {
                algorithm: request.caller,
                flow: mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
                statement: caller_row.statements[0],
                input: value(caller_row.params[0].var),
                result: value(second_var),
            },
            Shape::And(vec![reference(0), reference(1)]),
            Shape::ProgramEquals { left: value(first_var), right: value(second_var) },
            Shape::Implies { premise: reference(2), conclusion: reference(3) },
            Shape::Quantified {
                kind: QuantifierKind::Forall,
                binders: vec![first.id, second.id],
                body: reference(4),
            },
        ];
        for (index, (row, shape)) in single.1.iter().zip(expected_shapes).enumerate() {
            assert_eq!(row.id, VcGeneratedFormulaId::new(index));
            assert_eq!(row.kind, mizar_vc::vc_ir::VcGeneratedFormulaKind::SplitGoal);
            assert!(row.provenance.is_empty());
            assert_eq!(row.shape, shape);
        }
        assert_eq!(single.1[0], caller_e4.1[0]);
        assert_eq!(single.1[1].kind, caller_e4.1[1].kind);
        assert_eq!(single.1[1].provenance, caller_e4.1[1].provenance);
        assert_eq!(check_single_valuedness(&source, &typed, symbols, &core, &request).unwrap(), single);
        let single_association = SingleAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
        assert_eq!(single_association.request(), &request);
        assert_eq!(single_association.descriptor(), &single);
        assert!(single_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        let single_raw = canonical_caller_single(&source, &typed, symbols, &core, &request).unwrap();
        let single_identity = single_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(single_identity.1, single_raw.3);
        let single_targets = [first_var, second_var].map(|result| (
            request.caller,
            mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
            caller_row.statements[0],
            (caller_row.params[0].var, None), (result, None),
        ));
        assert!(mizar_kernel::checker::check_unary_caller_return_single_valuedness(
            &core, &request, flow, single_targets,
            [first_var, second_var], [(first_var, None), (second_var, None)],
            &[expected.1.1],
        ));
        let single_schema = mizar_kernel::checker::check_unary_caller_return_single_valuedness_schema(
            &core, &request, flow, single_targets,
            [first_var, second_var], [(first_var, None), (second_var, None)],
            &[expected.1.1],
        );
        assert_eq!(single_schema, Some(1));
        assert_eq!(check_single_schema(&source, &typed, symbols, &core, &request).unwrap(), (single.clone(), single_schema.unwrap()));
        let (single_schema_association, single_association_schema) = SingleAssociation::from_source_with_schema(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!(single_association_schema, single_schema.unwrap());
        assert_eq!(single_schema_association.request(), single_association.request());
        assert_eq!(single_schema_association.descriptor(), &single);
        assert!(single_schema_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        let (consumed_single, single_fingerprint) = consume_single(
            &source, &typed, symbols, &core, &request, &Policy::default(),
        ).unwrap();
        assert_eq!(consumed_single.request(), &request);
        assert_eq!(consumed_single.descriptor(), &single);
        assert_eq!(single_fingerprint, Policy::default().policy_fingerprint());
        let native_single = NativeSingle::from_source(
            &source, &typed, symbols, &core, &request, &Policy::default(),
        ).unwrap();
        assert!(native_single.adopt_original_request(
            &source, &typed, symbols, &core, &request, &Policy::default(),
        ).unwrap());
        assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &core, &request, &Policy::default()).unwrap().unwrap(), single_identity);
        let caller_typing = mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!(&caller_typing.0, context);
        assert_eq!(caller_typing.1[0], caller_e4.1[0]);
        for (index, row) in caller_typing.1.iter().enumerate() {
            assert_eq!(row.id, VcGeneratedFormulaId::new(index));
            assert_eq!(row.kind, mizar_vc::vc_ir::VcGeneratedFormulaKind::SplitGoal);
            assert!(row.provenance.is_empty());
        }
        assert_eq!(caller_typing.1[0].shape, Shape::AlgorithmReturns {
            algorithm: request.caller,
            flow: mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
            statement: caller_row.statements[0],
            input: mizar_vc::vc_ir::VcProgramValue { var: caller_row.params[0].var, definition: None },
            result: mizar_vc::vc_ir::VcProgramValue { var: *var, definition: None },
        });
        assert_eq!(caller_typing.1[1].kind, caller_e4.1[1].kind);
        assert_eq!(caller_typing.1[1].provenance, caller_e4.1[1].provenance);
        assert_eq!(caller_typing.1[1].shape, Shape::ProgramTypePredicate {
            subject: mizar_vc::vc_ir::VcProgramValue { var: *var, definition: None },
            ty: "object".into(),
        });
        assert_eq!(caller_typing.1[2].shape, Shape::Implies {
            premise: VcFormulaRef::Generated(VcGeneratedFormulaId::new(0)),
            conclusion: VcFormulaRef::Generated(VcGeneratedFormulaId::new(1)),
        });
        assert_eq!(caller_typing.1[3].shape, Shape::Quantified {
            kind: QuantifierKind::Forall,
            binders: vec![binder.id],
            body: VcFormulaRef::Generated(VcGeneratedFormulaId::new(2)),
        });
        assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap(), caller_typing);
        assert!(mizar_kernel::checker::check_unary_caller_return_typing(
            &core, &request, flow,
            (request.caller, mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller], caller_row.statements[0], (caller_row.params[0].var, None), (*var, None)),
            *var, ((*var, None), "object"), &[expected.1.1],
        ));
        let typing_schema = mizar_kernel::checker::check_unary_caller_return_typing_schema(
            &core, &request, flow,
            (request.caller, mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller], caller_row.statements[0], (caller_row.params[0].var, None), (*var, None)),
            *var, ((*var, None), "object"), &[expected.1.1],
        );
        assert_eq!(typing_schema, Some(1));
        assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
            &source, &typed, symbols, &core, &request,
        ).unwrap(), (caller_typing.clone(), typing_schema.unwrap()));
        let (schema_association, association_schema) = mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source_with_schema(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!(association_schema, typing_schema.unwrap());
        let (consumed_typing, policy_fingerprint) = consume_typing(
            &source, &typed, symbols, &core, &request, &Policy::default(),
        ).unwrap();
        assert_eq!(consumed_typing.descriptor(), &caller_typing);
        assert_eq!(policy_fingerprint, Policy::default().policy_fingerprint());
        let native_typing = NativeTyping::from_source(
            &source, &typed, symbols, &core, &request, &Policy::default(),
        ).unwrap();
        assert!(native_typing.adopt_original_request(
            &source, &typed, symbols, &core, &request, &Policy::default(),
        ).unwrap());
        assert_eq!(schema_association.request(), &request);
        assert_eq!(schema_association.descriptor(), &caller_typing);
        assert!(schema_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        let typing_association = mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert_eq!(typing_association.request(), &request);
        assert_eq!(typing_association.descriptor(), &caller_typing);
        let typing_raw = canonical_caller_typing(&source, &typed, symbols, &core, &request).unwrap();
        let typing_identity = typing_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(typing_identity.1, typing_raw.3);
        assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &core, &request, &Policy::default()).unwrap().unwrap(), typing_identity);
        assert_eq!(consumed_typing.request(), &request);
        assert!(consumed_typing.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(consumed_typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), typing_identity);
        assert_eq!(schema_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), typing_identity);
        assert!(typing_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        let (checked_existential, retained) =
            mizar_vc::generator::check_source_unary_child_call_existential_result(
                &source, &typed, symbols, &core, &request,
            ).unwrap();
        let (composed_descriptor, composed) =
            mizar_vc::generator::check_source_unary_child_call_caller_e4_result(
                &source, &typed, symbols, &core, &request, &retained,
            ).unwrap();
        assert_eq!(composed_descriptor, caller_e4);
        assert_eq!(composed.witness(), request.actual);
        assert!(std::ptr::eq(composed.core(), &core));
        assert_eq!(composed.target(), (
            request.caller,
            mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
            request.statement, (input.var, None), (*var, None),
        ));
        assert_eq!(composed.context(), [expected.1.1]);
        assert_eq!(composed.checker_schema_version(), retained.checker_schema_version());
        assert_eq!(retained.target(), (algorithm, flow, statement, (input.var, None), (*var, None)));
        let caller_association = mizar_proof::status::SourceUnaryCallerE4Association::from_source(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        assert!(caller_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(caller_association.request(), &request);
        assert_eq!(caller_association.descriptor(), &caller_e4);
        assert!(std::ptr::eq(caller_association.result().core(), &core));
        assert_eq!(caller_association.result().target(), composed.target());
        assert_eq!(caller_association.result().witness(), composed.witness());
        assert_eq!(caller_association.result().context(), composed.context());
        assert_eq!(caller_association.result().checker_schema_version(), composed.checker_schema_version());
        let association = mizar_proof::status::SourceUnaryChildCallAssociation::from_source(
            &source, &typed, symbols, &core, &request,
        ).unwrap();
        let policy = Policy::default();
        let (consumed_caller, caller_fingerprint) = consume_caller(
            &source, &typed, symbols, &core, &request, &policy,
        ).unwrap();
        assert_eq!(caller_fingerprint, policy.policy_fingerprint());
        let native_caller = NativeCaller::from_source(
            &source, &typed, symbols, &core, &request, &policy,
        ).unwrap();
        assert!(native_caller.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        let caller_identity_before = caller_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
        assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), caller_identity_before);
        let native = Native::from_source(
            &source, &typed, symbols, &core, &request, &policy,
        ).unwrap();
        assert!(native.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        let identity_before = native.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap();
        let raw = canonical_unary_child(&source, &typed, symbols, &core, &request).unwrap();
        assert_eq!(identity_before.0.vc_fingerprint(), raw.0);
        assert_eq!(identity_before.1, raw.3);
        let (consumed, fingerprint) = consume(
            &source, &typed, symbols, &core, &request, &policy,
        ).unwrap();
        assert_eq!(fingerprint, policy.policy_fingerprint());
        assert_eq!(checked_existential, existential);
        assert!(std::ptr::eq(retained.core(), &core));
        assert_eq!(retained.target(), (algorithm, flow, statement, (input.var, None), (*var, None)));
        assert_eq!(retained.witness(), request.actual);
        assert_eq!(retained.context(), [expected.1.1]);
        let schema = retained.checker_schema_version();
        for denied in [
            policy.clone().with_kernel_evidence_formats([]),
            policy.clone().with_kernel_evidence_formats([Format::FormulaSubstitution]),
            policy.clone().with_checker_schema_version(schema - 1),
            policy.clone().with_kernel_evidence_formats([Format::BuiltinKernelEvidence])
                .with_checker_schema_version(schema + 1),
        ] {
            let denied_before = denied.clone();
            assert_eq!(consume_single(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(NativeSingle::from_source(&source, &typed, symbols, &core, &request, &denied).err().unwrap(), "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(native_single.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap_err(), "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &core, &request, &denied).unwrap_err(), "algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected");
            assert_eq!(consumed_single.request(), &request);
            assert_eq!(consumed_single.descriptor(), &single);
            assert_eq!(consumed_single.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), single_identity);
            assert_eq!(single_fingerprint, policy.policy_fingerprint());
            assert_eq!(consume_typing(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(NativeTyping::from_source(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(native_typing.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e1_typing_policy_rejected");
            assert_eq!(consumed_typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), typing_identity);
            assert_eq!(consumed_typing.descriptor(), &caller_typing);
            assert_eq!(policy_fingerprint, policy.policy_fingerprint());
            assert_eq!(NativeInhabitation::from_source(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(native_inhabitation.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(native_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.native_e1_policy_rejected");
            assert_eq!(consume(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_child_policy_rejected");
            assert_eq!(consume_caller(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(NativeCaller::from_source(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(native_caller.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_caller_e4_policy_rejected");
            assert_eq!(inhabitation_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), e1_identity);
            assert_eq!(typing_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), typing_identity);
            assert_eq!(caller_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), caller_identity_before);
            assert_eq!(caller_fingerprint, policy.policy_fingerprint());
            assert_eq!(Native::from_source(&source, &typed, symbols, &core, &request, &denied).err().unwrap(),
                "algorithm.proof.unary_child_policy_rejected");
            assert_eq!(native.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_child_policy_rejected");
            assert_eq!(native.obligation_identity(&source, &typed, symbols, &core, &request, &denied).unwrap_err(),
                "algorithm.proof.unary_child_policy_rejected");
            assert_eq!(denied, denied_before);
            assert_eq!(fingerprint, policy.policy_fingerprint());
        }
        for current_policy in [
            policy.clone(),
            policy.clone().with_kernel_evidence_formats([Format::BuiltinKernelEvidence]),
            Policy::development(),
            Policy::interactive(),
            policy.clone().with_profile_id("unary-child-current"),
            policy.clone().with_schema_version(policy.schema_version() + 1),
        ] {
            let policy_before = current_policy.clone();
            for _ in 0..2 {
                let (current, current_fingerprint) = consume(
                    &source, &typed, symbols, &core, &request, &current_policy,
                ).unwrap();
                let (current_single, current_single_fingerprint) = consume_single(
                    &source, &typed, symbols, &core, &request, &current_policy,
                ).unwrap();
                assert_eq!(current_single_fingerprint, current_policy.policy_fingerprint());
                for product in [&consumed_single, &current_single] {
                    assert_eq!(product.request(), &request);
                    assert_eq!(product.descriptor(), &single);
                    assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), single_identity);
                }
                let (current_typing, current_typing_fingerprint) = consume_typing(
                    &source, &typed, symbols, &core, &request, &current_policy,
                ).unwrap();
                let current_native_single = NativeSingle::from_source(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                for product in [&native_single, &current_native_single] {
                    assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &current_policy).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &current_policy).unwrap().unwrap(), single_identity);
                }
                let current_native_typing = NativeTyping::from_source(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                for product in [&native_typing, &current_native_typing] {
                    assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &current_policy).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &current_policy).unwrap().unwrap(), typing_identity);
                }
                assert_eq!(current_typing_fingerprint, current_policy.policy_fingerprint());
                for product in [&consumed_typing, &current_typing] {
                    assert_eq!(product.request(), &request);
                    assert_eq!(product.descriptor(), &caller_typing);
                    assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), typing_identity);
                }
                let (current_caller, current_caller_fingerprint) = consume_caller(
                    &source, &typed, symbols, &core, &request, &current_policy,
                ).unwrap();
                assert_eq!(current_caller_fingerprint, current_policy.policy_fingerprint());
                for product in [&caller_association, &consumed_caller, &current_caller] {
                    assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
                    assert_eq!(product.request(), &request);
                    assert_eq!(product.descriptor(), &caller_e4);
                    assert!(std::ptr::eq(product.result().core(), &core));
                    assert_eq!(product.result().target(), composed.target());
                    assert_eq!(product.result().witness(), request.actual);
                    assert_eq!(product.result().context(), composed.context());
                    assert_eq!(product.result().checker_schema_version(), composed.checker_schema_version());
                }
                let current_native_inhabitation = NativeInhabitation::from_source(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                for product in [&native_inhabitation, &current_native_inhabitation] {
                    assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &current_policy).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &current_policy).unwrap().unwrap(), e1_identity);
                }
                let current_native_caller = NativeCaller::from_source(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                for product in [&native_caller, &current_native_caller] {
                    assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &current_policy).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &current_policy).unwrap().unwrap(), caller_identity_before);
                }
                let current_native = Native::from_source(&source, &typed, symbols, &core, &request, &current_policy).unwrap();
                for product in [&native, &current_native] {
                    assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &current_policy).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &current_policy).unwrap().unwrap(), identity_before);
                }
                assert_eq!(current_fingerprint, current_policy.policy_fingerprint());
                for product in [&association, &consumed, &current] {
                    assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
                    assert_eq!(product.request(), &request);
                    assert_eq!(product.descriptor(), &existential);
                    let result = product.result();
                    assert!(std::ptr::eq(result.core(), &core));
                    assert_eq!(result.target(), retained.target());
                    assert_eq!(result.witness(), retained.witness());
                    assert_eq!(result.context(), retained.context());
                    assert_eq!(result.checker_schema_version(), schema);
                }
            }
            assert_eq!(current_policy, policy_before);
        }
        assert_eq!(mizar_vc::generator::generate_source_unary_child_call_existential_request(
            &source, &typed, symbols, &core, &request,
        ).unwrap(), existential);
        let cloned_core = core.clone();
        for current_core in [&core, &cloned_core] {
            assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e4_request(
                &source, &typed, symbols, current_core, &request,
            ).unwrap(), caller_e4);
            let (_, current_child) = mizar_vc::generator::check_source_unary_child_call_existential_result(
                &source, &typed, symbols, current_core, &request,
            ).unwrap();
            let (current_association, current_fingerprint) = consume_caller(
                &source, &typed, symbols, current_core, &request, &policy,
            ).unwrap();
            assert_eq!(current_fingerprint, policy.policy_fingerprint());
            for _ in 0..2 {
                assert_eq!(single_valuedness(&source, &typed, symbols, current_core, &request).unwrap(), single);
                assert_eq!(check_single_valuedness(&source, &typed, symbols, current_core, &request).unwrap(), single);
                assert_eq!(canonical_caller_single(&source, &typed, symbols, current_core, &request).unwrap(), single_raw);
                let current_single = SingleAssociation::from_source(&source, &typed, symbols, current_core, &request).unwrap();
                let (current_single_schema, current_scalar) = SingleAssociation::from_source_with_schema(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap();
                assert_eq!((current_single_schema.descriptor().clone(), current_scalar), check_single_schema(&source, &typed, symbols, current_core, &request).unwrap());
                assert_eq!(current_scalar, single_association_schema);
                let (fresh_single, fresh_fingerprint) = consume_single(&source, &typed, symbols, current_core, &request, &policy).unwrap();
                assert_eq!(fresh_fingerprint, policy.policy_fingerprint());
                for product in [&current_single, &current_single_schema, &fresh_single] {
                    assert_eq!(product.request(), &request);
                    assert_eq!(product.descriptor(), &single);
                    assert!(product.matches_source(&source, &typed, symbols, current_core, &request).unwrap());
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, current_core, &request).unwrap().unwrap(), single_identity);
                    assert_eq!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core));
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core).then(|| single_identity.clone()));
                }
                for product in [&single_association, &single_schema_association, &consumed_single] {
                    assert_eq!(product.matches_source(&source, &typed, symbols, current_core, &request).unwrap(), std::ptr::eq(current_core, &core));
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, current_core, &request).unwrap(), std::ptr::eq(current_core, &core).then(|| single_identity.clone()));
                }
                assert_eq!(check_single_schema(&source, &typed, symbols, current_core, &request).unwrap(), (single.clone(), single_schema.unwrap()));
                assert!(mizar_kernel::checker::check_unary_caller_return_single_valuedness(
                    current_core, &request, flow, single_targets,
                    [first_var, second_var], [(first_var, None), (second_var, None)],
                    &[expected.1.1],
                ));
                assert_eq!(mizar_kernel::checker::check_unary_caller_return_single_valuedness_schema(
                    current_core, &request, flow, single_targets,
                    [first_var, second_var], [(first_var, None), (second_var, None)],
                    &[expected.1.1],
                ), single_schema);
                assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap(), caller_typing);
                assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap(), caller_typing);
                let (current_typing, current_association_schema) = mizar_proof::status::SourceUnaryCallerE1TypingAssociation::from_source_with_schema(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap();
                let current_native_single = NativeSingle::from_source(&source, &typed, symbols, current_core, &request, &policy).unwrap();
                assert!(current_native_single.adopt_original_request(&source, &typed, symbols, current_core, &request, &policy).unwrap());
                assert_eq!(current_native_single.obligation_identity(&source, &typed, symbols, current_core, &request, &policy).unwrap().unwrap(), single_identity);
                assert_eq!(native_single.adopt_original_request(&source, &typed, symbols, current_core, &request, &policy).unwrap(), std::ptr::eq(current_core, &core));
                assert_eq!(native_single.obligation_identity(&source, &typed, symbols, current_core, &request, &policy).unwrap(), std::ptr::eq(current_core, &core).then(|| single_identity.clone()));
                let current_native_typing = NativeTyping::from_source(&source, &typed, symbols, current_core, &request, &policy).unwrap();
                assert!(current_native_typing.adopt_original_request(&source, &typed, symbols, current_core, &request, &policy).unwrap());
                assert_eq!(current_native_typing.obligation_identity(&source, &typed, symbols, current_core, &request, &policy).unwrap().unwrap(), typing_identity);
                assert_eq!(native_typing.adopt_original_request(&source, &typed, symbols, current_core, &request, &policy).unwrap(), std::ptr::eq(current_core, &core));
                assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, current_core, &request, &policy).unwrap(), std::ptr::eq(current_core, &core).then(|| typing_identity.clone()));
                assert_eq!(current_association_schema, association_schema);
                assert_eq!(current_typing.request(), &request);
                assert_eq!(current_typing.descriptor(), &caller_typing);
                assert_eq!(canonical_caller_typing(&source, &typed, symbols, current_core, &request).unwrap(), typing_raw);
                assert_eq!(current_typing.obligation_identity(&source, &typed, symbols, current_core, &request).unwrap().unwrap(), typing_identity);
                let (consumed_current, current_fingerprint) = consume_typing(&source, &typed, symbols, current_core, &request, &policy).unwrap();
                assert_eq!(current_fingerprint, policy.policy_fingerprint());
                assert_eq!(consumed_current.request(), &request);
                assert_eq!(consumed_current.descriptor(), &caller_typing);
                assert!(consumed_current.matches_source(&source, &typed, symbols, current_core, &request).unwrap());
                assert_eq!(consumed_current.obligation_identity(&source, &typed, symbols, current_core, &request).unwrap().unwrap(), typing_identity);
                assert_eq!(consumed_current.matches_source(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core));
                for product in [&typing_association, &schema_association, &consumed_typing] {
                    assert_eq!(product.obligation_identity(&source, &typed, symbols, current_core, &request).unwrap(), std::ptr::eq(current_core, &core).then(|| typing_identity.clone()));
                    assert_eq!(product.matches_source(&source, &typed, symbols, current_core, &request).unwrap(), std::ptr::eq(current_core, &core));
                }
                assert_eq!(current_typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core).then(|| typing_identity.clone()));
                assert!(current_typing.matches_source(&source, &typed, symbols, current_core, &request).unwrap());
                assert_eq!(current_typing.matches_source(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core));
                assert!(mizar_kernel::checker::check_unary_caller_return_typing(
                    current_core, &request, flow, composed.target(), *var,
                    ((*var, None), "object"), &[expected.1.1],
                ));
                let current_schema = mizar_kernel::checker::check_unary_caller_return_typing_schema(
                    current_core, &request, flow, composed.target(), *var,
                    ((*var, None), "object"), &[expected.1.1],
                );
                assert_eq!(current_schema, typing_schema);
                assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap(), (caller_typing.clone(), current_schema.unwrap()));
                assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_inhabitation_request(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap(), caller_e1);
                let (descriptor, result) = mizar_vc::generator::check_source_unary_child_call_caller_e1_inhabitation_result(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap();
                assert_eq!(descriptor, caller_e1);
                let current_inhabitation = InhabitationAssociation::from_source(
                    &source, &typed, symbols, current_core, &request,
                ).unwrap();
                assert_eq!(canonical_caller_e1(&source, &typed, symbols, current_core, &request).unwrap(), e1_raw);
                assert_eq!(current_inhabitation.obligation_identity(&source, &typed, symbols, current_core, &request).unwrap().unwrap(), e1_identity);
                assert_eq!(inhabitation_association.obligation_identity(&source, &typed, symbols, current_core, &request).unwrap(), std::ptr::eq(current_core, &core).then(|| e1_identity.clone()));
                assert_eq!(current_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core).then(|| e1_identity.clone()));
                assert!(current_inhabitation.matches_source(&source, &typed, symbols, current_core, &request).unwrap());
                assert_eq!(inhabitation_association.matches_source(&source, &typed, symbols, current_core, &request).unwrap(), std::ptr::eq(current_core, &core));
                assert_eq!(current_inhabitation.matches_source(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core));
                assert_eq!(current_inhabitation.request(), &request);
                assert_eq!(current_inhabitation.descriptor(), &caller_e1);
                assert!(std::ptr::eq(current_inhabitation.result().core(), current_core));
                assert_eq!(current_inhabitation.result().binder(), inhabited.binder());
                assert_eq!(current_inhabitation.result().context(), inhabited.context());
                assert_eq!(current_inhabitation.result().checker_schema_version(), inhabited.checker_schema_version());
                assert!(std::ptr::eq(result.core(), current_core));
                assert_eq!(result.binder(), inhabited.binder());
                assert_eq!(result.context(), inhabited.context());
                assert_eq!(result.checker_schema_version(), inhabited.checker_schema_version());
                let (descriptor, result) = mizar_vc::generator::check_source_unary_child_call_caller_e4_result(
                    &source, &typed, symbols, current_core, &request, &current_child,
                ).unwrap();
                assert_eq!(descriptor, caller_e4);
                assert!(std::ptr::eq(result.core(), current_core));
                assert_eq!(result.target(), composed.target());
                assert_eq!(result.witness(), request.actual);
                assert_eq!(result.context(), composed.context());
                assert_eq!(result.checker_schema_version(), composed.checker_schema_version());
                assert!(current_association.matches_source(&source, &typed, symbols, current_core, &request).unwrap());
                assert_eq!(current_association.matches_source(&source, &typed, symbols, &core, &request).unwrap(), std::ptr::eq(current_core, &core));
                assert_eq!(caller_association.matches_source(&source, &typed, symbols, current_core, &request).unwrap(), std::ptr::eq(current_core, &core));
                assert_eq!(current_association.request(), &request);
                assert_eq!(current_association.descriptor(), &descriptor);
                assert!(std::ptr::eq(current_association.result().core(), current_core));
                assert_eq!(current_association.result().target(), result.target());
                assert_eq!(current_association.result().witness(), result.witness());
                assert_eq!(current_association.result().context(), result.context());
                assert_eq!(current_association.result().checker_schema_version(), result.checker_schema_version());
            }
        }
        for product in [&typing_association, &schema_association] {
            assert_eq!(product.request(), &request);
            assert_eq!(product.descriptor(), &caller_typing);
            assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), typing_identity);
        }
        assert_eq!(caller_association.request(), &request);
        assert_eq!(caller_association.descriptor(), &caller_e4);
        assert!(inhabitation_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(inhabitation_association.request(), &request);
        assert_eq!(inhabitation_association.descriptor(), &caller_e1);
        assert!(std::ptr::eq(inhabitation_association.result().core(), &core));
        assert_eq!(inhabitation_association.result().binder(), inhabited.binder());
        assert_eq!(inhabitation_association.result().context(), inhabited.context());
        assert_eq!(inhabitation_association.result().checker_schema_version(), inhabited.checker_schema_version());
        for product in [&single_association, &single_schema_association] {
            assert_eq!(product.request(), &request);
            assert_eq!(product.descriptor(), &single);
            assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        }
        assert_eq!(cloned_core, core_before.0);
        assert_eq!((&core, &request), (&core_before.0, &core_before.1));
        assert_eq!(
            lower_source_unary_child_call(
                &check_source_unary_child_call(&source, symbols, &typed).unwrap()
            )
            .unwrap(),
            (core, request)
        );
        assert_eq!((source, typed, symbols.clone()), before);
    }
}

#[test]
fn unary_child_descriptor_refuses_request_core_and_authentication_drift_atomically() {
    use mizar_proof::status::SourceUnaryCallerE1TypingAssociation as TypingAssociation;
    use mizar_checker::{
        type_checker::check_source_unary_child_call as check,
        typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNodeKind},
    };
    use mizar_core::{
        core_ir::{
            CoreAlgorithmId, CoreAlgorithmStmtId, CoreAlgorithmStmtKind as S,
            CoreFormulaId, CoreFormulaKind as F, CoreIr, CoreIrParts, CoreTermId,
            CoreTermKind as T, CoreVarId,
        },
        elaborator::lower_source_unary_child_call as lower,
    };
    use mizar_vc::generator::{
        check_source_unary_child_call_caller_e1_inhabitation_result as inhabit,
        check_source_unary_child_call_caller_e1_typing_request as check_typing,
        check_source_unary_child_call_caller_e1_typing_request_with_schema as check_typing_schema,
        check_source_unary_child_call_caller_e4_result as compose,
        check_source_unary_child_call_existential_result as retain,
        generate_source_unary_child_call_caller_e1_inhabitation_request as caller_e1,
        generate_source_unary_child_call_caller_e4_request as caller_e4,
        generate_source_unary_child_call_caller_e1_typing_request as caller_typing,
        generate_source_unary_child_call_descriptor as describe,
        generate_source_unary_child_call_existential_request as generate,
    };
    use mizar_kernel::checker::{
        check_unary_caller_return_single_valuedness as single_kernel,
        check_unary_caller_return_single_valuedness_schema as single_schema,
        check_unary_caller_return_typing as typing_kernel,
        check_unary_caller_return_postcondition as e2_kernel,
        check_unary_caller_return_postcondition_schema as e2_schema,
        check_unary_caller_return_typing_schema as typing_schema,
        check_unary_caller_returns_existential_result as compose_kernel,
        check_unary_child_returns_existential_result as kernel,
    };
    use mizar_proof::{
        policy::VerifierPolicy as Policy,
        status::{NativeUnaryCallerE1Inhabitation as NativeInhabitation, SourceUnaryCallerE1InhabitationAssociation as InhabitationAssociation, NativeUnaryCallerE4Existential as NativeCaller, NativeUnaryChildCallExistential as Native, SourceUnaryCallerE4Association as CallerAssociation, SourceUnaryChildCallAssociation as Association, consume_source_unary_child_call_existential as consume, consume_source_unary_caller_e4_existential as consume_caller},
    };
    let text = "definition let a be object; algorithm child(a) -> object do return a; end; end; definition let b be object; algorithm caller(b) -> object do return child(b); end; end;";
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(text, "unary-child", "atomic", 0);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let symbols = collected.env();
    let checked = check(&source, symbols, &typed).unwrap();
    let (core, request) = lower(&checked).unwrap();
    let before = (source.clone(), typed.clone(), symbols.clone(), core.clone(), request.clone());
    assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e2_request(&source, &typed, symbols, &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request(&source, &typed, symbols, &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    let genuine = describe(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_existential = generate(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_caller_e1 = caller_e1(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_caller_e4 = caller_e4(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_single = single_valuedness(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_single_raw = canonical_caller_single(&source, &typed, symbols, &core, &request).unwrap();
    let single_association = SingleAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
    let (single_schema_association, single_association_schema) = SingleAssociation::from_source_with_schema(
        &source, &typed, symbols, &core, &request,
    ).unwrap();
    assert_eq!((single_schema_association.descriptor().clone(), single_association_schema), check_single_schema(&source, &typed, symbols, &core, &request).unwrap());
    for product in [&single_association, &single_schema_association] {
        assert_eq!(product.request(), &request);
        assert_eq!(product.descriptor(), &genuine_single);
        assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    }
    assert_eq!(check_single_valuedness(&source, &typed, symbols, &core, &request).unwrap(), genuine_single);
    assert_eq!(check_single_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine_single.clone(), 1));
    let genuine_single_identity = single_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
    assert_eq!(genuine_single_identity.1, genuine_single_raw.3);
    let genuine_typing = caller_typing(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(check_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing);
    assert_eq!(check_typing_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine_typing.clone(), 1));
    let (typing_association, association_schema) = TypingAssociation::from_source_with_schema(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!((typing_association.descriptor().clone(), association_schema), check_typing_schema(&source, &typed, symbols, &core, &request).unwrap());
    let genuine_typing_raw = canonical_caller_typing(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(canonical_ensures_typing(&source, &typed, symbols, &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(canonical_ensures_single(&source, &typed, symbols, &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(single_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(typing_association.obligation_identity_with_ensures(
        &source, &typed, symbols, &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    let genuine_typing_identity = typing_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
    assert_eq!(genuine_typing_identity.1, genuine_typing_raw.3);
    let (_, retained) = retain(&source, &typed, symbols, &core, &request).unwrap();
    let (composed_descriptor, composed) = compose(&source, &typed, symbols, &core, &request, &retained).unwrap();
    assert_eq!(composed_descriptor, genuine_caller_e4);
    let inhabitation_association = InhabitationAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_e1_raw = canonical_caller_e1(&source, &typed, symbols, &core, &request).unwrap();
    let genuine_e1_identity = inhabitation_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
    assert_eq!(genuine_e1_identity.1, genuine_e1_raw.3);
    let caller_association = CallerAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
    let association = Association::from_source(&source, &typed, symbols, &core, &request).unwrap();
    let policy = Policy::default();
    let denied = policy.clone().with_kernel_evidence_formats([]);
    let policies_before = (policy.clone(), denied.clone());
    let native_single = NativeSingle::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_single_identity);
    let native_typing = NativeTyping::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_typing_identity);
    let (consumed_single, single_fingerprint) = consume_single(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(single_fingerprint, policy.policy_fingerprint());
    let (consumed_typing, typing_fingerprint) = consume_typing(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(typing_fingerprint, policy.policy_fingerprint());
    let native = Native::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let native_caller = NativeCaller::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let native_inhabitation = NativeInhabitation::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(native_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_e1_identity);
    let (consumed, fingerprint) = consume(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let (consumed_caller, caller_fingerprint) = consume_caller(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let genuine_caller_identity = caller_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap();
    assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_caller_identity);
    let genuine_caller_raw = canonical_caller_e4(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(genuine_caller_identity.1, genuine_caller_raw.3);
    let cloned_core = core.clone();
    let (_, cloned_child) = retain(&source, &typed, symbols, &cloned_core, &request).unwrap();
    assert_eq!(check_single_schema(&source, &typed, symbols, &cloned_core, &request).unwrap(), (genuine_single.clone(), 1));
    assert_eq!(canonical_caller_single(&source, &typed, symbols, &cloned_core, &request).unwrap(), genuine_single_raw);
    for product in [&single_association, &single_schema_association] {
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap(), None);
    }
    let cloned_single = SingleAssociation::from_source(&source, &typed, symbols, &cloned_core, &request).unwrap();
    assert_eq!(cloned_single.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap().unwrap(), genuine_single_identity);
    assert_eq!(cloned_single.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
    for (current_core, foreign_child) in [(&core, &cloned_child), (&cloned_core, &retained)] {
        assert_eq!(compose(&source, &typed, symbols, current_core, &request, foreign_child).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e4_request");
        assert!(compose_kernel(current_core, &request, composed.target(), foreign_child, retained.context()).is_none());
    }
    let genuine_identity = native.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap();
    assert_eq!(canonical_unary_child(&source, &typed, symbols, &cloned_core, &request).unwrap(), canonical_unary_child(&source, &typed, symbols, &core, &request).unwrap());
    assert_eq!(canonical_caller_e4(&source, &typed, symbols, &cloned_core, &request).unwrap(), genuine_caller_raw);
    assert_eq!(canonical_caller_e1(&source, &typed, symbols, &cloned_core, &request).unwrap(), genuine_e1_raw);
    assert_eq!(caller_typing(&source, &typed, symbols, &cloned_core, &request).unwrap(), genuine_typing);
    assert_eq!(check_typing(&source, &typed, symbols, &cloned_core, &request).unwrap(), genuine_typing);
    assert_eq!(check_typing_schema(&source, &typed, symbols, &cloned_core, &request).unwrap(), (genuine_typing.clone(), 1));
    assert!(!typing_association.matches_source(&source, &typed, symbols, &cloned_core, &request).unwrap());
    assert_eq!(canonical_caller_typing(&source, &typed, symbols, &cloned_core, &request).unwrap(), genuine_typing_raw);
    assert_eq!(typing_association.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap(), None);
    let (cloned_typing, current_schema) = TypingAssociation::from_source_with_schema(&source, &typed, symbols, &cloned_core, &request).unwrap();
    assert_eq!(current_schema, association_schema);
    assert_eq!(cloned_typing.request(), &request);
    assert_eq!(cloned_typing.descriptor(), &genuine_typing);
    assert!(cloned_typing.matches_source(&source, &typed, symbols, &cloned_core, &request).unwrap());
    assert!(!cloned_typing.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert_eq!(cloned_typing.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap().unwrap(), genuine_typing_identity);
    assert_eq!(cloned_typing.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
    assert_eq!(inhabitation_association.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap(), None);
    let cloned_inhabitation = InhabitationAssociation::from_source(&source, &typed, symbols, &cloned_core, &request).unwrap();
    assert_eq!(cloned_inhabitation.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap().unwrap(), genuine_e1_identity);
    assert_eq!(cloned_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
    assert_eq!(caller_association.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap(), None);
    let (cloned_caller, cloned_caller_fingerprint) = consume_caller(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap();
    assert_eq!(cloned_caller_fingerprint, policy.policy_fingerprint());
    assert!(std::ptr::eq(cloned_caller.result().core(), &cloned_core));
    assert_eq!(cloned_caller.obligation_identity(&source, &typed, symbols, &cloned_core, &request).unwrap().unwrap(), genuine_caller_identity);
    assert_eq!(cloned_caller.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
    for current_policy in [&policy, &denied] {
        assert_eq!(native.obligation_identity(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap(), None);
    }
    assert_eq!(retain(&source, &typed, symbols, &cloned_core, &request).unwrap().0, genuine_existential);
    assert!(!association.matches_source(&source, &typed, symbols, &cloned_core, &request).unwrap());
    assert!(!caller_association.matches_source(&source, &typed, symbols, &cloned_core, &request).unwrap());
    let cloned_association = Association::from_source(&source, &typed, symbols, &cloned_core, &request).unwrap();
    assert!(cloned_association.matches_source(&source, &typed, symbols, &cloned_core, &request).unwrap());
    let (cloned_consumed, cloned_fingerprint) = consume(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap();
    assert_eq!(cloned_fingerprint, policy.policy_fingerprint());
    assert_eq!(cloned_consumed.request(), &request);
    assert_eq!(cloned_consumed.descriptor(), &genuine_existential);
    assert!(std::ptr::eq(cloned_consumed.result().core(), &cloned_core));
    assert!(cloned_consumed.matches_source(&source, &typed, symbols, &cloned_core, &request).unwrap());
    assert!(!cloned_consumed.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert!(!consumed.matches_source(&source, &typed, symbols, &cloned_core, &request).unwrap());
    assert!(!native.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap());
    assert!(!native.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, &denied).unwrap());
    let cloned_native_single = NativeSingle::from_source(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap();
    assert!(cloned_native_single.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap());
    assert_eq!(cloned_native_single.obligation_identity(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap().unwrap(), genuine_single_identity);
    let cloned_native_typing = NativeTyping::from_source(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap();
    assert!(cloned_native_typing.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap());
    assert_eq!(cloned_native_typing.obligation_identity(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap().unwrap(), genuine_typing_identity);
    let cloned_native_inhabitation = NativeInhabitation::from_source(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap();
    assert!(cloned_native_inhabitation.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap());
    assert_eq!(cloned_native_inhabitation.obligation_identity(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap().unwrap(), genuine_e1_identity);
    let cloned_native_caller = NativeCaller::from_source(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap();
    assert!(cloned_native_caller.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap());
    assert_eq!(cloned_native_caller.obligation_identity(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap().unwrap(), genuine_caller_identity);
    for current_policy in [&policy, &denied] {
        assert!(!native_typing.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap());
        assert!(!native_single.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap());
        assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap(), None);
        assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap(), None);
        assert!(!cloned_native_typing.adopt_original_request(&source, &typed, symbols, &core, &request, current_policy).unwrap());
        assert!(!cloned_native_single.adopt_original_request(&source, &typed, symbols, &core, &request, current_policy).unwrap());
        assert_eq!(cloned_native_single.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
        assert_eq!(cloned_native_typing.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
        assert!(!native_inhabitation.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap());
        assert!(!cloned_native_inhabitation.adopt_original_request(&source, &typed, symbols, &core, &request, current_policy).unwrap());
        assert_eq!(native_inhabitation.obligation_identity(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap(), None);
        assert_eq!(cloned_native_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
        assert!(!native_caller.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap());
        assert!(!cloned_native_caller.adopt_original_request(&source, &typed, symbols, &core, &request, current_policy).unwrap());
        assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &cloned_core, &request, current_policy).unwrap(), None);
        assert_eq!(cloned_native_caller.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
    }
    let cloned_native = Native::from_source(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap();
    assert!(cloned_native.adopt_original_request(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap());
    assert!(!cloned_native.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
    assert!(!cloned_native.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap());
    assert_eq!(cloned_native.obligation_identity(&source, &typed, symbols, &cloned_core, &request, &policy).unwrap().unwrap(), genuine_identity);
    assert_eq!(cloned_native.obligation_identity(&source, &typed, symbols, &core, &request, &denied).unwrap(), None);
    let target = retained.target();
    let binder = target.4.0;
    let callee = core.algorithms().get(request.callee).unwrap();
    let caller = core.algorithms().get(request.caller).unwrap();
    let formal_guard = callee.params[0].ty_guard.unwrap();
    let actual_guard = caller.params[0].ty_guard.unwrap();
    let S::Return(Some(formal_return)) = core.algorithm_statements().get(callee.statements[0]).unwrap().kind else {
        panic!("callee Return")
    };
    assert!(kernel(&core, &request, target, binder, request.actual, &[actual_guard]).is_some());
    let mizar_vc::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns {
        algorithm, flow, statement, input, result,
    } = genuine_caller_e4.1[0].shape else {
        panic!("caller normal-return descriptor")
    };
    let caller_target = (algorithm, flow, statement, (input.var, input.definition), (result.var, result.definition));
    let e2_conclusion = [caller_target.4, caller_target.3];
    let conclusion = ((binder, None), "object");
    let binders = [binder, CoreVarId::new(binder.index() + 1)];
    let single_targets = binders.map(|result| {
        let mut target = caller_target;
        target.4 = (result, None);
        target
    });
    let equality = binders.map(|var| (var, None));
    for current_core in [&core, &cloned_core] {
        assert!(e2_kernel(current_core, &request, target.1, caller_target, binder, e2_conclusion, &[actual_guard]));
        assert_eq!(e2_schema(current_core, &request, target.1, caller_target, binder, e2_conclusion, &[actual_guard]), Some(1));
        assert!(single_kernel(current_core, &request, target.1, single_targets, binders, equality, &[actual_guard]));
        assert_eq!(single_schema(current_core, &request, target.1, single_targets, binders, equality, &[actual_guard]), Some(1));
        assert!(single_kernel(current_core, &request, target.1, [single_targets[1], single_targets[0]], [binders[1], binders[0]], [equality[1], equality[0]], &[actual_guard]));
        assert_eq!(single_schema(current_core, &request, target.1, [single_targets[1], single_targets[0]], [binders[1], binders[0]], [equality[1], equality[0]], &[actual_guard]), Some(1));
    }
    for side in 0..2 {
        let mut direct_targets = single_targets;
        direct_targets[side] = target;
        direct_targets[side].4 = equality[side];
        assert!(!single_kernel(&core, &request, target.1, direct_targets, binders, equality, &[actual_guard]));
        assert_eq!(single_schema(&core, &request, target.1, direct_targets, binders, equality, &[actual_guard]), None);
        for captured in [request.formal, target.3.0, request.callee_result, request.caller_result, binders[1 - side]] {
            let mut changed_targets = single_targets;
            let mut changed_binders = binders;
            let mut changed_equality = equality;
            changed_targets[side].4 = (captured, None);
            changed_binders[side] = captured;
            changed_equality[side] = (captured, None);
            assert!(!single_kernel(&core, &request, target.1, changed_targets, changed_binders, changed_equality, &[actual_guard]), "single captured binder {side}: {captured:?}");
            assert_eq!(single_schema(&core, &request, target.1, changed_targets, changed_binders, changed_equality, &[actual_guard]), None);
        }
        for wrong in [(binders[1 - side], None), (request.formal, None), (binders[side], Some(request.statement)), (binders[side], Some(CoreAlgorithmStmtId::new(usize::MAX)))] {
            let mut changed = equality;
            changed[side] = wrong;
            assert!(!single_kernel(&core, &request, target.1, single_targets, binders, changed, &[actual_guard]), "single equality {side}: {wrong:?}");
            assert_eq!(single_schema(&core, &request, target.1, single_targets, binders, changed, &[actual_guard]), None);
        }
    }
    assert!(!single_kernel(&core, &request, target.1, single_targets, binders, [equality[1], equality[0]], &[actual_guard]));
    assert_eq!(single_schema(&core, &request, target.1, single_targets, binders, [equality[1], equality[0]], &[actual_guard]), None);
    assert!(typing_kernel(&core, &request, target.1, caller_target, binder, conclusion, &[actual_guard]));
    assert_eq!(typing_schema(&core, &request, target.1, caller_target, binder, conclusion, &[actual_guard]), Some(1));
    assert!(typing_kernel(&cloned_core, &request, target.1, caller_target, binder, conclusion, &[actual_guard]));
    assert_eq!(typing_schema(&cloned_core, &request, target.1, caller_target, binder, conclusion, &[actual_guard]), Some(1));
    assert!(!e2_kernel(&core, &request, target.1, target, binder, [target.4, target.3], &[actual_guard]), "caller E2 refuses a direct-return target");
    assert_eq!(e2_schema(&core, &request, target.1, target, binder, [target.4, target.3], &[actual_guard]), None);
    for side in 0..2 {
        for wrong in [e2_conclusion[1 - side], (request.formal, None), (binder, Some(request.statement)), (binder, Some(CoreAlgorithmStmtId::new(usize::MAX)))] {
            let mut changed = e2_conclusion;
            changed[side] = wrong;
            assert!(!e2_kernel(&core, &request, target.1, caller_target, binder, changed, &[actual_guard]), "E2 equality {side}: {wrong:?}");
            assert_eq!(e2_schema(&core, &request, target.1, caller_target, binder, changed, &[actual_guard]), None);
        }
    }
    assert!(!e2_kernel(&core, &request, target.1, caller_target, binder, [e2_conclusion[1], e2_conclusion[0]], &[actual_guard]));
    assert_eq!(e2_schema(&core, &request, target.1, caller_target, binder, [e2_conclusion[1], e2_conclusion[0]], &[actual_guard]), None);
    assert!(!typing_kernel(&core, &request, target.1, target, binder, conclusion, &[actual_guard]));
    assert_eq!(typing_schema(&core, &request, target.1, target, binder, conclusion, &[actual_guard]), None);
    assert!(!mizar_kernel::checker::check_algorithm_return_typing(&core, caller_target, binder, conclusion, &[actual_guard]));
    for wrong_flow in [caller_target.1, mizar_core::control_flow::ControlFlowId::new(usize::MAX)] {
        assert!(!e2_kernel(&core, &request, wrong_flow, caller_target, binder, e2_conclusion, &[actual_guard]));
        assert_eq!(e2_schema(&core, &request, wrong_flow, caller_target, binder, e2_conclusion, &[actual_guard]), None);
        assert!(!single_kernel(&core, &request, wrong_flow, single_targets, binders, equality, &[actual_guard]));
        assert_eq!(single_schema(&core, &request, wrong_flow, single_targets, binders, equality, &[actual_guard]), None);
        assert!(!typing_kernel(&core, &request, wrong_flow, caller_target, binder, conclusion, &[actual_guard]));
        assert_eq!(typing_schema(&core, &request, wrong_flow, caller_target, binder, conclusion, &[actual_guard]), None);
    }
    assert_eq!(composed.target(), caller_target);
    assert!(compose_kernel(&core, &request, caller_target, &retained, &[actual_guard]).is_some());
    assert!(compose_kernel(&core, &request, target, &retained, &[actual_guard]).is_none());
    assert!(compose_kernel(&core, &request, caller_target, &composed, &[actual_guard]).is_none());
    assert_eq!(compose(&source, &typed, symbols, &core, &request, &composed).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e4_request");
    let mut formal_target = target;
    formal_target.3.0 = request.formal;
    let formal_child = mizar_kernel::checker::check_algorithm_returns_existential_result(
        &core, formal_target, binder, formal_return, &[formal_guard],
    ).expect("formal-only child evidence is independently valid");
    let formal_targets = binders.map(|var| {
        let mut target = formal_target;
        target.4 = (var, None);
        target
    });
    assert!(mizar_kernel::checker::check_algorithm_return_single_valuedness(&core, formal_targets, binders, equality, &[formal_guard]));
    assert!(!single_kernel(&core, &request, target.1, formal_targets, binders, equality, &[formal_guard]));
    assert_eq!(single_schema(&core, &request, target.1, formal_targets, binders, equality, &[formal_guard]), None);
    assert!(mizar_kernel::checker::check_algorithm_return_typing(&core, formal_target, binder, conclusion, &[formal_guard]));
    assert!(!typing_kernel(&core, &request, target.1, formal_target, binder, conclusion, &[formal_guard]));
    assert_eq!(typing_schema(&core, &request, target.1, formal_target, binder, conclusion, &[formal_guard]), None);
    assert!(compose_kernel(&core, &request, caller_target, &formal_child, &[actual_guard]).is_none());
    assert_eq!(compose(&source, &typed, symbols, &core, &request, &formal_child).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e4_request");
    let mut different_binder = caller_target;
    different_binder.4.0 = CoreVarId::new(binder.index() + 1);
    assert!(compose_kernel(&core, &request, different_binder, &retained, &[actual_guard]).is_none());
    assert!(kernel(&core, &request, caller_target, binder, request.actual, &[actual_guard]).is_none());
    assert!(mizar_kernel::checker::check_algorithm_returns_existential_result(
        &core, caller_target, binder, request.actual, &[actual_guard],
    ).is_none());
    assert!(mizar_kernel::checker::check_algorithm_returns_existential_result(
        &core, target, binder, request.actual, &[actual_guard],
    ).is_none(), "the unchanged formal rule does not instantiate a caller input");
    for mutation in 0..18 {
        let mut changed = target;
        match mutation {
            0 => changed.0 = request.caller,
            1 => changed.0 = CoreAlgorithmId::new(usize::MAX),
            2 => changed.1 = mizar_core::control_flow::build_control_flow_ir(&core).flow_map[&request.caller],
            3 => changed.1 = mizar_core::control_flow::ControlFlowId::new(usize::MAX),
            4 => changed.2 = request.statement,
            5 => changed.2 = CoreAlgorithmStmtId::new(usize::MAX),
            6 => changed.3.0 = request.formal,
            7 => changed.3.0 = request.caller_result,
            8 => changed.3.0 = CoreVarId::new(usize::MAX),
            9 => changed.4.0 = request.callee_result,
            10 => changed.4.0 = request.caller_result,
            11 => changed.4.0 = CoreVarId::new(usize::MAX),
            12 => changed.3.1 = Some(request.statement),
            13 => changed.4.1 = Some(callee.statements[0]),
            14 => changed.3.1 = Some(CoreAlgorithmStmtId::new(usize::MAX)),
            15 => changed.4.1 = Some(CoreAlgorithmStmtId::new(usize::MAX)),
            16 => changed.4.0 = target.3.0,
            17 => changed.3.0 = binder,
            _ => unreachable!(),
        }
        assert!(kernel(&core, &request, changed, binder, request.actual, &[actual_guard]).is_none(), "target {mutation}");
        let mut caller_changed = caller_target;
        match mutation {
            0 => caller_changed.0 = request.callee,
            1 => caller_changed.0 = changed.0,
            2 => caller_changed.1 = target.1,
            3 => caller_changed.1 = changed.1,
            4 => caller_changed.2 = target.2,
            5 => caller_changed.2 = changed.2,
            6..=8 | 17 => caller_changed.3.0 = changed.3.0,
            9..=11 | 16 => caller_changed.4.0 = changed.4.0,
            12 | 14 => caller_changed.3.1 = changed.3.1,
            13 | 15 => caller_changed.4.1 = changed.4.1,
            _ => unreachable!(),
        }
        assert!(compose_kernel(&core, &request, caller_changed, &retained, &[actual_guard]).is_none(), "caller target {mutation}");
        assert!(!e2_kernel(&core, &request, target.1, caller_changed, binder, [caller_changed.4, caller_changed.3], &[actual_guard]), "E2 target {mutation}");
        assert_eq!(e2_schema(&core, &request, target.1, caller_changed, binder, [caller_changed.4, caller_changed.3], &[actual_guard]), None);
        assert!(!typing_kernel(&core, &request, target.1, caller_changed, binder, conclusion, &[actual_guard]), "typing target {mutation}");
        assert_eq!(typing_schema(&core, &request, target.1, caller_changed, binder, conclusion, &[actual_guard]), None);
        for side in 0..2 {
            let mut changed_targets = single_targets;
            changed_targets[side] = caller_changed;
            if matches!(mutation, 13 | 15) {
                changed_targets[side].4.0 = binders[side];
            } else if !matches!(mutation, 9..=11 | 16) {
                changed_targets[side].4 = equality[side];
            }
            assert!(!single_kernel(&core, &request, target.1, changed_targets, binders, equality, &[actual_guard]), "single target {side}: {mutation}");
            assert_eq!(single_schema(&core, &request, target.1, changed_targets, binders, equality, &[actual_guard]), None);
        }
        if matches!(mutation, 0..=8 | 12 | 14 | 17) {
            let changed_targets = equality.map(|result| {
                let mut changed = caller_changed;
                changed.4 = result;
                changed
            });
            assert!(!single_kernel(&core, &request, target.1, changed_targets, binders, equality, &[actual_guard]), "single shared target {mutation}");
            assert_eq!(single_schema(&core, &request, target.1, changed_targets, binders, equality, &[actual_guard]), None);
        }
    }
    for wrong in [formal_return, request.application, CoreTermId::new(usize::MAX)] {
        assert!(kernel(&core, &request, target, binder, wrong, &[actual_guard]).is_none(), "witness {wrong:?}");
    }
    for wrong in [request.formal, target.3.0, request.callee_result, request.caller_result, CoreVarId::new(usize::MAX)] {
        assert!(kernel(&core, &request, target, wrong, request.actual, &[actual_guard]).is_none(), "binder {wrong:?}");
        assert!(!e2_kernel(&core, &request, target.1, caller_target, wrong, e2_conclusion, &[actual_guard]), "E2 binder {wrong:?}");
        assert_eq!(e2_schema(&core, &request, target.1, caller_target, wrong, e2_conclusion, &[actual_guard]), None);
        assert!(!typing_kernel(&core, &request, target.1, caller_target, wrong, conclusion, &[actual_guard]), "typing binder {wrong:?}");
        assert_eq!(typing_schema(&core, &request, target.1, caller_target, wrong, conclusion, &[actual_guard]), None);
        assert!(!typing_kernel(&core, &request, target.1, caller_target, binder, ((wrong, None), "object"), &[actual_guard]), "typing subject {wrong:?}");
        assert_eq!(typing_schema(&core, &request, target.1, caller_target, binder, ((wrong, None), "object"), &[actual_guard]), None);
    }
    for captured in [request.formal, target.3.0, request.callee_result, request.caller_result] {
        let mut changed = target;
        changed.4.0 = captured;
        assert!(kernel(&core, &request, changed, captured, request.actual, &[actual_guard]).is_none(), "captured binder {captured:?}");
        let mut caller_changed = caller_target;
        caller_changed.4.0 = captured;
        assert!(!e2_kernel(&core, &request, target.1, caller_changed, captured, [caller_changed.4, caller_changed.3], &[actual_guard]), "E2 captured binder {captured:?}");
        assert_eq!(e2_schema(&core, &request, target.1, caller_changed, captured, [caller_changed.4, caller_changed.3], &[actual_guard]), None);
        assert!(!typing_kernel(&core, &request, target.1, caller_changed, captured, ((captured, None), "object"), &[actual_guard]), "typing captured binder {captured:?}");
        assert_eq!(typing_schema(&core, &request, target.1, caller_changed, captured, ((captured, None), "object"), &[actual_guard]), None);
    }
    for wrong in [((binder, None), "set"), ((binder, Some(request.statement)), "object"), ((binder, Some(CoreAlgorithmStmtId::new(usize::MAX))), "object")] {
        assert!(!typing_kernel(&core, &request, target.1, caller_target, binder, wrong, &[actual_guard]), "typing conclusion {wrong:?}");
        assert_eq!(typing_schema(&core, &request, target.1, caller_target, binder, wrong, &[actual_guard]), None);
    }
    for context in [vec![], vec![formal_guard], vec![actual_guard, formal_guard], vec![actual_guard, actual_guard], vec![CoreFormulaId::new(usize::MAX)]] {
        assert!(!e2_kernel(&core, &request, target.1, caller_target, binder, e2_conclusion, &context), "E2 context {context:?}");
        assert_eq!(e2_schema(&core, &request, target.1, caller_target, binder, e2_conclusion, &context), None);
        assert!(!single_kernel(&core, &request, target.1, single_targets, binders, equality, &context), "single context {context:?}");
        assert_eq!(single_schema(&core, &request, target.1, single_targets, binders, equality, &context), None);
        assert!(kernel(&core, &request, target, binder, request.actual, &context).is_none(), "context {context:?}");
        assert!(compose_kernel(&core, &request, caller_target, &retained, &context).is_none(), "caller context {context:?}");
        assert!(!typing_kernel(&core, &request, target.1, caller_target, binder, conclusion, &context), "typing context {context:?}");
        assert_eq!(typing_schema(&core, &request, target.1, caller_target, binder, conclusion, &context), None);
    }
    assert!(!e2_kernel(&core, &request, target.1, caller_target, binder, e2_conclusion, &[formal_guard, actual_guard]));
    assert_eq!(e2_schema(&core, &request, target.1, caller_target, binder, e2_conclusion, &[formal_guard, actual_guard]), None);
    assert!(!single_kernel(&core, &request, target.1, single_targets, binders, equality, &[formal_guard, actual_guard]));
    assert_eq!(single_schema(&core, &request, target.1, single_targets, binders, equality, &[formal_guard, actual_guard]), None);
    for mutation in 0..17 {
        let mut changed = request.clone();
        match mutation {
            0 => changed.callee = request.caller,
            1 => changed.caller = request.callee,
            2 => changed.application = request.actual,
            3 => changed.statement = callee.statements[0],
            4 => changed.actual = request.application,
            5 => changed.formal = request.callee_result,
            6 => changed.callee_result = request.formal,
            7 => changed.caller_result = request.formal,
            8 => changed.callee = CoreAlgorithmId::new(usize::MAX),
            9 => changed.caller = CoreAlgorithmId::new(usize::MAX),
            10 => changed.application = CoreTermId::new(usize::MAX),
            11 => changed.statement = CoreAlgorithmStmtId::new(usize::MAX),
            12 => changed.actual = CoreTermId::new(usize::MAX),
            13 => changed.formal = CoreVarId::new(usize::MAX),
            14 => changed.callee_result = CoreVarId::new(usize::MAX),
            15 => changed.caller_result = CoreVarId::new(usize::MAX),
            16 => {
                std::mem::swap(&mut changed.callee, &mut changed.caller);
                std::mem::swap(&mut changed.callee_result, &mut changed.caller_result);
            }
            _ => unreachable!(),
        }
        let changed_before = changed.clone();
        assert_eq!(describe(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "request {mutation}");
        assert_eq!(canonical_unary_child(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "request {mutation}");
        assert_eq!(canonical_caller_e4(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "request {mutation}");
        assert_eq!(canonical_caller_e1(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "request {mutation}");
        assert_eq!(canonical_caller_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "request {mutation}");
        assert_eq!(generate(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "existential request {mutation}");
        assert_eq!(caller_e4(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "caller E4 request {mutation}");
        assert_eq!(single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err(), caller_e4(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(check_single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err(), single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(check_single_schema(&source, &typed, symbols, &core, &changed).unwrap_err(), single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(SingleAssociation::from_source(&source, &typed, symbols, &core, &changed).err().unwrap(), check_single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(SingleAssociation::from_source_with_schema(&source, &typed, symbols, &core, &changed).err().unwrap(), check_single_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(single_association.matches_source(&source, &typed, symbols, &core, &changed).unwrap_err(), single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(single_association.obligation_identity(&source, &typed, symbols, &core, &changed).unwrap_err(), single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(canonical_caller_single(&source, &typed, symbols, &core, &changed).unwrap_err(), single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(single_schema_association.matches_source(&source, &typed, symbols, &core, &changed).unwrap_err(), single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(single_schema_association.obligation_identity(&source, &typed, symbols, &core, &changed).unwrap_err(), single_valuedness(&source, &typed, symbols, &core, &changed).unwrap_err());
        assert_eq!(caller_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), caller_e4(&source, &typed, symbols, &core, &changed).unwrap_err(), "caller typing request {mutation}");
        assert_eq!(check_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), caller_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), "caller typing check request {mutation}");
        assert_eq!(check_typing_schema(&source, &typed, symbols, &core, &changed).unwrap_err(), caller_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), "caller typing check request {mutation}");
        assert_eq!(TypingAssociation::from_source(&source, &typed, symbols, &core, &changed).err().unwrap(), check_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), "typing association request {mutation}");
        assert_eq!(TypingAssociation::from_source_with_schema(&source, &typed, symbols, &core, &changed).err().unwrap(), check_typing_schema(&source, &typed, symbols, &core, &changed).unwrap_err(), "typing association request {mutation}");
        for current_policy in [&policy, &denied] {
            assert_eq!(consume_single(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), check_single_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
            assert_eq!(NativeSingle::from_source(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), check_single_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
            assert_eq!(native_single.adopt_original_request(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), check_single_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
            assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), check_single_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
            assert_eq!(consume_typing(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), check_typing_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
            assert_eq!(NativeTyping::from_source(&source, &typed, symbols, &core, &changed, current_policy).err().unwrap(), check_typing_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
            assert_eq!(native_typing.adopt_original_request(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), check_typing_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
            assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &core, &changed, current_policy).unwrap_err(), check_typing_schema(&source, &typed, symbols, &core, &changed).unwrap_err());
        }
        assert_eq!(typing_association.matches_source(&source, &typed, symbols, &core, &changed).unwrap_err(), caller_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), "typing recheck request {mutation}");
        assert_eq!(typing_association.obligation_identity(&source, &typed, symbols, &core, &changed).unwrap_err(), caller_typing(&source, &typed, symbols, &core, &changed).unwrap_err(), "typing recheck request {mutation}");
        assert_eq!(caller_e1(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "caller E1 request {mutation}");
        assert_eq!(inhabit(&source, &typed, symbols, &core, &changed).err().unwrap(), "algorithms.unary_child.invalid_request", "caller E1 check request {mutation}");
        assert_eq!(compose(&source, &typed, symbols, &core, &changed, &retained).err().unwrap(), "algorithms.unary_child.invalid_request", "composition request {mutation}");
        assert_eq!(retain(&source, &typed, symbols, &core, &changed).err().unwrap(), "algorithms.unary_child.invalid_request", "retained request {mutation}");
        assert_eq!(Association::from_source(&source, &typed, symbols, &core, &changed).err().unwrap(), "algorithms.unary_child.invalid_request", "association request {mutation}");
        assert_eq!(CallerAssociation::from_source(&source, &typed, symbols, &core, &changed).err().unwrap(), "algorithms.unary_child.invalid_request", "caller association request {mutation}");
        assert_eq!(InhabitationAssociation::from_source(&source, &typed, symbols, &core, &changed).err().unwrap(), "algorithms.unary_child.invalid_request", "inhabitation association request {mutation}");
        assert_eq!(caller_association.matches_source(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "caller recheck request {mutation}");
        assert_eq!(inhabitation_association.matches_source(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "inhabitation recheck request {mutation}");
        assert_eq!(inhabitation_association.obligation_identity(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "inhabitation recheck request {mutation}");
        assert_eq!(caller_association.obligation_identity(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "caller recheck request {mutation}");
        assert_eq!(consume(&source, &typed, symbols, &core, &changed, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "consumer request {mutation}");
        assert_eq!(consume_caller(&source, &typed, symbols, &core, &changed, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "caller consumer request {mutation}");
        assert_eq!(Native::from_source(&source, &typed, symbols, &core, &changed, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "native request {mutation}");
        assert_eq!(NativeCaller::from_source(&source, &typed, symbols, &core, &changed, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "native request {mutation}");
        assert_eq!(NativeInhabitation::from_source(&source, &typed, symbols, &core, &changed, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "native request {mutation}");
        assert_eq!(native.adopt_original_request(&source, &typed, symbols, &core, &changed, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption request {mutation}");
        assert_eq!(native_caller.adopt_original_request(&source, &typed, symbols, &core, &changed, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption request {mutation}");
        assert_eq!(native_inhabitation.adopt_original_request(&source, &typed, symbols, &core, &changed, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption request {mutation}");
        assert_eq!(native_inhabitation.obligation_identity(&source, &typed, symbols, &core, &changed, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption request {mutation}");
        assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &core, &changed, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption request {mutation}");
        assert_eq!(native.obligation_identity(&source, &typed, symbols, &core, &changed, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption request {mutation}");
        assert_eq!(association.matches_source(&source, &typed, symbols, &core, &changed).unwrap_err(), "algorithms.unary_child.invalid_request", "recheck request {mutation}");
        assert!(kernel(&core, &changed, target, binder, request.actual, &[actual_guard]).is_none(), "Kernel request {mutation}");
        assert!(compose_kernel(&core, &changed, caller_target, &retained, &[actual_guard]).is_none(), "caller Kernel request {mutation}");
        assert!(!e2_kernel(&core, &changed, target.1, caller_target, binder, e2_conclusion, &[actual_guard]), "E2 request {mutation}");
        assert_eq!(e2_schema(&core, &changed, target.1, caller_target, binder, e2_conclusion, &[actual_guard]), None);
        assert!(!typing_kernel(&core, &changed, target.1, caller_target, binder, conclusion, &[actual_guard]), "typing request {mutation}");
        assert!(!single_kernel(&core, &changed, target.1, single_targets, binders, equality, &[actual_guard]), "single request {mutation}");
        assert_eq!(single_schema(&core, &changed, target.1, single_targets, binders, equality, &[actual_guard]), None);
        assert_eq!(typing_schema(&core, &changed, target.1, caller_target, binder, conclusion, &[actual_guard]), None);
        assert_eq!(changed, changed_before);
    }
    assert_eq!(describe(&source, &typed, symbols, &core, &request).unwrap(), genuine);
    assert!(association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert!(caller_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert!(inhabitation_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert_eq!(inhabitation_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_e1_identity);
    for mutation in 0..35 {
        let mut p = CoreIrParts {
            source_id: core.source_id(), module_id: core.module_id().clone(),
            items: core.items().clone(), terms: core.terms().clone(), formulas: core.formulas().clone(),
            definitions: core.definitions().clone(), proofs: core.proofs().clone(), proof_nodes: core.proof_nodes().clone(),
            algorithms: core.algorithms().clone(), algorithm_statements: core.algorithm_statements().clone(),
            generated: core.generated().clone(), obligation_seeds: core.obligation_seeds().clone(),
            source_map: core.source_map().clone(), diagnostics: core.diagnostics().clone(),
        };
        match mutation {
            0 => p.formulas.get_mut(formal_guard).unwrap().kind = F::True,
            1 => {
                let F::TypePred { subject, .. } = &mut p.formulas.get_mut(actual_guard).unwrap().kind else { unreachable!() };
                *subject = formal_return;
            }
            2 => {
                let F::TypePred { ty, .. } = &mut p.formulas.get_mut(formal_guard).unwrap().kind else { unreachable!() };
                *ty = "set".into();
            }
            3 => {
                let T::Apply { args, .. } = &mut p.terms.get_mut(request.application).unwrap().kind else { unreachable!() };
                args[0] = formal_return;
            }
            4 => {
                let T::Apply { functor, .. } = &mut p.terms.get_mut(request.application).unwrap().kind else { unreachable!() };
                *functor = caller.symbol.clone();
            }
            5 => p.algorithm_statements.get_mut(request.statement).unwrap().kind = S::Return(Some(request.actual)),
            6 => {
                p.algorithm_statements.get_mut(request.statement).unwrap().owner = request.callee;
                p.algorithm_statements.get_mut(callee.statements[0]).unwrap().owner = request.caller;
                p.algorithms.get_mut(request.callee).unwrap().statements = caller.statements.clone();
                p.algorithms.get_mut(request.caller).unwrap().statements = callee.statements.clone();
            }
            7 => p.algorithms.get_mut(request.callee).unwrap().params[0].var = caller.params[0].var,
            8 => p.algorithms.get_mut(request.callee).unwrap().params[0].ty_guard = Some(actual_guard),
            9 => p.algorithms.get_mut(request.callee).unwrap().item = caller.item,
            10 => p.algorithms.get_mut(request.callee).unwrap().symbol = caller.symbol.clone(),
            11 => {
                p.terms.get_mut(request.actual).unwrap().source = caller.params[0].source.clone();
                p.source_map.term_sources.insert(request.actual, caller.params[0].source.clone());
            }
            12 => {
                let term = p.terms.get_mut(request.application).unwrap();
                term.source.provenance.clear();
                p.source_map.term_sources.insert(request.application, term.source.clone());
            }
            13 => {
                let item = p.items.get_mut(callee.item).unwrap();
                item.source = caller.source.clone();
                p.source_map.item_sources.insert(callee.item, item.source.clone());
            }
            14 => {
                let term = core.terms().get(request.actual).unwrap().clone();
                let id = p.terms.insert(term.clone());
                p.source_map.term_sources.insert(id, term.source);
            }
            15 => p.algorithms.get_mut(request.callee).unwrap().result.as_mut().unwrap().var = request.formal,
            16 => p.terms.get_mut(formal_return).unwrap().kind = T::Var(request.caller_result),
            17 => p.algorithms.get_mut(request.caller).unwrap().declared_terminating = true,
            18 => {
                let formula = core.formulas().get(formal_guard).unwrap().clone();
                let id = p.formulas.insert(formula.clone());
                p.source_map.formula_sources.insert(id, formula.source);
            }
            19 => p.formulas.get_mut(actual_guard).unwrap().kind = F::True,
            20 => {
                let F::TypePred { ty, .. } = &mut p.formulas.get_mut(actual_guard).unwrap().kind else { unreachable!() };
                *ty = "set".into();
            }
            21 => {
                let F::TypePred { subject, .. } = &mut p.formulas.get_mut(formal_guard).unwrap().kind else { unreachable!() };
                *subject = request.actual;
            }
            22 => p.algorithms.get_mut(request.caller).unwrap().params[0].ty_guard = None,
            23 => p.terms.get_mut(request.actual).unwrap().kind = T::Var(request.formal),
            24 => p.formulas.get_mut(actual_guard).unwrap().kind = F::Equals { left: request.actual, right: formal_return },
            25 => p.formulas.get_mut(callee.result.as_ref().unwrap().ty_guard.unwrap()).unwrap().kind = F::True,
            26 => p.formulas.get_mut(caller.result.as_ref().unwrap().ty_guard.unwrap()).unwrap().kind = F::Equals { left: request.actual, right: request.actual },
            27 => p.algorithms.get_mut(request.caller).unwrap().result.as_mut().unwrap().var = caller.params[0].var,
            28 => p.algorithm_statements.get_mut(callee.statements[0]).unwrap().kind = S::Return(Some(request.actual)),
            29 => p.algorithms.get_mut(request.caller).unwrap().statements.push(request.statement),
            30 | 31 | 33 => {
                let mut term = core.terms().get(request.actual).unwrap().clone();
                term.kind = T::Var(if mutation == 33 { binders[1] } else { binder });
                let id = p.terms.insert(term.clone());
                p.source_map.term_sources.insert(id, term.source);
                if mutation == 31 {
                    p.terms.get_mut(id).unwrap().kind = T::Tuple(vec![id]);
                }
            }
            32 => p.algorithm_statements.get_mut(callee.statements[0]).unwrap().kind = S::If {
                condition: formal_guard, then_body: callee.statements.clone(), else_body: vec![],
            },
            34 => p.algorithm_statements.get_mut(request.statement).unwrap().kind = S::If {
                condition: actual_guard, then_body: caller.statements.clone(), else_body: vec![],
            },
            _ => unreachable!(),
        }
        let changed = CoreIr::try_new(p).unwrap_or_else(|error| panic!("Core {mutation}: {error}"));
        assert_ne!(changed, core, "Core {mutation} must change");
        let changed_before = changed.clone();
        assert_eq!(SingleAssociation::from_source(&source, &typed, symbols, &changed, &request).err().unwrap(), check_single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), "single association Core {mutation}");
        assert_eq!(SingleAssociation::from_source_with_schema(&source, &typed, symbols, &changed, &request).err().unwrap(), check_single_schema(&source, &typed, symbols, &changed, &request).unwrap_err(), "single association Core {mutation}");
        assert_eq!(single_association.matches_source(&source, &typed, symbols, &changed, &request).unwrap_err(), single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), "single recheck Core {mutation}");
        assert_eq!(single_association.obligation_identity(&source, &typed, symbols, &changed, &request).unwrap_err(), single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), "single recheck Core {mutation}");
        assert_eq!(canonical_caller_single(&source, &typed, symbols, &changed, &request).unwrap_err(), single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), "single recheck Core {mutation}");
        assert_eq!(single_schema_association.matches_source(&source, &typed, symbols, &changed, &request).unwrap_err(), single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), "single recheck Core {mutation}");
        assert_eq!(single_schema_association.obligation_identity(&source, &typed, symbols, &changed, &request).unwrap_err(), single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), "single recheck Core {mutation}");
        for current_policy in [&policy, &denied] {
            assert_eq!(consume_single(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), check_single_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
            assert_eq!(NativeSingle::from_source(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), check_single_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
            assert_eq!(native_single.adopt_original_request(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), check_single_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
            assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), check_single_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
        }
        if mutation >= 33 {
            assert!(!single_kernel(&changed, &request, target.1, single_targets, binders, equality, &[actual_guard]), "single Core {mutation}");
            assert_eq!(single_schema(&changed, &request, target.1, single_targets, binders, equality, &[actual_guard]), None);
            assert_eq!(changed, changed_before);
            continue;
        }
        assert_eq!(describe(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "Core {mutation}");
        assert_eq!(canonical_unary_child(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "Core {mutation}");
        assert_eq!(canonical_caller_e4(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "Core {mutation}");
        assert_eq!(canonical_caller_e1(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "Core {mutation}");
        assert_eq!(canonical_caller_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "Core {mutation}");
        assert_eq!(generate(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "existential Core {mutation}");
        assert_eq!(caller_e4(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "caller E4 Core {mutation}");
        assert_eq!(single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), caller_e4(&source, &typed, symbols, &changed, &request).unwrap_err());
        assert_eq!(check_single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err(), single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err());
        assert_eq!(check_single_schema(&source, &typed, symbols, &changed, &request).unwrap_err(), single_valuedness(&source, &typed, symbols, &changed, &request).unwrap_err());
        assert_eq!(caller_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), caller_e4(&source, &typed, symbols, &changed, &request).unwrap_err(), "caller typing Core {mutation}");
        assert_eq!(check_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), caller_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), "caller typing check Core {mutation}");
        assert_eq!(check_typing_schema(&source, &typed, symbols, &changed, &request).unwrap_err(), caller_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), "caller typing check Core {mutation}");
        assert_eq!(TypingAssociation::from_source(&source, &typed, symbols, &changed, &request).err().unwrap(), check_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), "typing association Core {mutation}");
        assert_eq!(TypingAssociation::from_source_with_schema(&source, &typed, symbols, &changed, &request).err().unwrap(), check_typing_schema(&source, &typed, symbols, &changed, &request).unwrap_err(), "typing association Core {mutation}");
        for current_policy in [&policy, &denied] {
            assert_eq!(consume_typing(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), check_typing_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
            assert_eq!(NativeTyping::from_source(&source, &typed, symbols, &changed, &request, current_policy).err().unwrap(), check_typing_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
            assert_eq!(native_typing.adopt_original_request(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), check_typing_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
            assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &changed, &request, current_policy).unwrap_err(), check_typing_schema(&source, &typed, symbols, &changed, &request).unwrap_err());
        }
        assert_eq!(typing_association.matches_source(&source, &typed, symbols, &changed, &request).unwrap_err(), caller_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), "typing recheck Core {mutation}");
        assert_eq!(typing_association.obligation_identity(&source, &typed, symbols, &changed, &request).unwrap_err(), caller_typing(&source, &typed, symbols, &changed, &request).unwrap_err(), "typing recheck Core {mutation}");
        assert_eq!(caller_e1(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "caller E1 Core {mutation}");
        assert_eq!(inhabit(&source, &typed, symbols, &changed, &request).err().unwrap(), "algorithms.unary_child.invalid_request", "caller E1 check Core {mutation}");
        assert_eq!(compose(&source, &typed, symbols, &changed, &request, &retained).err().unwrap(), "algorithms.unary_child.invalid_request", "composition Core {mutation}");
        assert_eq!(retain(&source, &typed, symbols, &changed, &request).err().unwrap(), "algorithms.unary_child.invalid_request", "retained Core {mutation}");
        assert_eq!(Association::from_source(&source, &typed, symbols, &changed, &request).err().unwrap(), "algorithms.unary_child.invalid_request", "association Core {mutation}");
        assert_eq!(CallerAssociation::from_source(&source, &typed, symbols, &changed, &request).err().unwrap(), "algorithms.unary_child.invalid_request", "caller association Core {mutation}");
        assert_eq!(InhabitationAssociation::from_source(&source, &typed, symbols, &changed, &request).err().unwrap(), "algorithms.unary_child.invalid_request", "inhabitation association Core {mutation}");
        assert_eq!(caller_association.matches_source(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "caller recheck Core {mutation}");
        assert_eq!(inhabitation_association.matches_source(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "inhabitation recheck Core {mutation}");
        assert_eq!(inhabitation_association.obligation_identity(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "inhabitation recheck Core {mutation}");
        assert_eq!(caller_association.obligation_identity(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "caller recheck Core {mutation}");
        assert_eq!(consume(&source, &typed, symbols, &changed, &request, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "consumer Core {mutation}");
        assert_eq!(consume_caller(&source, &typed, symbols, &changed, &request, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "caller consumer Core {mutation}");
        assert_eq!(Native::from_source(&source, &typed, symbols, &changed, &request, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "native Core {mutation}");
        assert_eq!(NativeCaller::from_source(&source, &typed, symbols, &changed, &request, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "native Core {mutation}");
        assert_eq!(NativeInhabitation::from_source(&source, &typed, symbols, &changed, &request, &denied).err().unwrap(), "algorithms.unary_child.invalid_request", "native Core {mutation}");
        assert_eq!(native.adopt_original_request(&source, &typed, symbols, &changed, &request, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption Core {mutation}");
        assert_eq!(native_caller.adopt_original_request(&source, &typed, symbols, &changed, &request, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption Core {mutation}");
        assert_eq!(native_inhabitation.adopt_original_request(&source, &typed, symbols, &changed, &request, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption Core {mutation}");
        assert_eq!(native_inhabitation.obligation_identity(&source, &typed, symbols, &changed, &request, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption Core {mutation}");
        assert_eq!(native_caller.obligation_identity(&source, &typed, symbols, &changed, &request, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption Core {mutation}");
        assert_eq!(native.obligation_identity(&source, &typed, symbols, &changed, &request, &denied).unwrap_err(), "algorithms.unary_child.invalid_request", "adoption Core {mutation}");
        assert_eq!(association.matches_source(&source, &typed, symbols, &changed, &request).unwrap_err(), "algorithms.unary_child.invalid_request", "recheck Core {mutation}");
        if matches!(mutation, 0..=8 | 10 | 15..=16 | 19..=26) {
            assert!(kernel(&changed, &request, target, binder, request.actual, &[actual_guard]).is_none(), "Kernel Core {mutation}");
        }
        assert_eq!(e2_kernel(&changed, &request, target.1, caller_target, binder, e2_conclusion, &[actual_guard]), matches!(mutation, 9 | 11..=14 | 17..=18), "E2 Core {mutation}");
        assert_eq!(e2_schema(&changed, &request, target.1, caller_target, binder, e2_conclusion, &[actual_guard]), matches!(mutation, 9 | 11..=14 | 17..=18).then_some(1), "E2 Core {mutation}");
        assert_eq!(typing_kernel(&changed, &request, target.1, caller_target, binder, conclusion, &[actual_guard]), matches!(mutation, 9 | 11..=14 | 17..=18), "typing Core {mutation}");
        assert_eq!(typing_schema(&changed, &request, target.1, caller_target, binder, conclusion, &[actual_guard]), matches!(mutation, 9 | 11..=14 | 17..=18).then_some(1), "typing schema Core {mutation}");
        assert_eq!(single_kernel(&changed, &request, target.1, single_targets, binders, equality, &[actual_guard]), matches!(mutation, 9 | 11..=14 | 17..=18), "single Core {mutation}");
        assert_eq!(single_schema(&changed, &request, target.1, single_targets, binders, equality, &[actual_guard]), matches!(mutation, 9 | 11..=14 | 17..=18).then_some(1), "single Core schema {mutation}");
        if mutation == 30 {
            let mut fresh_target = target;
            fresh_target.4 = equality[1];
            assert!(kernel(&changed, &request, fresh_target, binders[1], request.actual, &[actual_guard]).is_some());
            assert!(!single_kernel(&changed, &request, target.1, [single_targets[1], single_targets[0]], [binders[1], binders[0]], [equality[1], equality[0]], &[actual_guard]), "second binder alone fails freshness");
            assert_eq!(single_schema(&changed, &request, target.1, [single_targets[1], single_targets[0]], [binders[1], binders[0]], [equality[1], equality[0]], &[actual_guard]), None);
        }
        assert_eq!(changed, changed_before);
    }
    assert!(e2_kernel(&core, &request, target.1, caller_target, binder, e2_conclusion, &[actual_guard]));
    assert_eq!(e2_schema(&core, &request, target.1, caller_target, binder, e2_conclusion, &[actual_guard]), Some(1));
    assert!(typing_kernel(&core, &request, target.1, caller_target, binder, conclusion, &[actual_guard]));
    assert!(single_kernel(&core, &request, target.1, single_targets, binders, equality, &[actual_guard]));
    assert_eq!(single_schema(&core, &request, target.1, single_targets, binders, equality, &[actual_guard]), Some(1));
    assert_eq!(typing_schema(&core, &request, target.1, caller_target, binder, conclusion, &[actual_guard]), Some(1));
    assert_eq!(describe(&source, &typed, symbols, &core, &request).unwrap(), genuine);
    assert!(association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert!(caller_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert!(inhabitation_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    assert_eq!(inhabitation_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_e1_identity);
    for (module, edited) in [
        ("foreign", text.to_owned()),
        ("atomic", text.replace("child", "edited")),
        ("atomic", text.replace("let b be object", "let b be set")),
        ("atomic", text.replace("return child(b)", "return child(b,b)")),
        ("atomic", text.replace("return child(b)", "return caller(b)")),
        ("atomic", text.replace("return child(b);", "var c := b; return child(c);")),
    ] {
        let (other_source, nodes, other_collected, _) = source_registration_formula_inputs(&edited, "unary-child", module, 0);
        let other_typed = super::super::source_registration_receiver(&other_source, nodes).unwrap();
        if module == "atomic" && edited.contains("algorithm edited(") {
            let (other_core, other_request) = lower(&check(&other_source, other_collected.env(), &other_typed).unwrap()).unwrap();
            let (other_descriptor, other_child) = retain(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_caller_e4 = caller_e4(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_single = single_valuedness(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_single_association = SingleAssociation::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_single_raw = canonical_caller_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_single_identity = other_single_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_eq!(other_single_identity.1, other_single_raw.3);
            assert_ne!(other_single_identity.0, genuine_single_identity.0);
            let (other_single_schema, other_scalar) = SingleAssociation::from_source_with_schema(
                &other_source, &other_typed, other_collected.env(), &other_core, &other_request,
            ).unwrap();
            assert_eq!((other_single_schema.descriptor().clone(), other_scalar), check_single_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert_eq!(other_scalar, single_association_schema);
            for product in [&other_single_association, &other_single_schema] {
                assert_eq!(product.request(), &other_request);
                assert_eq!(product.descriptor(), &other_single);
                assert!(product.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
                assert!(!product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
                assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
                assert_eq!(product.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap(), other_single_identity);
            }
            for product in [&single_association, &single_schema_association] {
                assert!(!product.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
                assert_eq!(product.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            }
            assert_eq!(check_single_valuedness(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), other_single);
            assert_eq!(check_single_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), (other_single.clone(), 1));
            assert_eq!(other_single.1[0], other_caller_e4.1[0]);
            assert_eq!(single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), caller_e4(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(check_single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(check_single_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(SingleAssociation::from_source(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), check_single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(SingleAssociation::from_source_with_schema(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), check_single_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(single_association.matches_source(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(single_association.obligation_identity(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(canonical_caller_single(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(single_schema_association.matches_source(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(single_schema_association.obligation_identity(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), single_valuedness(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), caller_e4(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(check_single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(check_single_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(SingleAssociation::from_source(&other_source, &other_typed, other_collected.env(), &core, &request).err().unwrap(), check_single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(SingleAssociation::from_source_with_schema(&other_source, &other_typed, other_collected.env(), &core, &request).err().unwrap(), check_single_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(single_association.matches_source(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(single_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(canonical_caller_single(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(single_schema_association.matches_source(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(single_schema_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), single_valuedness(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            let other_typing = caller_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(check_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), other_typing);
            assert_eq!(check_typing_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), (other_typing.clone(), 1));
            assert_eq!(other_typing.0, other_caller_e4.0);
            assert_eq!(other_typing.1[0], other_caller_e4.1[0]);
            let (other_typing_association, current_schema) = TypingAssociation::from_source_with_schema(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(current_schema, association_schema);
            assert_eq!(other_typing_association.request(), &other_request);
            assert_eq!(other_typing_association.descriptor(), &other_typing);
            assert!(other_typing_association.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!typing_association.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!other_typing_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
            let other_typing_raw = canonical_caller_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_typing_identity = other_typing_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_eq!(other_typing_identity.1, other_typing_raw.3);
            let (other_consumed_single, other_single_fingerprint) = consume_single(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(other_single_fingerprint, policy.policy_fingerprint());
            assert_eq!(other_consumed_single.request(), &other_request);
            assert_eq!(other_consumed_single.descriptor(), &single_valuedness(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(other_consumed_single.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!consumed_single.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            let (other_consumed, other_fingerprint) = consume_typing(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(other_fingerprint, policy.policy_fingerprint());
            assert_eq!(other_consumed.request(), &other_request);
            assert_eq!(other_consumed.descriptor(), &other_typing);
            assert!(other_consumed.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert_eq!(other_consumed.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap(), other_typing_identity);
            assert!(!consumed_typing.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert_ne!(other_typing_identity.0, genuine_typing_identity.0);
            assert_eq!(typing_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            assert_eq!(other_typing_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
            assert_eq!(caller_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), caller_e4(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(check_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), caller_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(check_typing_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), caller_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(caller_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), caller_e4(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(check_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), caller_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(check_typing_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), caller_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(TypingAssociation::from_source(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), check_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(TypingAssociation::from_source_with_schema(&source, &typed, symbols, &other_core, &other_request).err().unwrap(), check_typing_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            for current_policy in [&policy, &denied] {
                assert_eq!(consume_single(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), check_single_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
                assert_eq!(NativeSingle::from_source(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), check_single_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
                assert_eq!(native_single.adopt_original_request(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), check_single_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
                assert_eq!(native_single.obligation_identity(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), check_single_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
                assert_eq!(consume_typing(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), check_typing_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
                assert_eq!(NativeTyping::from_source(&source, &typed, symbols, &other_core, &other_request, current_policy).err().unwrap(), check_typing_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
                assert_eq!(native_typing.adopt_original_request(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), check_typing_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
                assert_eq!(native_typing.obligation_identity(&source, &typed, symbols, &other_core, &other_request, current_policy).unwrap_err(), check_typing_schema(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            }
            assert_eq!(typing_association.matches_source(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), caller_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(typing_association.obligation_identity(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), caller_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(canonical_caller_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err(), caller_typing(&source, &typed, symbols, &other_core, &other_request).unwrap_err());
            assert_eq!(TypingAssociation::from_source(&other_source, &other_typed, other_collected.env(), &core, &request).err().unwrap(), check_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(TypingAssociation::from_source_with_schema(&other_source, &other_typed, other_collected.env(), &core, &request).err().unwrap(), check_typing_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            for current_policy in [&policy, &denied] {
                assert_eq!(consume_single(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).err().unwrap(), check_single_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
                assert_eq!(NativeSingle::from_source(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).err().unwrap(), check_single_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
                assert_eq!(native_single.adopt_original_request(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).unwrap_err(), check_single_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
                assert_eq!(native_single.obligation_identity(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).unwrap_err(), check_single_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
                assert_eq!(consume_typing(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).err().unwrap(), check_typing_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
                assert_eq!(NativeTyping::from_source(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).err().unwrap(), check_typing_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
                assert_eq!(native_typing.adopt_original_request(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).unwrap_err(), check_typing_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
                assert_eq!(native_typing.obligation_identity(&other_source, &other_typed, other_collected.env(), &core, &request, current_policy).unwrap_err(), check_typing_schema(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            }
            assert_eq!(other_typing_association.matches_source(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), caller_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(other_typing_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), caller_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            assert_eq!(canonical_caller_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err(), caller_typing(&other_source, &other_typed, other_collected.env(), &core, &request).unwrap_err());
            let other_caller_e1 = caller_e1(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let mut expected_caller_e1 = other_descriptor.clone();
            let mizar_vc::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns { result, .. } = other_descriptor.1[0].shape else {
                panic!("edited child return relation")
            };
            expected_caller_e1.1[0].shape = mizar_vc::vc_ir::VcGeneratedFormulaShape::ProgramTypePredicate { subject: result, ty: "object".into() };
            assert_eq!(other_caller_e1, expected_caller_e1);
            let (other_checked_e1, other_inhabited) = inhabit(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(other_checked_e1, other_caller_e1);
            assert!(std::ptr::eq(other_inhabited.core(), &other_core));
            assert_eq!(other_inhabited.binder(), result.var);
            assert_eq!(other_inhabited.context(), [other_core.algorithms().get(other_request.caller).unwrap().params[0].ty_guard.unwrap()]);
            assert_eq!(other_inhabited.checker_schema_version(), 1);
            let other_native_single = NativeSingle::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert!(other_native_single.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert_eq!(other_native_single.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), other_single_identity);
            let other_native_typing = NativeTyping::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert!(other_native_typing.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert_eq!(other_native_typing.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), other_typing_identity);
            let other_native_inhabitation = NativeInhabitation::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert!(other_native_inhabitation.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            for current_policy in [&policy, &denied] {
                assert!(!native_typing.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert!(!native_single.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert_eq!(native_single.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert_eq!(native_typing.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert!(!other_native_typing.adopt_original_request(&source, &typed, symbols, &core, &request, current_policy).unwrap());
                assert!(!other_native_single.adopt_original_request(&source, &typed, symbols, &core, &request, current_policy).unwrap());
                assert_eq!(other_native_single.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
                assert_eq!(other_native_typing.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
                assert!(!native_inhabitation.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap());
                assert!(!other_native_inhabitation.adopt_original_request(&source, &typed, symbols, &core, &request, current_policy).unwrap());
                assert_eq!(native_inhabitation.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert_eq!(other_native_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
            }
            let other_inhabitation = InhabitationAssociation::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_e1_raw = canonical_caller_e1(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            let other_e1_identity = other_inhabitation.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_eq!(other_native_inhabitation.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), other_e1_identity);
            assert_eq!(other_e1_identity.1, other_e1_raw.3);
            assert_ne!(other_e1_identity.0, genuine_e1_identity.0);
            assert_eq!(inhabitation_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            assert_eq!(other_inhabitation.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
            assert!(other_inhabitation.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!inhabitation_association.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!other_inhabitation.matches_source(&source, &typed, symbols, &core, &request).unwrap());
            assert_eq!(other_inhabitation.request(), &other_request);
            assert_eq!(other_inhabitation.descriptor(), &other_caller_e1);
            assert!(std::ptr::eq(other_inhabitation.result().core(), &other_core));
            assert_eq!(other_inhabitation.result().binder(), other_inhabited.binder());
            assert_eq!(other_inhabitation.result().context(), other_inhabited.context());
            assert_eq!(other_inhabitation.result().checker_schema_version(), other_inhabited.checker_schema_version());
            assert_eq!(other_caller_e4.0, other_descriptor.0);
            let mizar_vc::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns { algorithm, flow, statement, .. } = other_caller_e4.1[0].shape else {
                panic!("edited caller return relation")
            };
            assert_eq!((algorithm, flow, statement), (other_request.caller,
                mizar_core::control_flow::build_control_flow_ir(&other_core).flow_map[&other_request.caller], other_request.statement));
            assert_eq!(other_caller_e4.1[1], other_descriptor.1[1]);
            assert_eq!(compose(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &other_child).unwrap().0, other_caller_e4);
            assert_eq!(compose(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &retained).err().unwrap(), "algorithms.unary_child.invalid_caller_e4_request");
            assert_eq!(compose(&source, &typed, symbols, &core, &request, &other_child).err().unwrap(), "algorithms.unary_child.invalid_caller_e4_request");
            let (other_caller_association, other_caller_fingerprint) = consume_caller(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(other_caller_fingerprint, policy.policy_fingerprint());
            assert!(!consumed_caller.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            let other_caller_identity = other_caller_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap().unwrap();
            assert_ne!(other_caller_identity.0, genuine_caller_identity.0);
            assert_eq!(caller_association.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap(), None);
            assert_eq!(other_caller_association.obligation_identity(&source, &typed, symbols, &core, &request).unwrap(), None);
            assert_eq!(other_caller_association.request(), &other_request);
            assert_eq!(other_caller_association.descriptor(), &other_caller_e4);
            assert!(std::ptr::eq(other_caller_association.result().core(), &other_core));
            assert!(other_caller_association.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!caller_association.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!other_caller_association.matches_source(&source, &typed, symbols, &core, &request).unwrap());
            let other_association = Association::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap();
            assert_eq!(other_association.descriptor(), &other_descriptor);
            assert!(other_association.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!association.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            let (other_consumed, other_fingerprint) = consume(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert_eq!(other_fingerprint, policy.policy_fingerprint());
            assert_eq!(other_consumed.request(), &other_request);
            assert_eq!(other_consumed.descriptor(), &other_descriptor);
            assert!(std::ptr::eq(other_consumed.result().core(), &other_core));
            assert!(other_consumed.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            assert!(!other_consumed.matches_source(&source, &typed, symbols, &core, &request).unwrap());
            assert!(!consumed.matches_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request).unwrap());
            let other_native_caller = NativeCaller::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert!(other_native_caller.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert_eq!(other_native_caller.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap(), other_caller_identity);
            for current_policy in [&policy, &denied] {
                assert_eq!(native_caller.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, current_policy).unwrap(), None);
                assert_eq!(other_native_caller.obligation_identity(&source, &typed, symbols, &core, &request, current_policy).unwrap(), None);
            }
            assert!(!native_caller.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &denied).unwrap());
            assert!(!other_native_caller.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap());
            let other_native = Native::from_source(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap();
            assert!(other_native.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap());
            assert!(!native.adopt_original_request(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &denied).unwrap());
            assert!(!other_native.adopt_original_request(&source, &typed, symbols, &core, &request, &denied).unwrap());
            let other_identity = other_native.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &policy).unwrap().unwrap();
            assert_ne!(other_identity.0, genuine_identity.0);
            assert_eq!(native.obligation_identity(&other_source, &other_typed, other_collected.env(), &other_core, &other_request, &denied).unwrap(), None);
            assert_eq!(other_native.obligation_identity(&source, &typed, symbols, &core, &request, &denied).unwrap(), None);
        }
        for (s, t, e) in [
            (&other_source, &typed, symbols),
            (&source, &typed, other_collected.env()),
            (&source, &other_typed, symbols),
            (&other_source, &other_typed, other_collected.env()),
        ] {
            let expected = check(s, e, t).and_then(|checked| lower(&checked));
            let error = describe(s, t, e, &core, &request).unwrap_err();
            assert_eq!(error, expected.err().unwrap_or_else(|| "algorithms.unary_child.invalid_request".into()));
            assert_eq!(canonical_unary_child(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(canonical_caller_e4(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(canonical_caller_e1(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(canonical_caller_typing(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(generate(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(caller_e4(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(single_valuedness(s, t, e, &core, &request).unwrap_err(), caller_e4(s, t, e, &core, &request).unwrap_err());
            assert_eq!(check_single_valuedness(s, t, e, &core, &request).unwrap_err(), single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(check_single_schema(s, t, e, &core, &request).unwrap_err(), single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(SingleAssociation::from_source(s, t, e, &core, &request).err().unwrap(), check_single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(SingleAssociation::from_source_with_schema(s, t, e, &core, &request).err().unwrap(), check_single_schema(s, t, e, &core, &request).unwrap_err());
            assert_eq!(single_association.matches_source(s, t, e, &core, &request).unwrap_err(), single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(single_association.obligation_identity(s, t, e, &core, &request).unwrap_err(), single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(canonical_caller_single(s, t, e, &core, &request).unwrap_err(), single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(single_schema_association.matches_source(s, t, e, &core, &request).unwrap_err(), single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(single_schema_association.obligation_identity(s, t, e, &core, &request).unwrap_err(), single_valuedness(s, t, e, &core, &request).unwrap_err());
            assert_eq!(caller_typing(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(check_typing(s, t, e, &core, &request).unwrap_err(), caller_typing(s, t, e, &core, &request).unwrap_err());
            assert_eq!(check_typing_schema(s, t, e, &core, &request).unwrap_err(), caller_typing(s, t, e, &core, &request).unwrap_err());
            assert_eq!(TypingAssociation::from_source(s, t, e, &core, &request).err().unwrap(), check_typing(s, t, e, &core, &request).unwrap_err());
            assert_eq!(TypingAssociation::from_source_with_schema(s, t, e, &core, &request).err().unwrap(), check_typing_schema(s, t, e, &core, &request).unwrap_err());
            for current_policy in [&policy, &denied] {
                assert_eq!(consume_single(s, t, e, &core, &request, current_policy).err().unwrap(), check_single_schema(s, t, e, &core, &request).unwrap_err());
                assert_eq!(NativeSingle::from_source(s, t, e, &core, &request, current_policy).err().unwrap(), check_single_schema(s, t, e, &core, &request).unwrap_err());
                assert_eq!(native_single.adopt_original_request(s, t, e, &core, &request, current_policy).unwrap_err(), check_single_schema(s, t, e, &core, &request).unwrap_err());
                assert_eq!(native_single.obligation_identity(s, t, e, &core, &request, current_policy).unwrap_err(), check_single_schema(s, t, e, &core, &request).unwrap_err());
                assert_eq!(consume_typing(s, t, e, &core, &request, current_policy).err().unwrap(), check_typing_schema(s, t, e, &core, &request).unwrap_err());
                assert_eq!(NativeTyping::from_source(s, t, e, &core, &request, current_policy).err().unwrap(), check_typing_schema(s, t, e, &core, &request).unwrap_err());
                assert_eq!(native_typing.adopt_original_request(s, t, e, &core, &request, current_policy).unwrap_err(), check_typing_schema(s, t, e, &core, &request).unwrap_err());
                assert_eq!(native_typing.obligation_identity(s, t, e, &core, &request, current_policy).unwrap_err(), check_typing_schema(s, t, e, &core, &request).unwrap_err());
            }
            assert_eq!(typing_association.matches_source(s, t, e, &core, &request).unwrap_err(), caller_typing(s, t, e, &core, &request).unwrap_err());
            assert_eq!(typing_association.obligation_identity(s, t, e, &core, &request).unwrap_err(), caller_typing(s, t, e, &core, &request).unwrap_err());
            assert_eq!(caller_e1(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(inhabit(s, t, e, &core, &request).err().unwrap(), error);
            assert_eq!(compose(s, t, e, &core, &request, &cloned_child).err().unwrap(), error);
            assert_eq!(retain(s, t, e, &core, &request).err().unwrap(), error);
            assert_eq!(Association::from_source(s, t, e, &core, &request).err().unwrap(), error);
            assert_eq!(CallerAssociation::from_source(s, t, e, &core, &request).err().unwrap(), error);
            assert_eq!(InhabitationAssociation::from_source(s, t, e, &core, &request).err().unwrap(), error);
            assert_eq!(caller_association.matches_source(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(inhabitation_association.matches_source(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(inhabitation_association.obligation_identity(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(caller_association.obligation_identity(s, t, e, &core, &request).unwrap_err(), error);
            assert_eq!(consume(s, t, e, &core, &request, &denied).err().unwrap(), error);
            assert_eq!(consume_caller(s, t, e, &core, &request, &denied).err().unwrap(), error);
            assert_eq!(Native::from_source(s, t, e, &core, &request, &denied).err().unwrap(), error);
            assert_eq!(NativeCaller::from_source(s, t, e, &core, &request, &denied).err().unwrap(), error);
            assert_eq!(NativeInhabitation::from_source(s, t, e, &core, &request, &denied).err().unwrap(), error);
            assert_eq!(native.adopt_original_request(s, t, e, &core, &request, &denied).unwrap_err(), error);
            assert_eq!(native_caller.adopt_original_request(s, t, e, &core, &request, &denied).unwrap_err(), error);
            assert_eq!(native_inhabitation.adopt_original_request(s, t, e, &core, &request, &denied).unwrap_err(), error);
            assert_eq!(native_inhabitation.obligation_identity(s, t, e, &core, &request, &denied).unwrap_err(), error);
            assert_eq!(native_caller.obligation_identity(s, t, e, &core, &request, &denied).unwrap_err(), error);
            assert_eq!(native.obligation_identity(s, t, e, &core, &request, &denied).unwrap_err(), error);
            assert_eq!(association.matches_source(s, t, e, &core, &request).unwrap_err(), error);
        }
    }
    let mut nodes: Vec<_> = typed.nodes().iter().map(|(_, node)| node.clone()).collect();
    nodes[checked.application().index()].kind = TypedNodeKind::new("ForgedApplication");
    let mut forged = TypedAst::try_new(TypedAstParts {
        source_id: typed.source_id(), module_id: typed.module_id().clone(), resolved_root: typed.resolved_root(),
        source_context: None, source_type: None, source_attribute: None,
        nodes: TypedArena::try_new(typed.nodes().root(), nodes).unwrap(),
        contexts: Default::default(), types: Default::default(), facts: Default::default(),
        coercions: Default::default(), initial_obligations: Default::default(), diagnostics: Default::default(),
    }).unwrap();
    let _ = forged.install_source_nodes(&source);
    assert_eq!(describe(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(canonical_unary_child(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(canonical_caller_e4(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(canonical_caller_e1(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(canonical_caller_typing(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(generate(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(caller_e4(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err(), caller_e4(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(check_single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err(), single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(check_single_schema(&source, &forged, symbols, &core, &request).unwrap_err(), single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(SingleAssociation::from_source(&source, &forged, symbols, &core, &request).err().unwrap(), check_single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(SingleAssociation::from_source_with_schema(&source, &forged, symbols, &core, &request).err().unwrap(), check_single_schema(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(single_association.matches_source(&source, &forged, symbols, &core, &request).unwrap_err(), single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(single_association.obligation_identity(&source, &forged, symbols, &core, &request).unwrap_err(), single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(canonical_caller_single(&source, &forged, symbols, &core, &request).unwrap_err(), single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(single_schema_association.matches_source(&source, &forged, symbols, &core, &request).unwrap_err(), single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(single_schema_association.obligation_identity(&source, &forged, symbols, &core, &request).unwrap_err(), single_valuedness(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(caller_typing(&source, &forged, symbols, &core, &request).unwrap_err(), caller_e4(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(check_typing(&source, &forged, symbols, &core, &request).unwrap_err(), caller_typing(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(check_typing_schema(&source, &forged, symbols, &core, &request).unwrap_err(), caller_typing(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(TypingAssociation::from_source(&source, &forged, symbols, &core, &request).err().unwrap(), check_typing(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(TypingAssociation::from_source_with_schema(&source, &forged, symbols, &core, &request).err().unwrap(), check_typing_schema(&source, &forged, symbols, &core, &request).unwrap_err());
    for current_policy in [&policy, &denied] {
        assert_eq!(consume_single(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), check_single_schema(&source, &forged, symbols, &core, &request).unwrap_err());
        assert_eq!(NativeSingle::from_source(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), check_single_schema(&source, &forged, symbols, &core, &request).unwrap_err());
        assert_eq!(native_single.adopt_original_request(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), check_single_schema(&source, &forged, symbols, &core, &request).unwrap_err());
        assert_eq!(native_single.obligation_identity(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), check_single_schema(&source, &forged, symbols, &core, &request).unwrap_err());
        assert_eq!(consume_typing(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), check_typing_schema(&source, &forged, symbols, &core, &request).unwrap_err());
        assert_eq!(NativeTyping::from_source(&source, &forged, symbols, &core, &request, current_policy).err().unwrap(), check_typing_schema(&source, &forged, symbols, &core, &request).unwrap_err());
        assert_eq!(native_typing.adopt_original_request(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), check_typing_schema(&source, &forged, symbols, &core, &request).unwrap_err());
        assert_eq!(native_typing.obligation_identity(&source, &forged, symbols, &core, &request, current_policy).unwrap_err(), check_typing_schema(&source, &forged, symbols, &core, &request).unwrap_err());
    }
    assert_eq!(typing_association.matches_source(&source, &forged, symbols, &core, &request).unwrap_err(), caller_typing(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(typing_association.obligation_identity(&source, &forged, symbols, &core, &request).unwrap_err(), caller_typing(&source, &forged, symbols, &core, &request).unwrap_err());
    assert_eq!(caller_e1(&source, &forged, symbols, &core, &request).unwrap_err(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(inhabit(&source, &forged, symbols, &core, &request).err().unwrap(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(compose(&source, &forged, symbols, &core, &request, &cloned_child).err().unwrap(), check(&source, symbols, &forged).unwrap_err());
    assert_eq!(retain(&source, &forged, symbols, &core, &request).err().unwrap(), check(&source, symbols, &forged).unwrap_err());
    let error = check(&source, symbols, &forged).unwrap_err();
    assert_eq!(Association::from_source(&source, &forged, symbols, &core, &request).err().unwrap(), error);
    assert_eq!(CallerAssociation::from_source(&source, &forged, symbols, &core, &request).err().unwrap(), error);
    assert_eq!(InhabitationAssociation::from_source(&source, &forged, symbols, &core, &request).err().unwrap(), error);
    assert_eq!(caller_association.matches_source(&source, &forged, symbols, &core, &request).unwrap_err(), error);
    assert_eq!(inhabitation_association.matches_source(&source, &forged, symbols, &core, &request).unwrap_err(), error);
    assert_eq!(inhabitation_association.obligation_identity(&source, &forged, symbols, &core, &request).unwrap_err(), error);
    assert_eq!(caller_association.obligation_identity(&source, &forged, symbols, &core, &request).unwrap_err(), error);
    assert_eq!(consume(&source, &forged, symbols, &core, &request, &denied).err().unwrap(), error);
    assert_eq!(consume_caller(&source, &forged, symbols, &core, &request, &denied).err().unwrap(), error);
    assert_eq!(Native::from_source(&source, &forged, symbols, &core, &request, &denied).err().unwrap(), error);
    assert_eq!(NativeCaller::from_source(&source, &forged, symbols, &core, &request, &denied).err().unwrap(), error);
    assert_eq!(NativeInhabitation::from_source(&source, &forged, symbols, &core, &request, &denied).err().unwrap(), error);
    assert_eq!(native.adopt_original_request(&source, &forged, symbols, &core, &request, &denied).unwrap_err(), error);
    assert_eq!(native_caller.adopt_original_request(&source, &forged, symbols, &core, &request, &denied).unwrap_err(), error);
    assert_eq!(native_inhabitation.adopt_original_request(&source, &forged, symbols, &core, &request, &denied).unwrap_err(), error);
    assert_eq!(native_inhabitation.obligation_identity(&source, &forged, symbols, &core, &request, &denied).unwrap_err(), error);
    assert_eq!(native_caller.obligation_identity(&source, &forged, symbols, &core, &request, &denied).unwrap_err(), error);
    assert_eq!(native.obligation_identity(&source, &forged, symbols, &core, &request, &denied).unwrap_err(), error);
    assert_eq!(association.matches_source(&source, &forged, symbols, &core, &request).unwrap_err(), error);
    let mut mismatched = request.clone();
    mismatched.caller = request.callee;
    assert_eq!(caller_e4(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), caller_e4(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(check_single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(check_single_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(SingleAssociation::from_source(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), check_single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(SingleAssociation::from_source_with_schema(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), check_single_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(single_association.matches_source(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(single_association.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(canonical_caller_single(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(single_schema_association.matches_source(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(single_schema_association.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), single_valuedness(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(caller_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(check_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), caller_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(check_typing_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), caller_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(TypingAssociation::from_source(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), check_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(TypingAssociation::from_source_with_schema(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), check_typing_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    for current_policy in [&policy, &denied] {
        assert_eq!(consume_single(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).err().unwrap(), check_single_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
        assert_eq!(NativeSingle::from_source(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).err().unwrap(), check_single_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
        assert_eq!(native_single.adopt_original_request(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).unwrap_err(), check_single_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
        assert_eq!(native_single.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).unwrap_err(), check_single_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
        assert_eq!(consume_typing(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).err().unwrap(), check_typing_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
        assert_eq!(NativeTyping::from_source(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).err().unwrap(), check_typing_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
        assert_eq!(native_typing.adopt_original_request(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).unwrap_err(), check_typing_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
        assert_eq!(native_typing.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched, current_policy).unwrap_err(), check_typing_schema(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    }
    assert_eq!(typing_association.matches_source(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), caller_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(typing_association.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), caller_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err());
    assert_eq!(caller_e1(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(inhabit(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), error);
    assert_eq!(compose(&source, &forged, symbols, &cloned_core, &mismatched, &retained).err().unwrap(), error);
    assert_eq!(retain(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), error);
    assert_eq!(Association::from_source(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), error);
    assert_eq!(CallerAssociation::from_source(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), error);
    assert_eq!(InhabitationAssociation::from_source(&source, &forged, symbols, &cloned_core, &mismatched).err().unwrap(), error);
    assert_eq!(caller_association.matches_source(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(inhabitation_association.matches_source(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(inhabitation_association.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(caller_association.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(consume(&source, &forged, symbols, &cloned_core, &mismatched, &denied).err().unwrap(), error);
    assert_eq!(consume_caller(&source, &forged, symbols, &cloned_core, &mismatched, &denied).err().unwrap(), error);
    assert_eq!(Native::from_source(&source, &forged, symbols, &cloned_core, &mismatched, &denied).err().unwrap(), error);
    assert_eq!(NativeCaller::from_source(&source, &forged, symbols, &cloned_core, &mismatched, &denied).err().unwrap(), error);
    assert_eq!(NativeInhabitation::from_source(&source, &forged, symbols, &cloned_core, &mismatched, &denied).err().unwrap(), error);
    assert_eq!(native.adopt_original_request(&source, &forged, symbols, &cloned_core, &mismatched, &denied).unwrap_err(), error);
    assert_eq!(native_caller.adopt_original_request(&source, &forged, symbols, &cloned_core, &mismatched, &denied).unwrap_err(), error);
    assert_eq!(native_inhabitation.adopt_original_request(&source, &forged, symbols, &cloned_core, &mismatched, &denied).unwrap_err(), error);
    assert_eq!(native_inhabitation.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched, &denied).unwrap_err(), error);
    assert_eq!(native_caller.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched, &denied).unwrap_err(), error);
    assert_eq!(native.obligation_identity(&source, &forged, symbols, &cloned_core, &mismatched, &denied).unwrap_err(), error);
    assert_eq!(canonical_unary_child(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(canonical_caller_e4(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(canonical_caller_e1(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(canonical_caller_typing(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    assert_eq!(association.matches_source(&source, &forged, symbols, &cloned_core, &mismatched).unwrap_err(), error);
    let (fresh, fresh_fingerprint) = consume(&source, &typed, symbols, &core, &request, &policy).unwrap();
    let fresh_native_single = NativeSingle::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    for product in [&native_single, &fresh_native_single] {
        assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_single_identity);
    }
    let fresh_native_typing = NativeTyping::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    for product in [&native_typing, &fresh_native_typing] {
        assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_typing_identity);
    }
    let fresh_native_inhabitation = NativeInhabitation::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    for product in [&native_inhabitation, &fresh_native_inhabitation] {
        assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_e1_identity);
    }
    let fresh_native_caller = NativeCaller::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    for product in [&native_caller, &fresh_native_caller] {
        assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_caller_identity);
    }
    let fresh_native = Native::from_source(&source, &typed, symbols, &core, &request, &policy).unwrap();
    for product in [&native, &fresh_native] {
        assert!(product.adopt_original_request(&source, &typed, symbols, &core, &request, &policy).unwrap());
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request, &policy).unwrap().unwrap(), genuine_identity);
    }
    assert_eq!(fresh_fingerprint, fingerprint);
    assert_eq!(fingerprint, policy.policy_fingerprint());
    for product in [&association, &consumed, &fresh] {
        assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(product.request(), &request);
        assert_eq!(product.descriptor(), &genuine_existential);
        assert!(std::ptr::eq(product.result().core(), &core));
        assert_eq!(product.result().target(), retained.target());
        assert_eq!(product.result().witness(), retained.witness());
        assert_eq!(product.result().context(), retained.context());
        assert_eq!(product.result().checker_schema_version(), retained.checker_schema_version());
    }
    assert_eq!(describe(&source, &typed, symbols, &core, &request).unwrap(), genuine);
    assert_eq!(generate(&source, &typed, symbols, &core, &request).unwrap(), genuine_existential);
    assert_eq!(caller_e4(&source, &typed, symbols, &core, &request).unwrap(), genuine_caller_e4);
    assert_eq!(single_valuedness(&source, &typed, symbols, &core, &request).unwrap(), genuine_single);
    let recovered_single = SingleAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
    let (recovered_single_schema, recovered_scalar) = SingleAssociation::from_source_with_schema(
        &source, &typed, symbols, &core, &request,
    ).unwrap();
    assert_eq!(recovered_scalar, single_association_schema);
    assert_eq!(canonical_caller_single(&source, &typed, symbols, &core, &request).unwrap(), genuine_single_raw);
    let (recovered_consumed_single, recovered_single_fingerprint) = consume_single(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(recovered_single_fingerprint, policy.policy_fingerprint());
    assert_eq!(single_fingerprint, policy.policy_fingerprint());
    for product in [&single_association, &single_schema_association, &consumed_single, &recovered_single, &recovered_single_schema, &recovered_consumed_single] {
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_single_identity);
        assert_eq!(product.request(), &request);
        assert_eq!(product.descriptor(), &genuine_single);
        assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
    }
    assert_eq!(check_single_valuedness(&source, &typed, symbols, &core, &request).unwrap(), genuine_single);
    assert_eq!(check_single_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine_single.clone(), 1));
    assert_eq!(caller_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing);
    assert_eq!(check_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing);
    assert_eq!(check_typing_schema(&source, &typed, symbols, &core, &request).unwrap(), (genuine_typing.clone(), 1));
    let (fresh_typing, current_schema) = TypingAssociation::from_source_with_schema(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(current_schema, association_schema);
    assert_eq!(canonical_caller_typing(&source, &typed, symbols, &core, &request).unwrap(), genuine_typing_raw);
    let (recovered_typing, recovered_fingerprint) = consume_typing(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(recovered_fingerprint, policy.policy_fingerprint());
    assert_eq!(typing_fingerprint, policy.policy_fingerprint());
    for product in [&typing_association, &fresh_typing, &consumed_typing, &recovered_typing] {
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_typing_identity);
        assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(product.request(), &request);
        assert_eq!(product.descriptor(), &genuine_typing);
    }
    assert_eq!(caller_e1(&source, &typed, symbols, &core, &request).unwrap(), genuine_caller_e1);
    let (recovered_e1, recovered_inhabited) = inhabit(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(recovered_e1, genuine_caller_e1);
    assert!(std::ptr::eq(recovered_inhabited.core(), &core));
    assert_eq!(recovered_inhabited.binder(), binder);
    assert_eq!(recovered_inhabited.context(), [actual_guard]);
    assert_eq!(recovered_inhabited.checker_schema_version(), 1);
    let fresh_inhabitation = InhabitationAssociation::from_source(&source, &typed, symbols, &core, &request).unwrap();
    assert_eq!(canonical_caller_e1(&source, &typed, symbols, &core, &request).unwrap(), genuine_e1_raw);
    for product in [&inhabitation_association, &fresh_inhabitation] {
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_e1_identity);
        assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(product.request(), &request);
        assert_eq!(product.descriptor(), &genuine_caller_e1);
        assert!(std::ptr::eq(product.result().core(), &core));
        assert_eq!(product.result().binder(), recovered_inhabited.binder());
        assert_eq!(product.result().context(), recovered_inhabited.context());
        assert_eq!(product.result().checker_schema_version(), recovered_inhabited.checker_schema_version());
    }
    assert_eq!(retain(&source, &typed, symbols, &core, &request).unwrap().0, genuine_existential);
    let (recovered_descriptor, recovered) = compose(&source, &typed, symbols, &core, &request, &retained).unwrap();
    assert_eq!(recovered_descriptor, genuine_caller_e4);
    assert_eq!(recovered.target(), composed.target());
    assert_eq!(recovered.witness(), retained.witness());
    assert_eq!(recovered.context(), retained.context());
    assert_eq!(recovered.checker_schema_version(), retained.checker_schema_version());
    let (fresh_caller_association, fresh_caller_fingerprint) = consume_caller(&source, &typed, symbols, &core, &request, &policy).unwrap();
    assert_eq!(fresh_caller_fingerprint, caller_fingerprint);
    assert_eq!(caller_fingerprint, policy.policy_fingerprint());
    assert_eq!(canonical_caller_e4(&source, &typed, symbols, &core, &request).unwrap(), genuine_caller_raw);
    for product in [&caller_association, &consumed_caller, &fresh_caller_association] {
        assert_eq!(product.obligation_identity(&source, &typed, symbols, &core, &request).unwrap().unwrap(), genuine_caller_identity);
        assert!(product.matches_source(&source, &typed, symbols, &core, &request).unwrap());
        assert_eq!(product.request(), &request);
        assert_eq!(product.descriptor(), &genuine_caller_e4);
        assert!(std::ptr::eq(product.result().core(), &core));
        assert_eq!(product.result().target(), composed.target());
        assert_eq!(product.result().witness(), composed.witness());
        assert_eq!(product.result().context(), composed.context());
        assert_eq!(product.result().checker_schema_version(), composed.checker_schema_version());
    }
    assert_eq!((policy, denied), policies_before);
    assert_eq!((source, typed, symbols.clone(), core, request), before);
}

#[test]
fn unary_child_request_keeps_old_lowering_and_direct_return_vc_boundaries() {
    use mizar_proof::status::NativeUnaryCallerE1Inhabitation as NativeE1;
    use mizar_proof::status::{SourceUnaryCallerE1InhabitationAssociation as E1Association, SourceUnaryCallerE2Association as E2Association,
        NativeUnaryCallerE4Existential as NativeE4};
    use mizar_proof::policy::VerifierPolicy as Policy;
    use mizar_proof::status::SourceUnaryCallerE1TypingAssociation as TypingAssociation;
    use mizar_checker::type_checker::{
        check_source_algorithm_types, check_source_unary_child_call,
    };
    use mizar_core::elaborator::{lower_source_algorithms, lower_source_unary_child_call};
    use mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_inhabitation_result as check_e1;
    use mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e1_typing_request as generate_typing;
    use mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request as generate_single;
    use mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_single_valuedness_request as check_single;
    use mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema as check_ensures_single_schema;
    use mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_typing_request as check_typing;
    use mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema as check_typing_schema;
    let text = "definition let a be object; terminating algorithm child(a) -> object do return a; end; end; definition let b be object; terminating algorithm caller(b) -> object do return child(b); end; end;";
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(text, "unary-child", "boundaries", 0);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let checked = check_source_unary_child_call(&source, collected.env(), &typed).unwrap();
    let (core, request) = lower_source_unary_child_call(&checked).unwrap();
    assert_eq!(mizar_proof::status::SourceUnaryCallerE4Association::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(check_e1(&source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(generate_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(generate_single(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(check_ensures_single_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(check_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(check_typing_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(E1Association::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(TypingAssociation::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(SingleAssociation::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(
        &source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(
        &source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_ensures_e4_result(
        &source, &typed, collected.env(), &core, &request).err().unwrap(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
        &source, &typed, collected.env(), &core, &request).unwrap_err(),
        mizar_vc::generator::generate_source_unary_child_call_caller_e2_request(
            &source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(E2Association::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(),
        mizar_vc::generator::check_source_unary_child_call_caller_e2_request(
            &source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(E2Association::from_source_with_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(),
        mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
            &source, &typed, collected.env(), &core, &request).unwrap_err());
    let native_caller = NativeE4::from_source(
        &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
    let native_inhabitation = NativeE1::from_source(
        &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
    let native_typing = NativeTyping::from_source(
        &source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
    let native_single = NativeSingle::from_source(&source, &typed, collected.env(), &core, &request, &Policy::default()).unwrap();
    for current_policy in [Policy::default(), Policy::default().with_kernel_evidence_formats([])] {
        assert_eq!(consume_ensures_typing(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(check_ensures_typing(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &[]).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(check_ensures_single(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &[]).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(check_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &[]).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(accept_ensures_e1(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(accept_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(consume_ensures_single(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(consume_ensures_e4(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(check_ensures_e4(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &[]).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(select_ensures_e4(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(project_ensures_e4(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(project_ensures_typing(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(project_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(project_ensures_single(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(project_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(project_ensures_e2(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_caller.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_caller.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_inhabitation.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_typing.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_typing.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_inhabitation.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_single.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(native_single.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            "algorithms.unary_child.invalid_caller_e2_request");
        assert_eq!(consume_e2(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
        assert_eq!(NativeE2::from_source(&source, &typed, collected.env(), &core, &request, &current_policy).err().unwrap(),
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
        assert_eq!(check_ensures_e2(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
        assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
        assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, &current_policy, &[]).unwrap_err(),
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
        assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
        assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, &current_policy).unwrap_err(),
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                &source, &typed, collected.env(), &core, &request).unwrap_err());
    }
    let single_association = SingleAssociation::from_source(&source, &typed, collected.env(), &core, &request).unwrap();
    let (single_schema_association, single_association_schema) = SingleAssociation::from_source_with_schema(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap();
    assert_eq!((single_schema_association.descriptor().clone(), single_association_schema), check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap());
    for product in [&single_association, &single_schema_association] {
        assert_eq!(product.request(), &request);
        assert_eq!(product.descriptor(), &single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap());
        assert!(product.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
    }
    let single_identity = single_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    assert_eq!(single_identity.1, canonical_caller_single(&source, &typed, collected.env(), &core, &request).unwrap().3);
    assert_eq!(single_identity.1.kind(), &mizar_vc::vc_ir::VcKind::AlgorithmE1SingleValuedness);
    assert!(single_identity.1.requires_cache_miss());
    assert_eq!(check_single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap());
    assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap(), (single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap(), 1));
    assert!(mizar_vc::generator::generate_source_unary_child_call_descriptor(
        &source, &typed, collected.env(), &core, &request,
    ).is_ok());
    let (existential, retained) = mizar_vc::generator::check_source_unary_child_call_existential_result(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap();
    let (typing_association, association_schema) = TypingAssociation::from_source_with_schema(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap();
    assert_eq!(typing_association.request(), &request);
    assert_eq!(typing_association.descriptor(), &mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap());
    assert!(typing_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
    assert_eq!(typing_association.matches_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(single_association.matches_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    let typing_identity = typing_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    assert_eq!(typing_identity.1, canonical_caller_typing(&source, &typed, collected.env(), &core, &request).unwrap().3);
    let policy = Policy::default();
    assert!(native_single.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
    assert_eq!(native_single.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), single_identity);
    assert!(native_typing.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
    assert_eq!(native_typing.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), typing_identity);
    let (consumed_single, single_fingerprint) = consume_single(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    assert_eq!(single_fingerprint, policy.policy_fingerprint());
    assert_eq!(consumed_single.request(), &request);
    assert_eq!(consumed_single.descriptor(), single_association.descriptor());
    assert_eq!(consumed_single.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), single_identity);
    let (consumed_typing, fingerprint) = consume_typing(&source, &typed, collected.env(), &core, &request, &policy).unwrap();
    assert_eq!(fingerprint, policy.policy_fingerprint());
    assert_eq!(consumed_typing.request(), &request);
    assert_eq!(consumed_typing.descriptor(), typing_association.descriptor());
    assert_eq!(consumed_typing.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), typing_identity);
    assert_eq!(typing_identity.1.kind(), &mizar_vc::vc_ir::VcKind::AlgorithmE1Typing);
    assert!(typing_identity.1.requires_cache_miss());
    assert!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
        &source, &typed, collected.env(), &core, &request,
    ).is_ok());
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap(), mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap());
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap(), (typing_association.descriptor().clone(), association_schema));
    let inhabitation_association = mizar_proof::status::SourceUnaryCallerE1InhabitationAssociation::from_source(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap();
    assert!(inhabitation_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
    let e1_identity = inhabitation_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    assert_eq!(e1_identity.1, canonical_caller_e1(&source, &typed, collected.env(), &core, &request).unwrap().3);
    assert!(e1_identity.1.requires_cache_miss());
    let caller_association = mizar_proof::status::SourceUnaryCallerE4Association::from_source(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap();
    assert!(caller_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap());
    assert_eq!(canonical_ensures_e4(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(inhabitation_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_eq!(caller_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(),
        "algorithms.unary_child.invalid_caller_e2_request");
    assert_ne!(caller_association.result().target(), retained.target());
    let policy = mizar_proof::policy::VerifierPolicy::default();
    let native = mizar_proof::status::NativeUnaryChildCallExistential::from_source(
        &source, &typed, collected.env(), &core, &request, &policy,
    ).unwrap();
    assert!(native_inhabitation.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
    assert_eq!(native_inhabitation.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), e1_identity);
    assert!(native_caller.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy).unwrap());
    let caller_identity = caller_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap();
    assert_eq!(native_caller.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy).unwrap().unwrap(), caller_identity);
    assert!(caller_identity.1.requires_cache_miss());
    let (consumed_caller, caller_fingerprint) = mizar_proof::status::consume_source_unary_caller_e4_existential(
        &source, &typed, collected.env(), &core, &request, &policy,
    ).unwrap();
    assert_eq!(caller_fingerprint, policy.policy_fingerprint());
    assert_eq!(consumed_caller.descriptor(), caller_association.descriptor());
    assert_eq!(consumed_caller.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), caller_identity);
    assert_eq!(mizar_proof::status::consume_source_unary_caller_e4_existential(
        &source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([]),
    ).err().unwrap(), "algorithm.proof.unary_caller_e4_policy_rejected");
    assert_eq!(native.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), "algorithm.proof.unary_child_policy_rejected");
    assert_eq!(native_caller.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), "algorithm.proof.unary_caller_e4_policy_rejected");
    assert_eq!(native_inhabitation.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), "algorithm.proof.native_e1_policy_rejected");
    assert_eq!(caller_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), caller_identity);
    assert_eq!(inhabitation_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), e1_identity);
    assert_eq!(typing_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), typing_identity);
    assert_ne!(typing_identity.0, e1_identity.0);
    assert_ne!(typing_identity.0, caller_identity.0);
    assert_ne!(single_identity.0, typing_identity.0);
    assert_ne!(single_identity.0, e1_identity.0);
    assert_ne!(single_identity.0, caller_identity.0);
    assert_eq!(single_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap().unwrap(), single_identity);
    let (consumed, fingerprint) = mizar_proof::status::consume_source_unary_child_call_existential(
        &source, &typed, collected.env(), &core, &request, &policy,
    ).unwrap();
    assert_eq!(consumed.descriptor(), &existential);
    assert_eq!(fingerprint, policy.policy_fingerprint());
    assert_eq!(existential.2, request.actual);
    assert!(core.generated().is_empty() && core.proofs().is_empty() && core.obligation_seeds().is_empty());
    assert!(check_source_algorithm_types(&source, typed.nodes(), collected.env()).is_err());
    assert!(lower_source_algorithms(&checked.algorithms()[1]).is_err());
    for algorithm in checked.algorithms() {
        assert!(
            mizar_vc::generator::generate_source_algorithm_direct_return_requests(
                &source,
                algorithm,
                collected.env(),
                &core,
                super::super::shared::snapshot_id(0),
                &mizar_vc::vc_ir::GenerationSchemaVersion::new("unary-child-boundary"),
                &mizar_vc::vc_ir::VcSchemaVersion::new("unary-child-boundary")
            )
            .is_err()
        );
    }
    let case = step5c14_return_case();
    let control = std::fs::read_to_string(&case.source_path).unwrap();
    let (source, nodes, collected, _) =
        source_registration_formula_inputs(&control, "unary-child", "direct_return_control", 0);
    let typed = super::super::source_registration_receiver(&source, nodes).unwrap();
    let checked = check_source_algorithm_types(&source, typed.nodes(), collected.env()).unwrap();
    let core = lower_source_algorithms(&checked).unwrap();
    let upstream = check_source_unary_child_call(&source, collected.env(), &typed).unwrap_err();
    assert_eq!(canonical_ensures_e4(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(canonical_ensures_inhabitation(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(inhabitation_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(caller_association.obligation_identity_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(check_e1(&source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(generate_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(generate_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(check_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(check_ensures_single_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(check_typing(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(check_typing_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(E1Association::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(TypingAssociation::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(SingleAssociation::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(SingleAssociation::from_source_with_ensures_and_schema(
        &source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(TypingAssociation::from_source_with_ensures_and_schema(
        &source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(typing_association.matches_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(single_association.matches_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(mizar_proof::status::SourceUnaryCallerE4Association::from_source_with_ensures(
        &source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e2_request(
        &source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request(
        &source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
        &source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(E2Association::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(E2Association::from_source_with_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(), upstream);
    assert_eq!(single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err(), mizar_vc::generator::generate_source_unary_child_call_caller_e4_request(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(check_single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap_err(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(SingleAssociation::from_source(&source, &typed, collected.env(), &core, &request).err().unwrap(), check_single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(SingleAssociation::from_source_with_schema(&source, &typed, collected.env(), &core, &request).err().unwrap(), check_single_schema(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(single_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(single_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(canonical_caller_single(&source, &typed, collected.env(), &core, &request).unwrap_err(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(single_schema_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    assert_eq!(single_schema_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), single_valuedness(&source, &typed, collected.env(), &core, &request).unwrap_err());
    for current_policy in [&policy, &policy.clone().with_kernel_evidence_formats([])] {
        assert_eq!(consume_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(check_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_ensures_typing_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), upstream);
        assert_eq!(produce_ensures_typing_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_typing_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(check_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_ensures_single_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), upstream);
        assert_eq!(produce_ensures_single_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_single_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(check_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_ensures_inhabitation_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), upstream);
        assert_eq!(produce_ensures_inhabitation_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_inhabitation_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(accept_ensures_e1(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(accept_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(consume_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(check_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_e4_handoff(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_ensures_e4_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), upstream);
        assert_eq!(produce_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_e4_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(select_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(project_ensures_e4(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(project_ensures_typing(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(project_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(project_ensures_single(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(project_ensures_inhabitation(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(project_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(NativeE4::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(NativeE1::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(NativeTyping::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(NativeSingle::from_source_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(native_caller.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_caller.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_inhabitation.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_typing.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_typing.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_inhabitation.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_single.adopt_original_request_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_single.obligation_identity_with_ensures(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_e2(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(NativeE2::from_source(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(check_ensures_e2(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_ensures_e2_checked_wire(&source, &typed, collected.env(), &core, &request, current_policy, &[]).unwrap_err(), upstream);
        assert_eq!(produce_ensures_e2_metadata(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(produce_ensures_e2_trusted(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_single(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(NativeSingle::from_source(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(native_single.adopt_original_request(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_single.obligation_identity(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(consume_typing(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(NativeTyping::from_source(&source, &typed, collected.env(), &core, &request, current_policy).err().unwrap(), upstream);
        assert_eq!(native_typing.adopt_original_request(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
        assert_eq!(native_typing.obligation_identity(&source, &typed, collected.env(), &core, &request, current_policy).unwrap_err(), upstream);
    }
    assert_eq!(TypingAssociation::from_source(
        &source, &typed, collected.env(), &core, &request,
    ).err().unwrap(), upstream);
    assert_eq!(TypingAssociation::from_source_with_schema(
        &source, &typed, collected.env(), &core, &request,
    ).err().unwrap(), mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err());
    assert_eq!(typing_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(mizar_proof::status::SourceUnaryCallerE1InhabitationAssociation::from_source(
        &source, &typed, collected.env(), &core, &request,
    ).err().unwrap(), upstream);
    assert_eq!(inhabitation_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(mizar_proof::status::SourceUnaryCallerE4Association::from_source(
        &source, &typed, collected.env(), &core, &request,
    ).err().unwrap(), upstream);
    assert_eq!(caller_association.matches_source(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(mizar_proof::status::NativeUnaryCallerE1Inhabitation::from_source(
        &source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([]),
    ).err().unwrap(), upstream);
    assert_eq!(native_inhabitation.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), upstream);
    assert_eq!(native_inhabitation.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), upstream);
    assert_eq!(mizar_proof::status::NativeUnaryCallerE4Existential::from_source(
        &source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([]),
    ).err().unwrap(), upstream);
    assert_eq!(native_caller.adopt_original_request(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), upstream);
    assert_eq!(native_caller.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), upstream);
    assert_eq!(canonical_unary_child(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(canonical_caller_e4(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(canonical_caller_e1(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(inhabitation_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(caller_association.obligation_identity(&source, &typed, collected.env(), &core, &request).unwrap_err(), upstream);
    assert_eq!(native.obligation_identity(&source, &typed, collected.env(), &core, &request, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::generate_source_unary_child_call_existential_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e4_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err(), mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err());
    assert_eq!(mizar_vc::generator::generate_source_unary_child_call_caller_e1_inhabitation_request(
        &source, &typed, collected.env(), &core, &request,
    ).unwrap_err(), upstream);
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e1_inhabitation_result(
        &source, &typed, collected.env(), &core, &request,
    ).err().unwrap(), upstream);
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_caller_e4_result(
        &source, &typed, collected.env(), &core, &request, &retained,
    ).err().unwrap(), upstream);
    assert_eq!(mizar_vc::generator::check_source_unary_child_call_existential_result(
        &source, &typed, collected.env(), &core, &request,
    ).err().unwrap(), upstream);
    assert_eq!(mizar_proof::status::consume_source_unary_child_call_existential(
        &source, &typed, collected.env(), &core, &request,
        &policy.clone().with_kernel_evidence_formats([]),
    ).err().unwrap(), upstream);
    assert_eq!(mizar_proof::status::consume_source_unary_caller_e4_existential(
        &source, &typed, collected.env(), &core, &request,
        &policy.with_kernel_evidence_formats([]),
    ).err().unwrap(), upstream);
    assert!(
        mizar_vc::generator::generate_source_algorithm_direct_return_requests(
            &source,
            &checked,
            collected.env(),
            &core,
            super::super::shared::snapshot_id(0),
            &mizar_vc::vc_ir::GenerationSchemaVersion::new("unary-child-boundary"),
            &mizar_vc::vc_ir::VcSchemaVersion::new("unary-child-boundary")
        )
        .is_ok()
    );
}

#[test]
fn algorithm_ordinary_occurrences_preserve_source_binding_targets() {
    use mizar_checker::binding_env::BindingKind;
    use mizar_checker::type_checker::{TermReference, TermStatus, TypeHeadRef};
    use mizar_checker::typed_ast::TypeEntryActual;
    use mizar_session::SourceAnchor;
    use mizar_syntax::ast::SurfaceNodeKind as K;

    let config = step5c11_config();
    let case = step5c14_return_case();
    for (label, text, declarations, expected_uses, captures) in [
        (
            "shadow_snapshot",
            "definition let a be object; terminating algorithm sample(a) -> object ensures result = a do snapshot before; var a := a; ghost var g := a; const c := a; a := c; assert not a = c; snapshot after; return a; end; end;",
            vec![15, 113, 131, 145],
            vec![
                (57, "header", Some(15)),
                (78, "term", None),
                (87, "term", Some(15)),
                (118, "term", Some(15)),
                (136, "term", Some(113)),
                (150, "term", Some(113)),
                (153, "lvalue", Some(113)),
                (158, "term", Some(145)),
                (172, "term", Some(113)),
                (176, "term", Some(145)),
                (202, "term", Some(113)),
            ],
            vec![("before", vec![15]), ("after", vec![113, 131, 145])],
        ),
        (
            "parameter_result",
            "definition let result be object; algorithm named(result) -> object do var result := result; return result; end; end;",
            vec![15, 74],
            vec![
                (49, "header", Some(15)),
                (84, "term", Some(15)),
                (99, "term", Some(74)),
            ],
            vec![],
        ),
        (
            "local_result",
            "definition let a be object; algorithm ordinary(a) -> object ensures result = a do var result := a; result := a; assert result = a; return result; end; end;",
            vec![15, 86],
            vec![
                (47, "header", Some(15)),
                (68, "term", None),
                (77, "term", Some(15)),
                (96, "term", Some(15)),
                (99, "lvalue", Some(86)),
                (109, "term", Some(15)),
                (119, "term", Some(86)),
                (128, "term", Some(15)),
                (138, "term", Some(86)),
            ],
            vec![],
        ),
    ] {
        let (source, typed, symbols) = super::super::source_registration_inputs(
            &config.workspace_root,
            &case,
            super::super::formula_statement::step5c8_test_frontend(text),
        )
        .unwrap();
        let checked =
            mizar_checker::type_checker::check_source_algorithm_types(&source, &typed, &symbols)
                .unwrap();
        let bindings = checked.bindings().bindings();
        assert_eq!(
            bindings
                .iter()
                .filter(|(_, binding)| binding.kind != BindingKind::Generated)
                .map(|(_, binding)| binding.declaration_range.start)
                .collect::<Vec<_>>(),
            declarations,
            "{label} source declarations"
        );
        let generated = bindings
            .iter()
            .filter(|(_, binding)| binding.kind == BindingKind::Generated)
            .collect::<Vec<_>>();
        assert_eq!(generated.len(), usize::from(label != "parameter_result"));
        if let Some((id, _)) = generated.first() {
            assert_eq!(bindings.iter().nth(1).unwrap().0, *id);
        }
        let inference = checked.inference();
        assert!(inference.diagnostics().is_empty());
        assert!(inference.facts().is_empty());
        assert!(inference.candidate_sets().is_empty());
        let mut actual_uses = Vec::new();
        for (_, term) in inference.terms().iter() {
            assert_eq!(term.status, TermStatus::Inferred);
            let Some(TermReference::Binding(binding)) = term.reference else {
                panic!("{label} missing binding")
            };
            let node = typed.node(term.site.node()).unwrap();
            let SourceAnchor::Range(range) = node.anchor else {
                panic!("{label} missing source range")
            };
            let role = match source
                .arena()
                .node(node.resolved_node.unwrap())
                .unwrap()
                .kind()
            {
                K::Token(_) => "header",
                K::Lvalue => "lvalue",
                K::TermReference => "term",
                _ => panic!("{label} unexpected ordinary use owner"),
            };
            let target = bindings.get(binding).unwrap();
            let declaration =
                (target.kind != BindingKind::Generated).then_some(target.declaration_range.start);
            actual_uses.push((range.start, role, declaration));
            let TypeEntryActual::Known(ty) = inference
                .type_entries()
                .get(term.type_entry)
                .unwrap()
                .actual
            else {
                panic!("{label} unknown type")
            };
            assert_eq!(
                inference.normalized_types().get(ty).unwrap().head,
                TypeHeadRef::BuiltinObject
            );
        }
        actual_uses.sort_by_key(|(start, _, _)| *start);
        assert_eq!(actual_uses, expected_uses, "{label} source use targets");
        assert_eq!(
            checked
                .snapshots()
                .values()
                .map(|(name, captures)| (
                    name.as_str(),
                    captures
                        .iter()
                        .map(|id| bindings.get(*id).unwrap().declaration_range.start)
                        .collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>(),
            captures,
            "{label} source snapshot targets"
        );
        assert_eq!(checked.typed(), &typed);
        let core = mizar_core::elaborator::lower_source_algorithms(&checked).unwrap();
        assert_eq!(core, step5c14_static_core(&case, text).unwrap());
        eprintln!(
            "ALGORITHM_OCCURRENCE_BASELINE:{label}:{:?}",
            (&checked, &core)
        );
    }
}

#[test]
fn algorithm_formula_rhs_preserves_direct_payloads_terms_and_statement_boundaries() {
    use mizar_syntax::{SurfaceNodeKind as K, SyntaxKind as S, SurfaceFormulaPrefixOperator as P, SurfaceQuantifierKind as Q};
    let config = step5c11_config();
    let plan = build_test_plan(&config).unwrap();
    let case = plan.cases.iter().find(|case| case.id.0 == "pass_parser_algorithm_formula_rhs_001").unwrap();
    let text = std::fs::read_to_string(&case.source_path).unwrap();
    let first = super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 137);
    assert_eq!(first.status, super::super::ParseOnlyCaseStatus::Passed, "{first:?}");
    assert_eq!(first, super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 137));
    let output = super::super::formula_statement::step5c8_test_frontend(&text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let ast = output.ast.unwrap();
    assert!(ast.node_views().all(|v| !v.is_recovered()));
    assert!(ast.trivia().skipped_token_ranges().is_empty());
    for (kind, syntax, count) in [(K::VariableBinding, S::VariableBinding, 17), (K::AssignmentStatement, S::AssignmentStatement, 3), (K::ReturnStatement, S::ReturnStatement, 2)] {
        assert_eq!(ast.node_views().filter(|v| v.kind() == &kind).count(), count);
        assert_eq!(ast.rowan_root().descendants().filter(|v| v.kind() == syntax).count(), count);
        assert_eq!(ast.snapshot_text().matches(&format!("{kind:?}")).count(), count);
    }
    for (marker, owner_kind, rhs, root_kind) in [
        ("eq := x = y,", K::VariableBinding, "x = y", K::BuiltinPredicateApplication),
        ("membership :=", K::VariableBinding, "x is object", K::IsAssertion),
        ("negative := not", K::VariableBinding, "not (x = y)", K::PrefixFormula(P::Not)),
        ("impossible :=", K::VariableBinding, "contradiction", K::FormulaConstant(mizar_syntax::SurfaceFormulaConstant::Contradiction)),
        ("eq := P(x)", K::AssignmentStatement, "P(x) & Q(x)", K::BinaryFormula(mizar_syntax::SurfaceFormulaBinaryOperator { connective: mizar_syntax::SurfaceFormulaConnective::And, repeated: false })),
        ("ghost negative :=", K::AssignmentStatement, "((x = y))", K::ParenthesizedFormula),
        ("quantified :=", K::VariableBinding, "for a,b being object holds a = b", K::QuantifiedFormula(Q::Universal)),
        ("exists :=", K::VariableBinding, "ex a being object st a = x", K::QuantifiedFormula(Q::Existential)),
        ("after_binder :=", K::VariableBinding, "x = y", K::BuiltinPredicateApplication),
        ("eq := (x,y)", K::AssignmentStatement, "(x,y) |-> x = y", K::BuiltinPredicateApplication),
        ("formula_after :=", K::VariableBinding, "x = y", K::BuiltinPredicateApplication),
        ("compared :=", K::VariableBinding, "{x where x is set : x = x} = z", K::BuiltinPredicateApplication),
        ("return x = y by", K::ReturnStatement, "x = y", K::BuiltinPredicateApplication),
        ("return x = x proof", K::ReturnStatement, "x = x", K::BuiltinPredicateApplication),
    ] {
        let start = text.find(marker).unwrap();
        let rhs_start = start + text[start..].find(rhs).unwrap();
        let owner = ast.node_views().find(|v| v.kind() == &owner_kind && v.range().start == start).unwrap();
        let payloads = owner.children().iter().map(|id| ast.node_view(*id).unwrap()).filter(|v| matches!(v.kind(), K::FormulaExpression | K::TermExpression)).collect::<Vec<_>>();
        assert_eq!(payloads.len(), 1, "{marker}");
        let rhs_view = payloads[0];
        assert_eq!(rhs_view.kind(), &K::FormulaExpression, "{marker}");
        assert_eq!(rhs_view.range(), range(ast.source_id, rhs_start, rhs_start + rhs.len()));
        assert_eq!(rhs_view.children().len(), 1);
        let root = ast.node_view(rhs_view.children()[0]).unwrap();
        assert_eq!(root.kind(), &root_kind, "{marker}");
        assert_eq!(root.range(), rhs_view.range());
        if root_kind == K::BuiltinPredicateApplication {
            assert_eq!(root.children().len(), 3);
            let left = ast.node_view(root.children()[0]).unwrap();
            assert_eq!(left.kind(), &K::TermExpression);
            assert_eq!(ast.node_view(root.children()[1]).unwrap().as_token().unwrap().text.as_ref(), "=");
            assert_eq!(ast.node_view(root.children()[2]).unwrap().kind(), &K::TermExpression);
            if rhs.starts_with("(x,y)") || rhs.starts_with('{') {
                let term = ast.node_view(left.children()[0]).unwrap();
                assert_eq!(term.kind(), if rhs.starts_with('(') { &K::BinderExpression } else { &K::SetComprehension });
                assert_eq!(&text[left.range().start..left.range().end], if rhs.starts_with('(') { "(x,y) |-> x" } else { "{x where x is set : x = x}" });
            }
        }
        if matches!(root_kind, K::BinaryFormula(_)) {
            assert_eq!(root.children().len(), 3);
            assert_eq!(ast.node_view(root.children()[0]).unwrap().kind(), &K::InlinePredicateApplication);
            assert_eq!(ast.node_view(root.children()[1]).unwrap().as_token().unwrap().text.as_ref(), "&");
            assert_eq!(ast.node_view(root.children()[2]).unwrap().kind(), &K::InlinePredicateApplication);
        }
        if root_kind == K::PrefixFormula(P::Not) {
            assert_eq!(root.children().len(), 2);
            assert_eq!(ast.node_view(root.children()[1]).unwrap().kind(), &K::ParenthesizedFormula);
        }
        if root_kind == K::ParenthesizedFormula {
            assert_eq!(ast.node_views().filter(|v| v.kind() == &K::ParenthesizedFormula && v.range().start >= rhs_start && v.range().end <= rhs_start + rhs.len()).count(), 2);
        }
        if matches!(root_kind, K::QuantifiedFormula(_)) {
            let segment = ast.node_view(root.children()[1]).unwrap();
            assert_eq!(segment.kind(), &K::QuantifierVariableSegment);
            assert_eq!(&text[segment.range().start..segment.range().end], if rhs.starts_with("for") { "a,b being object" } else { "a being object" });
        }
        let mut pending = vec![owner.id()];
        let mut tokens = Vec::new();
        let mut seen = std::collections::HashSet::new();
        while let Some(id) = pending.pop() {
            assert!(seen.insert(id), "duplicate RHS owner child: {marker}");
            let node = ast.node_view(id).unwrap();
            if node.as_token().is_some() { tokens.push(id); }
            pending.extend(node.children().iter().rev().copied());
        }
        assert_eq!(tokens, ast.token_views().filter(|v| v.range().start >= owner.range().start && v.range().end <= owner.range().end).map(|v| v.id()).collect::<Vec<_>>());
    }
    for (name, rhs, root_kind) in [
        ("term_tail", "z", K::TermReference), ("ambiguous", "P", K::TermReference), ("call", "P(x)", K::ApplicationTerm),
        ("binder", "x |-> x", K::BinderExpression), ("opaque", "{x where x is set : x = x}", K::SetComprehension),
        ("nested", "f({x where x is set : x = x})", K::ApplicationTerm), ("bracket", "[{x where x is set : x = x}, y]", K::ApplicationTerm), ("after_returns", "z", K::TermReference),
    ] {
        let marker = format!("{name} := ");
        let start = text.find(&marker).unwrap();
        let owner = ast.node_views().filter_map(|v| v.as_variable_binding()).find(|v| v.range().start == start).unwrap();
        assert_eq!(owner.children().len(), 3);
        let payload = ast.node_view(owner.children()[2]).unwrap();
        assert_eq!(payload.kind(), &K::TermExpression, "{name}");
        assert_eq!(payload.range(), range(ast.source_id, start + marker.len(), start + marker.len() + rhs.len()));
        assert_eq!(ast.node_view(payload.children()[0]).unwrap().kind(), &root_kind);
        if rhs.contains('{') {
            assert!(ast.node_views().any(|v| v.kind() == &K::FormulaExpression && v.range().start > payload.range().start && v.range().end < payload.range().end));
        }
    }
    for (marker, expected) in [
        ("var eq :=", ["var", "eq := x = y", ",", "term_tail := z", "as", "object", "by TypeOk", ";"].as_slice()),
        ("var binder :=", &["var", "binder := x |-> x", ",", "after_binder := x = y", ";"]),
        ("var opaque :=", &["var", "opaque := {x where x is set : x = x}", ",", "formula_after := x = y", ";"]),
        ("return x = y by", &["return", "x = y", "by ReturnOk", ";"]),
        ("return x = x proof", &["return", "x = x", "proof thus thesis; end", ";"]),
    ] {
        let start = text.find(marker).unwrap();
        let owner = ast.node_views().find(|v| matches!(v.kind(), K::VariableDeclaration | K::ReturnStatement) && v.range().start == start).unwrap();
        assert_eq!(owner.children().iter().map(|id| { let child = ast.node_view(*id).unwrap(); &text[child.range().start..child.range().end] }).collect::<Vec<_>>(), expected);
    }
    let body = ast.node_views().find(|v| v.kind() == &K::AlgorithmStatementList).unwrap();
    assert_eq!(body.children().iter().map(|id| { let child = ast.node_view(*id).unwrap(); &text[child.range().start..child.range().end] }).collect::<Vec<_>>(), text.lines().skip(2).take(18).map(str::trim).collect::<Vec<_>>());
    let proof_start = text.find("proof thus thesis; end").unwrap();
    assert!(ast.node_views().any(|v| v.kind() == &K::ProofBlock && v.range() == range(ast.source_id, proof_start, proof_start + "proof thus thesis; end".len())));
    let final_start = text.find("set after_formula_rhs = sentinel;").unwrap();
    assert!(ast.node_views().filter_map(|v| v.as_set_statement()).any(|v| v.range() == range(ast.source_id, final_start, text.trim_end().len())));
    let frontend = task257c4c1_frontend_output(&text, 137);
    assert!(frontend.diagnostics.is_empty());
    assert_eq!(frontend.ast.as_ref().unwrap().snapshot_text_with_trivia(), ast.snapshot_text_with_trivia());
    let repeated = task257c4c1_frontend_output(&text, 137);
    assert_eq!(frontend.cache_keys, repeated.cache_keys);
    assert_eq!(frontend.ast, repeated.ast);
    let current = frontend.cache_keys.ast.as_ref().unwrap();
    assert_eq!(current.parser_version.version.as_ref(), "mizar-parser/surface-ast-v30");
    let mut retained = current.clone();
    retained.parser_version = mizar_frontend::parsing::ParserCacheKeyVersion::new("mizar-parser/surface-ast-v24");
    assert_eq!(current.token_stream_hash, retained.token_stream_hash);
    assert_eq!(current.parser_inputs_hash, retained.parser_inputs_hash);
    assert_ne!(current.stable_hash(), retained.stable_hash());
    let bytes = ast.canonical_bytes().unwrap();
    let restored = mizar_syntax::SurfaceAst::from_canonical_bytes(&bytes, ast.source_id).unwrap();
    assert_eq!(restored.snapshot_text_with_trivia(), ast.snapshot_text_with_trivia());
}

#[test]
fn algorithm_formula_rhs_recovery_and_thesis_restrictions_preserve_owned_payloads() {
    use mizar_frontend::orchestration::{DiagnosticCode, DiagnosticLocation};
    use mizar_syntax::{SurfaceNodeKind as K, SurfaceFormulaPrefixOperator as P, SurfaceQuantifierKind as Q};
    let config = step5c11_config();
    let plan = build_test_plan(&config).unwrap();
    let case = plan.cases.iter().find(|case| case.id.0 == "fail_parser_algorithm_formula_rhs_001").unwrap();
    let text = std::fs::read_to_string(&case.source_path).unwrap();
    let first = super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 138);
    assert_eq!(first.status, super::super::ParseOnlyCaseStatus::Passed, "{first:?}");
    assert_eq!(first, super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 138));
    let output = super::super::formula_statement::step5c8_test_frontend(&text);
    assert_eq!(output.diagnostics.len(), 7, "{:?}", output.diagnostics);
    let ast = output.ast.unwrap();
    for (diagnostic, (code, offset, word, message)) in output.diagnostics.iter().zip([
        ("malformed_term_expression", 60, ";", "expected term after built-in predicate"),
        ("malformed_formula_expression", 104, ";", "expected formula after `not`"),
        ("malformed_formula_expression", 150, ";", "expected `)` to close formula delimiter"),
        ("malformed_formula_expression", 198, ",", "expected formula after `not`"),
        ("malformed_formula_expression", 254, "thesis", "`thesis` is restricted to explicit computation inputs"),
        ("malformed_formula_expression", 334, "thesis", "`thesis` is restricted to explicit computation inputs"),
        ("malformed_term_expression", 391, "thesis", "unexpected token in return statement"),
    ]) {
        assert_eq!(&text[offset..offset + word.len()], word);
        assert_eq!(diagnostic.code, DiagnosticCode::Syntax(code.into()));
        assert_eq!(diagnostic.message.as_ref(), message);
        assert_eq!(diagnostic.location, DiagnosticLocation::SourceRange(range(ast.source_id, offset, offset + word.len())));
        if offset == 150 {
            let opener = text.find("return (x = y").unwrap() + "return ".len();
            assert_eq!(diagnostic.secondary, [mizar_session::SourceAnchor::Range(range(ast.source_id, opener, opener + 1))]);
            assert_eq!(diagnostic.recovery_note.as_deref(), Some("insert `)` before continuing"));
        } else {
            assert!(diagnostic.secondary.is_empty());
            assert_eq!(diagnostic.recovery_note.as_deref(), Some(if code == "malformed_term_expression" { "repair the term expression before continuing" } else { "repair the formula expression before continuing" }));
        }
    }
    for (kind, count) in [(SyntaxRecoveryKind::MissingTerm, 1), (SyntaxRecoveryKind::MissingFormula, 2), (SyntaxRecoveryKind::UnmatchedOpeningDelimiter, 1), (SyntaxRecoveryKind::SkippedToken, 1)] {
        assert_eq!(ast.node_views().filter(|v| v.as_recovery() == Some(kind)).count(), count);
    }
    assert_eq!(ast.node_views().filter_map(|v| v.as_recovery()).count(), 5);
    for (marker, owner_kind, rhs, root_kind, anchor, recovery_kind) in [
        ("eq := x =", K::VariableBinding, "x =", K::BuiltinPredicateApplication, 60, Some(SyntaxRecoveryKind::MissingTerm)),
        ("x := not ;", K::AssignmentStatement, "not", K::PrefixFormula(P::Not), 104, Some(SyntaxRecoveryKind::MissingFormula)),
        ("return (x = y", K::ReturnStatement, "(x = y", K::ParenthesizedFormula, 150, Some(SyntaxRecoveryKind::UnmatchedOpeningDelimiter)),
        ("gaps := not", K::VariableBinding, "not", K::PrefixFormula(P::Not), 198, Some(SyntaxRecoveryKind::MissingFormula)),
        ("x := not thesis", K::AssignmentStatement, "not thesis", K::PrefixFormula(P::Not), 254, None),
        ("return for a,b", K::ReturnStatement, "for a,b being object holds thesis", K::QuantifiedFormula(Q::Universal), 334, None),
    ] {
        let start = text.find(marker).unwrap();
        let owner = ast.node_views().find(|v| v.kind() == &owner_kind && v.range().start == start).unwrap();
        let payloads = owner.children().iter().map(|id| ast.node_view(*id).unwrap()).filter(|v| matches!(v.kind(), K::TermExpression | K::FormulaExpression)).collect::<Vec<_>>();
        assert_eq!(payloads.len(), 1);
        let payload = payloads[0];
        let rhs_start = start + text[start..].find(rhs).unwrap();
        assert_eq!(payload.kind(), &K::FormulaExpression);
        assert_eq!(payload.range(), range(ast.source_id, rhs_start, rhs_start + rhs.len()));
        let root = ast.node_view(payload.children()[0]).unwrap();
        assert_eq!(root.kind(), &root_kind);
        if let Some(kind) = recovery_kind {
            let recovery = ast.node_view(*root.children().last().unwrap()).unwrap();
            assert_eq!(recovery.as_recovery(), Some(kind));
            assert_eq!(recovery.range(), range(ast.source_id, anchor, anchor));
            assert!(recovery.children().is_empty());
        } else {
            assert!(!owner.is_recovered());
            assert!(ast.node_views().filter(|v| v.range().start >= payload.range().start && v.range().end <= payload.range().end).all(|v| v.as_recovery().is_none()));
            let thesis = ast.node_views().find(|v| v.kind() == &K::FormulaConstant(mizar_syntax::SurfaceFormulaConstant::Thesis) && v.range().start == anchor).unwrap();
            assert_eq!(thesis.range(), range(ast.source_id, anchor, anchor + "thesis".len()));
        }
    }
    let direct_start = text.find("return thesis;").unwrap();
    let direct = ast.node_views().filter_map(|v| v.as_return_statement()).find(|v| v.range().start == direct_start).unwrap();
    assert_eq!(direct.children().len(), 3);
    let skipped = ast.node_view(direct.children()[1]).unwrap();
    assert_eq!(skipped.as_recovery(), Some(SyntaxRecoveryKind::SkippedToken));
    assert_eq!(skipped.range(), range(ast.source_id, 391, 397));
    assert_eq!(skipped.children().len(), 1);
    assert_eq!(ast.node_view(skipped.children()[0]).unwrap().as_token().unwrap().text.as_ref(), "thesis");
    assert_eq!(ast.trivia().skipped_token_ranges().len(), 1);
    assert_eq!(ast.trivia().skipped_token_ranges()[0].range, skipped.range());
    for name in ["retained", "after_equality", "after_prefix", "after_group", "after_comma", "after_nested_thesis", "after_quantified_thesis", "after_direct_thesis"] {
        let spelling = format!("{name} := x");
        let start = text.find(&spelling).unwrap();
        let binding = ast.node_views().filter_map(|v| v.as_variable_binding()).find(|v| v.range().start == start).unwrap();
        assert_eq!(binding.range(), range(ast.source_id, start, start + spelling.len()));
        assert!(!binding.is_recovered());
        assert_eq!(binding.children().len(), 3);
        let payload = ast.node_view(binding.children()[2]).unwrap();
        assert_eq!(payload.kind(), &K::TermExpression);
        assert_eq!(payload.range(), range(ast.source_id, start + spelling.len() - 1, start + spelling.len()));
        assert_eq!(ast.node_view(payload.children()[0]).unwrap().kind(), &K::TermReference);
    }
    let gaps_start = text.find("var gaps :=").unwrap();
    let gaps = ast.node_views().find(|v| v.kind() == &K::VariableDeclaration && v.range().start == gaps_start).unwrap();
    assert_eq!(gaps.children().iter().map(|id| { let v = ast.node_view(*id).unwrap(); &text[v.range().start..v.range().end] }).collect::<Vec<_>>(), ["var", "gaps := not", ",", "retained := x", ";"]);
    for owner in ast.node_views().filter(|v| matches!(v.kind(), K::VariableDeclaration | K::AssignmentStatement | K::ReturnStatement)) {
        let last = ast.node_view(*owner.children().last().unwrap()).unwrap();
        assert_eq!(last.as_token().unwrap().text.as_ref(), ";");
        assert_eq!(last.range().end, owner.range().end);
    }
    let final_start = text.find("set after_formula_rhs_failure = sentinel;").unwrap();
    assert!(ast.node_views().filter_map(|v| v.as_set_statement()).any(|v| v.range() == range(ast.source_id, final_start, text.trim_end().len()) && !v.is_recovered()));
    let bytes = ast.canonical_bytes().unwrap();
    let restored = mizar_syntax::SurfaceAst::from_canonical_bytes(&bytes, ast.source_id).unwrap();
    assert_eq!(restored.snapshot_text_with_trivia(), ast.snapshot_text_with_trivia());
}

#[test]
fn algorithm_formula_rhs_has_clean_syntax_but_no_bounded_semantic_admission() {
    use mizar_resolve::names::{SourceVariableScopeError, SourceVariableScopeResolver};
    use mizar_syntax::SurfaceNodeKind as K;

    let config = step5c11_config();
    let case = step5c14_state_case();
    let base = concat!(
        "definition\n  let x be object;\n",
        "  algorithm rhs(x) -> object\n  do\n",
        "    var local := x;\n    local := x;\n    return x;\n",
        "  end;\nend;\n",
    );
    for (selected, text) in [
        (None, base.to_owned()),
        (Some(0), base.replace("var local := x;", "var local := x = x;")),
        (Some(1), base.replace("\n    local := x;", "\n    local := x = x;")),
        (Some(2), base.replace("return x;", "return x = x;")),
    ] {
        let frontend = super::super::formula_statement::step5c8_test_frontend(&text);
        assert!(frontend.diagnostics.is_empty(), "{selected:?}: {:?}", frontend.diagnostics);
        let ast = frontend.ast.as_ref().expect("clean source must retain AST");
        assert!(ast.node_views().all(|node| !node.is_recovered() && node.as_recovery().is_none()));
        for (index, kind) in [K::VariableBinding, K::AssignmentStatement, K::ReturnStatement]
            .into_iter().enumerate()
        {
            let owner = ast.node_views().find(|node| node.kind() == &kind).unwrap();
            let rhs = owner.child_views().filter(|child| {
                matches!(child.kind(), K::TermExpression | K::FormulaExpression)
            }).collect::<Vec<_>>();
            assert_eq!(rhs.len(), 1, "{selected:?}: {kind:?}");
            assert_eq!(
                rhs[0].kind(),
                if selected == Some(index) { &K::FormulaExpression } else { &K::TermExpression },
                "{selected:?}: {kind:?}",
            );
            assert_eq!(
                &text[rhs[0].range().start..rhs[0].range().end],
                if selected == Some(index) { "x = x" } else { "x" },
            );
        }
        let (source, typed, symbols) = super::super::source_registration_inputs(
            &config.workspace_root, &case, frontend,
        ).unwrap();
        let scope = SourceVariableScopeResolver::resolve_algorithm_occurrences(&source, &symbols);
        let checked = mizar_checker::type_checker::check_source_algorithm_types(
            &source, &typed, &symbols,
        );
        if selected.is_some() {
            assert_eq!(scope.unwrap_err(), SourceVariableScopeError::InvalidShape);
            assert_eq!(checked.unwrap_err(), "algorithms.unsupported_source_types");
        } else {
            scope.unwrap();
            let checked = checked.unwrap();
            let core = mizar_core::elaborator::lower_source_algorithms(&checked).unwrap();
            assert_eq!(core.algorithms().len(), 1);
        }
    }
}

#[test]
fn algorithm_boolean_operands_preserve_references_predicates_and_declaration_tails() {
    use mizar_syntax::{SurfaceFormulaBinaryOperator as B, SurfaceFormulaConnective as C, SurfaceFormulaPrefixOperator as P, SurfaceNodeKind as K, SyntaxKind as S};
    let config = step5c11_config();
    let plan = build_test_plan(&config).unwrap();
    let case = plan.cases.iter().find(|case| case.id.0 == "pass_parser_algorithm_boolean_operands_001").unwrap();
    let text = std::fs::read_to_string(&case.source_path).unwrap();
    let first = super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 161);
    assert_eq!(first.status, super::super::ParseOnlyCaseStatus::Passed, "{first:?}");
    assert_eq!(first, super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 161));
    let output = super::super::formula_statement::step5c8_test_frontend(&text);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let ast = output.ast.unwrap();
    assert!(ast.node_views().all(|v| !v.is_recovered() && v.as_recovery().is_none()));
    assert!(ast.trivia().skipped_token_ranges().is_empty());
    for (kind, syntax, count) in [(K::VariableDeclaration, S::VariableDeclaration, 31), (K::VariableBinding, S::VariableBinding, 38), (K::AssignmentStatement, S::AssignmentStatement, 2), (K::ReturnStatement, S::ReturnStatement, 2)] {
        assert_eq!(ast.node_views().filter(|v| v.kind() == &kind).count(), count);
        assert_eq!(ast.rowan_root().descendants().filter(|v| v.kind() == syntax).count(), count);
        assert_eq!(ast.snapshot_text().matches(&format!("{kind:?}")).count(), count);
    }
    let and = K::BinaryFormula(B { connective: C::And, repeated: false });
    for (marker, owner_kind, rhs, root_kind, references) in [
        ("bare := p & q;", K::VariableBinding, "p & q", and.clone(), ["p", "q"].as_slice()),
        ("negative :=", K::VariableBinding, "not p", K::PrefixFormula(P::Not), &["p"]),
        ("repeated := p", K::VariableBinding, "p & p", and.clone(), &["p", "p"]),
        ("grouped :=", K::VariableBinding, "(p) & ((q))", and.clone(), &["p", "q"]),
        ("bare := p & (", K::AssignmentStatement, "p & (q or not r)", and.clone(), &["p", "q", "r"]),
        ("ghost repeated :=", K::AssignmentStatement, "not (p & q)", K::PrefixFormula(P::Not), &["p", "q"]),
        ("mixed :=", K::VariableBinding, "p & x = y", and.clone(), &["p"]),
        ("inline :=", K::VariableBinding, "P(x) & q", and.clone(), &["q"]),
        ("ready :=", K::VariableBinding, "p & local_ready", and.clone(), &["p"]),
        ("typed :=", K::VariableBinding, "p & q", and.clone(), &["p", "q"]),
        ("typed_group :=", K::VariableBinding, "not (q)", K::PrefixFormula(P::Not), &["q"]),
        ("init_tail :=", K::VariableBinding, "p & q", and.clone(), &["p", "q"]),
        ("as_tail :=", K::VariableBinding, "p & q", and.clone(), &["p", "q"]),
        ("empty_tail :=", K::VariableBinding, "p & q", and.clone(), &["p", "q"]),
        ("many_tail :=", K::VariableBinding, "p & q", and.clone(), &["p", "q"]),
        ("last_many :=", K::VariableBinding, "not r", K::PrefixFormula(P::Not), &["r"]),
        ("group_tail :=", K::VariableBinding, "not (q)", K::PrefixFormula(P::Not), &["q"]),
        ("nested_tail :=", K::VariableBinding, "not ((q))", K::PrefixFormula(P::Not), &["q"]),
        ("return p & q by", K::ReturnStatement, "p & q", and.clone(), &["p", "q"]),
        ("return not (q)", K::ReturnStatement, "not (q)", K::PrefixFormula(P::Not), &["q"]),
        ("after_returns :=", K::VariableBinding, "not p", K::PrefixFormula(P::Not), &["p"]),
    ] {
        let start = text.find(marker).unwrap();
        let rhs_start = start + text[start..].find(rhs).unwrap();
        let owner = ast.node_views().find(|v| v.kind() == &owner_kind && v.range().start == start).unwrap();
        let payloads = owner.child_views().filter(|v| matches!(v.kind(), K::FormulaExpression | K::TermExpression)).collect::<Vec<_>>();
        assert_eq!(payloads.len(), 1, "{marker}");
        let payload = payloads[0];
        assert_eq!(payload.kind(), &K::FormulaExpression, "{marker}");
        assert_eq!(payload.range(), range(ast.source_id, rhs_start, rhs_start + rhs.len()));
        assert_eq!(payload.children().len(), 1);
        let root = ast.node_view(payload.children()[0]).unwrap();
        assert_eq!(root.kind(), &root_kind, "{marker}");
        assert_eq!(root.range(), payload.range());
        let mut found = Vec::new();
        let mut pending = vec![payload.id()];
        while let Some(id) = pending.pop() {
            let parent = ast.node_view(id).unwrap();
            for child in parent.child_views() {
                if child.kind() == &K::TermExpression && matches!(parent.kind(), K::FormulaExpression | K::BinaryFormula(_) | K::PrefixFormula(_)) {
                    assert_eq!(child.children().len(), 1);
                    let reference = ast.node_view(child.children()[0]).unwrap();
                    assert_eq!(reference.kind(), &K::TermReference, "{marker}");
                    assert_eq!(reference.range(), child.range());
                    assert_eq!(reference.children().len(), 1);
                    let token = ast.node_view(reference.children()[0]).unwrap();
                    assert_eq!(token.range(), child.range());
                    assert_eq!(token.as_token().unwrap().text.as_ref(), &text[child.range().start..child.range().end]);
                    found.push((child.range().start, token.as_token().unwrap().text.as_ref()));
                }
            }
            pending.extend(parent.children().iter().rev().copied());
        }
        found.sort_by_key(|(start, _)| *start);
        assert_eq!(found.iter().map(|(_, word)| *word).collect::<Vec<_>>(), references, "{marker}");
        if root_kind == and {
            let (left, right) = rhs.split_once(" & ").unwrap();
            assert_eq!(root.child_views().map(|v| &text[v.range().start..v.range().end]).collect::<Vec<_>>(), [left, "&", right]);
        } else {
            assert_eq!(root.child_views().map(|v| &text[v.range().start..v.range().end]).collect::<Vec<_>>(), ["not", &rhs[4..]]);
        }
        if rhs == "p & (q or not r)" {
            let group = ast.node_view(root.children()[2]).unwrap();
            assert_eq!(group.kind(), &K::ParenthesizedFormula);
            let expression = ast.node_view(group.children()[1]).unwrap();
            let nested = ast.node_view(expression.children()[0]).unwrap();
            assert_eq!(nested.kind(), &K::BinaryFormula(B { connective: C::Or, repeated: false }));
            assert_eq!(nested.child_views().map(|v| &text[v.range().start..v.range().end]).collect::<Vec<_>>(), ["q", "or", "not r"]);
        }
    }
    for (name, rhs, root_kind) in [("term", "p", K::TermReference), ("term_group", "(p)", K::ParenthesizedTerm), ("call", "P(x)", K::ApplicationTerm), ("binder", "x |-> x", K::BinderExpression), ("next_init", "x = y", K::BuiltinPredicateApplication), ("next_group", "x = y", K::BuiltinPredicateApplication)] {
        let marker = format!("{name} := ");
        let start = text.find(&marker).unwrap();
        let owner = ast.node_views().filter_map(|v| v.as_variable_binding()).find(|v| v.range().start == start).unwrap();
        assert_eq!(owner.children().len(), 3);
        let payload = ast.node_view(owner.children()[2]).unwrap();
        assert_eq!(payload.kind(), if name.starts_with("next_") { &K::FormulaExpression } else { &K::TermExpression });
        assert_eq!(payload.range(), range(ast.source_id, start + marker.len(), start + marker.len() + rhs.len()));
        assert_eq!(ast.node_view(payload.children()[0]).unwrap().kind(), &root_kind);
    }
    for (name, segment_text, argument_kind) in [
        ("pair", "q,r local_pair", K::TermReference), ("trip", "q,r,s local_trip", K::TermReference),
        ("grouped_pair", "(q),r local_pair", K::ParenthesizedTerm), ("grouped_trip", "((q)),r,s local_trip", K::ParenthesizedTerm),
        ("negated", "q,r do not local_pair", K::TermReference), ("complex", "q,f(r) local_pair", K::ApplicationTerm),
        ("container", "q,[r,s] local_pair", K::ApplicationTerm), ("binder_arg", "q,(r,s) |-> r local_pair", K::BinderExpression),
    ] {
        let start = text.find(&format!("{name} := not ")).unwrap() + name.len() + " := not ".len();
        let segment = ast.node_views().find(|v| v.kind() == &K::PredicateSegment && v.range() == range(ast.source_id, start, start + segment_text.len())).unwrap();
        let head = segment.child_views().find(|v| v.kind() == &K::PredicateHead).unwrap();
        assert_eq!(&text[head.range().start..head.range().end], if name.ends_with("trip") { "local_trip" } else { "local_pair" });
        let terms = segment.child_views().filter(|v| v.kind() == &K::TermExpression).collect::<Vec<_>>();
        assert_eq!(terms.len(), if name.ends_with("trip") { 3 } else { 2 });
        let argument = if name.starts_with("grouped_") { terms[0] } else { *terms.last().unwrap() };
        assert_eq!(ast.node_view(argument.children()[0]).unwrap().kind(), &argument_kind);
        assert_eq!(segment.child_views().filter_map(|v| v.as_token().map(|t| t.text.as_ref())).collect::<Vec<_>>(), if name == "negated" { vec![",", "do", "not"] } else if name.ends_with("trip") { vec![",", ","] } else { vec![","] });
        let token = ast.token_views().find(|v| v.range() == head.range()).unwrap().as_token().unwrap();
        assert_eq!(token.kind, mizar_syntax::SurfaceTokenKind::UserSymbol);
    }
    for name in ["atomic", "nested_atomic", "binder_atom"] {
        let start = text.find(&format!("{name} := not ")).unwrap() + name.len() + " := not ".len();
        let atom = ast.node_views().find(|v| v.kind() == &K::BuiltinPredicateApplication && v.range().start == start).unwrap();
        let left = ast.node_view(atom.children()[0]).unwrap();
        assert_eq!(left.kind(), &K::TermExpression);
        assert_eq!(ast.node_view(left.children()[0]).unwrap().kind(), &K::ParenthesizedTerm);
    }
    for (marker, expected) in [
        ("var typed :=", ["var", "typed := p & q", "as", "expr of boolean", "by TypeOk", ";"].as_slice()),
        ("var typed_group :=", &["var", "typed_group := not (q)", "as", "expr of boolean", "proof thus thesis; end", ";"]),
        ("var init_tail :=", &["var", "init_tail := p & q", ",", "next_init := x = y", ";"]),
        ("var as_tail :=", &["var", "as_tail := p & q", ",", "next_as", "as", "expr of boolean", "proof thus thesis; end", ";"]),
        ("var empty_tail :=", &["var", "empty_tail := p & q", ",", "next_empty", ";"]),
        ("var many_tail :=", &["var", "many_tail := p & q", ",", "next_many", ",", "last_many := not r", ";"]),
        ("var group_tail :=", &["var", "group_tail := not (q)", ",", "next_group := x = y", ";"]),
        ("var nested_tail :=", &["var", "nested_tail := not ((q))", ",", "next_nested", "as", "expr of boolean", ";"]),
        ("return p & q by", &["return", "p & q", "by ReturnOk", ";"]),
        ("return not (q)", &["return", "not (q)", "proof thus thesis; end", ";"]),
    ] {
        let start = text.find(marker).unwrap();
        let owner = ast.node_views().find(|v| matches!(v.kind(), K::VariableDeclaration | K::ReturnStatement) && v.range().start == start).unwrap();
        assert_eq!(owner.child_views().map(|v| &text[v.range().start..v.range().end]).collect::<Vec<_>>(), expected, "{marker}");
        if expected.contains(&"as") {
            let parts = owner.child_views().collect::<Vec<_>>();
            let as_index = parts.iter().position(|v| v.as_token().is_some_and(|t| t.text.as_ref() == "as")).unwrap();
            assert_eq!(parts[as_index + 1].kind(), &K::TypeExpression);
            assert!(parts[..as_index].iter().filter(|v| v.kind() == &K::VariableBinding).all(|v| v.child_views().all(|c| c.kind() != &K::TypeExpression)));
        }
    }
    let list = ast.node_views().find(|v| v.kind() == &K::AlgorithmStatementList).unwrap();
    assert_eq!(list.children().len(), 35);
    assert!(list.child_views().all(|v| matches!(v.kind(), K::VariableDeclaration | K::AssignmentStatement | K::ReturnStatement)));
    assert_eq!(&text[ast.node_view(*list.children().last().unwrap()).unwrap().range().start..list.range().end], "var after_returns := not p;");
    for proof in ast.node_views().filter(|v| v.kind() == &K::ProofBlock) {
        assert_eq!(&text[proof.range().start..proof.range().end], "proof thus thesis; end");
        assert!(!ast.node_views().any(|v| v.kind() == &K::FormulaExpression && v.range().start < proof.range().start && v.range().end > proof.range().start));
    }
    let final_start = text.find("set after_boolean_operands = sentinel;").unwrap();
    assert!(ast.node_views().filter_map(|v| v.as_set_statement()).any(|v| v.range() == range(ast.source_id, final_start, text.trim_end().len())));
    let mut pending = vec![ast.node_views().find(|v| v.kind() == &K::CompilationUnit).unwrap().id()];
    let mut seen = std::collections::HashSet::new();
    let mut tokens = Vec::new();
    while let Some(id) = pending.pop() {
        assert!(seen.insert(id), "duplicate Boolean RHS source child {id:?}");
        let node = ast.node_view(id).unwrap();
        if node.as_token().is_some() { tokens.push(id); }
        pending.extend(node.children().iter().rev().copied());
    }
    assert_eq!(tokens, ast.token_views().map(|v| v.id()).collect::<Vec<_>>());
    let frontend = task257c4c1_frontend_output(&text, 161);
    assert!(frontend.diagnostics.is_empty());
    assert_eq!(frontend.ast.as_ref().unwrap().snapshot_text_with_trivia(), ast.snapshot_text_with_trivia());
    let repeated = task257c4c1_frontend_output(&text, 161);
    assert_eq!(frontend.cache_keys, repeated.cache_keys);
    assert_eq!(frontend.ast, repeated.ast);
    let token_key = &frontend.cache_keys.tokens;
    assert_eq!(token_key.version.as_ref(), "mizar-frontend/token-stream-cache-key/v6");
    let mut retained_token = token_key.clone();
    retained_token.version = "mizar-frontend/token-stream-cache-key/v4".into();
    assert_eq!(token_key.lexical_hash, retained_token.lexical_hash);
    assert_eq!(token_key.active_lexical_environment, retained_token.active_lexical_environment);
    assert_eq!(token_key.parser_context, retained_token.parser_context);
    assert_eq!(token_key.parser_lexing_plan, retained_token.parser_lexing_plan);
    assert_ne!(token_key.stable_hash(), retained_token.stable_hash());
    let current = frontend.cache_keys.ast.as_ref().unwrap();
    assert_eq!(current.parser_version.version.as_ref(), "mizar-parser/surface-ast-v30");
    let mut retained = current.clone();
    retained.parser_version = mizar_frontend::parsing::ParserCacheKeyVersion::new("mizar-parser/surface-ast-v28");
    assert_eq!(current.token_stream_hash, retained.token_stream_hash);
    assert_eq!(current.parser_inputs_hash, retained.parser_inputs_hash);
    assert_ne!(current.stable_hash(), retained.stable_hash());
    let bytes = ast.canonical_bytes().unwrap();
    let restored = mizar_syntax::SurfaceAst::from_canonical_bytes(&bytes, ast.source_id).unwrap();
    assert_eq!(restored.snapshot_text_with_trivia(), ast.snapshot_text_with_trivia());
}

#[test]
fn algorithm_boolean_operand_recovery_preserves_existing_owners_and_successors() {
    use mizar_frontend::orchestration::{DiagnosticCode, DiagnosticLocation};
    use mizar_syntax::{SurfaceFormulaBinaryOperator as B, SurfaceFormulaConnective as C, SurfaceFormulaPrefixOperator as P, SurfaceNodeKind as K};
    let config = step5c11_config();
    let plan = build_test_plan(&config).unwrap();
    let case = plan.cases.iter().find(|case| case.id.0 == "fail_parser_algorithm_boolean_operands_001").unwrap();
    let text = std::fs::read_to_string(&case.source_path).unwrap();
    let first = super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 162);
    assert_eq!(first.status, super::super::ParseOnlyCaseStatus::Passed, "{first:?}");
    assert_eq!(first, super::super::run_parse_only_case(&config.workspace_root, &config.workspace_root.join("tests"), case, 162));
    let output = super::super::formula_statement::step5c8_test_frontend(&text);
    assert_eq!(output.diagnostics.len(), 11, "{:?}", output.diagnostics);
    let ast = output.ast.unwrap();
    for (diagnostic, (marker, word, code, message)) in output.diagnostics.iter().zip([
        ("p & ;", ";", "malformed_formula_expression", "expected formula after connective"),
        ("not ;", ";", "malformed_formula_expression", "expected formula after `not`"),
        ("return (p & q;", ";", "malformed_formula_expression", "expected `)` to close formula delimiter"),
        ("missing_binding := p, ;", ";", "malformed_term_expression", "expected declaration binding after `,`"),
        ("const missing_const;", ";", "malformed_term_expression", "expected `:=` in const declaration binding"),
        ("missing_initializer := ;", ";", "malformed_term_expression", "expected initializer term after `:=`"),
        ("return not thesis;", "thesis", "malformed_formula_expression", "`thesis` is restricted to explicit computation inputs"),
        ("p := p & q as", "as", "malformed_term_expression", "unexpected token in assignment"),
        ("p := p & q,", ",", "malformed_term_expression", "unexpected token in assignment"),
        ("return p & q as", "as", "malformed_term_expression", "unexpected token in return statement"),
        ("return p & q,", ",", "malformed_term_expression", "unexpected token in return statement"),
    ]) {
        let start = text.find(marker).unwrap();
        let anchor = start + marker.rfind(word).unwrap();
        assert_eq!(diagnostic.code, DiagnosticCode::Syntax(code.into()));
        assert_eq!(diagnostic.message.as_ref(), message);
        assert_eq!(diagnostic.location, DiagnosticLocation::SourceRange(range(ast.source_id, anchor, anchor + word.len())));
        if marker.starts_with("return (") {
            assert_eq!(diagnostic.secondary, [mizar_session::SourceAnchor::Range(range(ast.source_id, start + 7, start + 8))]);
            assert_eq!(diagnostic.recovery_note.as_deref(), Some("insert `)` before continuing"));
        } else {
            assert!(diagnostic.secondary.is_empty());
            assert_eq!(diagnostic.recovery_note.as_deref(), Some(if code == "malformed_term_expression" { "repair the term expression before continuing" } else { "repair the formula expression before continuing" }));
        }
    }
    for (marker, rhs, root_kind, recovery_kind) in [
        ("missing_conjunction :=", "p &", K::BinaryFormula(B { connective: C::And, repeated: false }), SyntaxRecoveryKind::MissingFormula),
        ("missing_not :=", "not", K::PrefixFormula(P::Not), SyntaxRecoveryKind::MissingFormula),
        ("return (p & q", "(p & q", K::ParenthesizedFormula, SyntaxRecoveryKind::UnmatchedOpeningDelimiter),
    ] {
        let start = text.find(marker).unwrap();
        let owner = ast.node_views().find(|v| matches!(v.kind(), K::VariableBinding | K::ReturnStatement) && v.range().start == start).unwrap();
        let payload = owner.child_views().find(|v| v.kind() == &K::FormulaExpression).unwrap();
        let rhs_start = start + if marker.contains(":=") { marker.len() + 1 } else { "return ".len() };
        assert_eq!(payload.range(), range(ast.source_id, rhs_start, rhs_start + rhs.len()));
        let root = ast.node_view(payload.children()[0]).unwrap();
        assert_eq!(root.kind(), &root_kind);
        let recovery = ast.node_view(*root.children().last().unwrap()).unwrap();
        assert_eq!(recovery.as_recovery(), Some(recovery_kind));
        let anchor = start + text[start..].find(';').unwrap();
        assert_eq!(recovery.range(), range(ast.source_id, anchor, anchor));
        assert!(recovery.children().is_empty());
    }
    for (marker, skip) in [("p := p & q as", "as expr of boolean"), ("p := p & q,", ", forbidden_assignment"), ("return p & q as", "as expr of boolean"), ("return p & q,", ", forbidden_return")] {
        let start = text.find(marker).unwrap();
        let owner = ast.node_views().find(|v| matches!(v.kind(), K::AssignmentStatement | K::ReturnStatement) && v.range().start == start).unwrap();
        let parts = owner.child_views().collect::<Vec<_>>();
        let payload = parts.iter().find(|v| v.kind() == &K::FormulaExpression).unwrap();
        assert_eq!(&text[payload.range().start..payload.range().end], "p & q");
        let skipped = parts.iter().find(|v| v.as_recovery() == Some(SyntaxRecoveryKind::SkippedToken)).unwrap();
        assert_eq!(&text[skipped.range().start..skipped.range().end], skip);
        assert!(skipped.child_views().all(|v| v.as_token().is_some()));
        assert_eq!(parts.last().unwrap().as_token().unwrap().text.as_ref(), ";");
        assert_eq!(parts.last().unwrap().range().end, owner.range().end);
        assert!(ast.trivia().skipped_token_ranges().iter().any(|v| v.range == skipped.range()));
    }
    let start = text.find("var missing_binding").unwrap();
    let declaration = ast.node_views().find(|v| v.kind() == &K::VariableDeclaration && v.range().start == start).unwrap();
    assert_eq!(declaration.child_views().map(|v| &text[v.range().start..v.range().end]).collect::<Vec<_>>(), ["var", "missing_binding := p", ",", "", ";"]);
    let binding = ast.node_view(declaration.children()[3]).unwrap();
    assert_eq!(binding.kind(), &K::VariableBinding);
    assert_eq!(ast.node_view(binding.children()[0]).unwrap().as_recovery(), Some(SyntaxRecoveryKind::MissingTerm));
    for name in ["missing_const", "missing_initializer"] {
        let start = text.find(&format!("const {name}")).unwrap() + "const ".len();
        let binding = ast.node_views().filter_map(|v| v.as_variable_binding()).find(|v| v.range().start == start).unwrap();
        assert_eq!(ast.node_view(*binding.children().last().unwrap()).unwrap().as_recovery(), Some(SyntaxRecoveryKind::MissingTerm));
    }
    let start = text.find("return not thesis").unwrap();
    let returned = ast.node_views().filter_map(|v| v.as_return_statement()).find(|v| v.range().start == start).unwrap();
    assert!(!returned.is_recovered());
    let payload = ast.node_view(returned.children()[1]).unwrap();
    assert_eq!(&text[payload.range().start..payload.range().end], "not thesis");
    assert!(ast.node_views().any(|v| v.kind() == &K::FormulaConstant(mizar_syntax::SurfaceFormulaConstant::Thesis) && v.range().start == payload.range().start + 4));
    for name in ["after_conjunction", "after_not", "after_group", "after_binding", "after_const", "after_initializer", "after_thesis", "after_assignment_as", "after_assignment_comma", "after_return_as", "after_return_comma"] {
        let spelling = format!("{name} := p");
        let start = text.find(&spelling).unwrap();
        let binding = ast.node_views().filter_map(|v| v.as_variable_binding()).find(|v| v.range().start == start).unwrap();
        assert_eq!(binding.range(), range(ast.source_id, start, start + spelling.len()));
        assert!(!binding.is_recovered());
        let payload = ast.node_view(binding.children()[2]).unwrap();
        assert_eq!(payload.kind(), &K::TermExpression);
        assert_eq!(ast.node_view(payload.children()[0]).unwrap().kind(), &K::TermReference);
    }
    for (kind, count) in [(SyntaxRecoveryKind::MissingFormula, 2), (SyntaxRecoveryKind::UnmatchedOpeningDelimiter, 1), (SyntaxRecoveryKind::MissingTerm, 3), (SyntaxRecoveryKind::SkippedToken, 4)] {
        assert_eq!(ast.node_views().filter(|v| v.as_recovery() == Some(kind)).count(), count);
    }
    assert_eq!(ast.node_views().filter_map(|v| v.as_recovery()).count(), 10);
    assert_eq!(ast.trivia().skipped_token_ranges().len(), 4);
    assert_eq!(ast.node_views().find(|v| v.kind() == &K::AlgorithmStatementList).unwrap().children().len(), 22);
    let final_start = text.find("set after_boolean_failure = sentinel;").unwrap();
    assert!(ast.node_views().filter_map(|v| v.as_set_statement()).any(|v| v.range() == range(ast.source_id, final_start, text.trim_end().len()) && !v.is_recovered()));
    let mut pending = vec![ast.node_views().find(|v| v.kind() == &K::CompilationUnit).unwrap().id()];
    let mut seen = std::collections::HashSet::new();
    let mut tokens = Vec::new();
    while let Some(id) = pending.pop() {
        assert!(seen.insert(id), "duplicate recovered Boolean RHS source child {id:?}");
        let node = ast.node_view(id).unwrap();
        if node.as_token().is_some() { tokens.push(id); }
        pending.extend(node.children().iter().rev().copied());
    }
    assert_eq!(tokens, ast.token_views().map(|v| v.id()).collect::<Vec<_>>());
    let bytes = ast.canonical_bytes().unwrap();
    let restored = mizar_syntax::SurfaceAst::from_canonical_bytes(&bytes, ast.source_id).unwrap();
    assert_eq!(restored.snapshot_text_with_trivia(), ast.snapshot_text_with_trivia());
}

#[test]
fn algorithm_boolean_rhs_keeps_expr_source_but_consumers_refuse_its_profile() {
    use mizar_resolve::names::{SourceVariableScopeError, SourceVariableScopeResolver};
    use mizar_syntax::SurfaceNodeKind as K;
    let config = step5c11_config();
    let case = step5c14_state_case();
    let base = concat!(
        "definition\n  let p,q be expr of boolean;\n",
        "  algorithm rhs(p,q) -> expr of boolean\n  do\n",
        "    var local := p;\n    local := p;\n    return p;\n",
        "    return p;\n  end;\nend;\n",
    );
    let object = "definition let x be object; algorithm rhs(x) -> object do var local := x; local := x; return x; end; end;";
    for (selected, text) in [
        (None, object.to_owned()),
        (None, base.to_owned()), // The unchanged term RHS already has an unsupported expr profile.
        (Some(0), base.replace("var local := p;", "var local := not p;")),
        (Some(1), base.replace("\n    local := p;", "\n    local := p & q;")),
        (Some(2), base.replacen("return p;", "return (p) & q;", 1)),
    ] {
        let expr_source = text.contains("expr of boolean");
        let frontend = super::super::formula_statement::step5c8_test_frontend(&text);
        assert!(frontend.diagnostics.is_empty(), "{selected:?}: {:?}", frontend.diagnostics);
        let ast = frontend.ast.as_ref().unwrap();
        assert!(ast.node_views().all(|v| !v.is_recovered() && v.as_recovery().is_none()));
        assert!(ast.trivia().skipped_token_ranges().is_empty());
        let body = ast.node_views().find(|v| v.kind() == &K::AlgorithmBody).unwrap();
        assert_eq!(body.children().len(), 3);
        assert_eq!(body.child_views().next().unwrap().as_token().unwrap().text.as_ref(), "do");
        assert_eq!(body.child_views().last().unwrap().as_token().unwrap().text.as_ref(), "end");
        assert_eq!(ast.node_view(body.children()[1]).unwrap().kind(), &K::AlgorithmStatementList);
        let statements = ast.node_view(body.children()[1]).unwrap().child_views().collect::<Vec<_>>();
        let kinds = [&K::VariableDeclaration, &K::AssignmentStatement, &K::ReturnStatement, &K::ReturnStatement];
        assert_eq!(statements.iter().map(|v| v.kind()).collect::<Vec<_>>(), kinds[..if expr_source { 4 } else { 3 }]);
        for statement in &statements {
            assert_eq!(statement.child_views().last().unwrap().as_token().unwrap().text.as_ref(), ";");
        }
        assert_eq!(statements.last().unwrap().range().start, text.rfind(if expr_source { "return p;" } else { "return x;" }).unwrap());
        if expr_source {
            let parameter = ast.node_views().find(|v| v.kind() == &K::DefinitionParameter).unwrap();
            assert_eq!(&text[parameter.range().start..parameter.range().end], "let p,q be expr of boolean;");
            let params = ast.node_views().find(|v| v.kind() == &K::AlgorithmParameters).unwrap();
            assert_eq!(&text[params.range().start..params.range().end], "(p,q)");
            assert_eq!(ast.node_views().filter(|v| v.kind() == &K::TypeExpression && &text[v.range().start..v.range().end] == "expr of boolean").count(), 2);
        }
        for (index, kind) in [K::VariableBinding, K::AssignmentStatement, K::ReturnStatement].into_iter().enumerate() {
            let owner = ast.node_views().find(|v| v.kind() == &kind).unwrap();
            let rhs = owner.child_views().filter(|v| matches!(v.kind(), K::TermExpression | K::FormulaExpression)).collect::<Vec<_>>();
            assert_eq!(rhs.len(), 1);
            let rhs = rhs[0];
            let expected = if selected == Some(index) { ["not p", "p & q", "(p) & q"][index] } else if expr_source { "p" } else { "x" };
            assert_eq!(&text[rhs.range().start..rhs.range().end], expected);
            assert_eq!(rhs.kind(), if selected == Some(index) { &K::FormulaExpression } else { &K::TermExpression });
            assert_eq!(rhs.children().len(), 1);
            if selected != Some(index) { continue; }
            let root = ast.node_view(rhs.children()[0]).unwrap();
            let operands = ast.node_views().filter(|v| v.kind() == &K::TermExpression && v.range().start >= rhs.range().start && v.range().end <= rhs.range().end).collect::<Vec<_>>();
            let names = expected.char_indices().filter(|(_, ch)| matches!(*ch, 'p' | 'q')).collect::<Vec<_>>();
            assert_eq!(operands.len(), names.len());
            for (operand, (offset, name)) in operands.iter().zip(names) {
                assert_eq!((operand.range().start, operand.range().end), (rhs.range().start + offset, rhs.range().start + offset + 1));
                assert_eq!(operand.children().len(), 1);
                let reference = ast.node_view(operand.children()[0]).unwrap();
                assert_eq!(reference.kind(), &K::TermReference);
                assert_eq!(reference.range(), operand.range());
                assert_eq!(reference.children().len(), 1);
                let token = ast.node_view(reference.children()[0]).unwrap();
                assert_eq!(token.range(), reference.range());
                assert_eq!(token.as_token().unwrap().text.as_ref(), name.to_string());
            }
            assert_eq!(root.children().last(), Some(&operands.last().unwrap().id()));
            if index == 0 {
                assert_eq!(root.kind(), &K::PrefixFormula(mizar_syntax::SurfaceFormulaPrefixOperator::Not));
                assert_eq!(root.children().len(), 2);
            } else {
                assert_eq!(root.kind(), &K::BinaryFormula(mizar_syntax::SurfaceFormulaBinaryOperator { connective: mizar_syntax::SurfaceFormulaConnective::And, repeated: false }));
                assert_eq!(root.children().len(), 3);
                if index == 1 { assert_eq!(root.children()[0], operands[0].id()); }
                else {
                    let group = ast.node_view(root.children()[0]).unwrap();
                    assert_eq!(group.kind(), &K::ParenthesizedFormula);
                    assert_eq!(group.child_views().map(|v| &text[v.range().start..v.range().end]).collect::<Vec<_>>(), ["(", "p", ")"]);
                    let inner = ast.node_view(group.children()[1]).unwrap();
                    assert_eq!(inner.kind(), &K::FormulaExpression);
                    assert_eq!(inner.children(), &[operands[0].id()]);
                }
            }
        }
        assert!(!ast.node_views().any(|v| matches!(v.kind(), K::PredicateApplication | K::InlinePredicateApplication | K::MatchCase)));
        let mut pending = vec![ast.node_views().find(|v| v.kind() == &K::CompilationUnit).unwrap().id()];
        let mut seen = std::collections::HashSet::new();
        let mut tokens = Vec::new();
        while let Some(id) = pending.pop() {
            assert!(seen.insert(id), "duplicate RHS source child {id:?}");
            let node = ast.node_view(id).unwrap();
            if node.as_token().is_some() { tokens.push(id); }
            pending.extend(node.children().iter().rev().copied());
        }
        assert_eq!(tokens, ast.token_views().map(|v| v.id()).collect::<Vec<_>>());
        let (source, typed, symbols) = super::super::source_registration_inputs(&config.workspace_root, &case, frontend).unwrap();
        let scope = SourceVariableScopeResolver::resolve_algorithm_occurrences(&source, &symbols);
        let checked = mizar_checker::type_checker::check_source_algorithm_types(&source, &typed, &symbols);
        if expr_source {
            // Both consumers require object formals/results and refuse before inspecting these RHSs.
            assert_eq!(scope.unwrap_err(), SourceVariableScopeError::InvalidShape);
            assert_eq!(checked.unwrap_err(), "algorithms.unsupported_source_types");
        } else {
            // This supported object/Core control validates the harness only.
            scope.unwrap();
            assert_eq!(mizar_core::elaborator::lower_source_algorithms(&checked.unwrap()).unwrap().algorithms().len(), 1);
        }
    }
}

#[test]
fn algorithm_boolean_expr_targets_preserve_identifier_and_symbol_roles() {
    use mizar_syntax::{SurfaceNodeKind as K, SurfaceTokenKind as T};
    for (role, text) in [
        ("term", "definition let boolean be object; algorithm f(boolean) -> object do var value := g[boolean](boolean); return boolean; end; end;"),
        ("symbol", "definition mode RegisteredBoolean: boolean is object; let p be expr of boolean; algorithm f(p) -> expr of boolean do return p; end; end;"),
        ("qualified", "definition mode RegisteredType: T is object; let p be expr of boolean.T; algorithm f(p) -> object do return p; end; end;"),
        ("raw", "definition let p be expr of boolean; algorithm f(p) -> expr of boolean do return p; end; end;"),
    ] {
        let output = super::super::formula_statement::step5c8_test_frontend(text);
        assert!(output.diagnostics.is_empty(), "{role}: {:?}", output.diagnostics);
        let ast = output.ast.unwrap();
        assert!(ast.node_views().all(|v| !v.is_recovered()));
        if role == "term" {
            let arguments = ast.node_views().find(|v| v.kind() == &K::TemplateArguments).unwrap();
            let wrapper = arguments.child_views().find(|v| v.kind() == &K::TemplateArgument).unwrap();
            assert_eq!(wrapper.children().len(), 1);
            let argument = ast.node_view(wrapper.children()[0]).unwrap();
            assert_eq!(argument.kind(), &K::TermExpression);
            assert_eq!(&text[argument.range().start..argument.range().end], "boolean");
            assert!(ast.token_views().filter(|v| v.as_token().unwrap().text.as_ref() == "boolean").all(|v| v.as_token().unwrap().kind == T::Identifier));
            continue;
        }
        let outer = ast.node_views().find(|v| v.kind() == &K::TypeHead && text[v.range().start..v.range().end].starts_with("expr of ")).unwrap();
        let parts = outer.child_views().collect::<Vec<_>>();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].as_token().unwrap().text.as_ref(), "expr");
        assert_eq!(parts[1].as_token().unwrap().text.as_ref(), "of");
        assert_eq!(parts[2].kind(), &K::TypeExpression);
        let head = ast.node_view(parts[2].children()[0]).unwrap();
        assert_eq!(head.kind(), &K::TypeHead);
        assert_eq!(head.range(), parts[2].range());
        assert_eq!(head.children().len(), 1);
        let leaf = ast.node_view(head.children()[0]).unwrap();
        if role == "raw" {
            assert_eq!(leaf.as_token().unwrap().kind, T::Identifier);
            assert_eq!(leaf.as_token().unwrap().text.as_ref(), "boolean");
            assert_eq!(leaf.range(), head.range());
        } else {
            assert_eq!(leaf.kind(), &K::QualifiedSymbol);
            assert_eq!(&text[leaf.range().start..leaf.range().end], if role == "symbol" { "boolean" } else { "boolean.T" });
            assert!(ast.token_views().any(|v| v.as_token().unwrap().kind == T::UserSymbol && v.range().start >= head.range().start && v.range().end <= head.range().end));
        }
    }
}

#[test]
fn algorithm_boolean_predicate_commas_do_not_introduce_lexical_bindings() {
    use mizar_frontend::lexing::BindingShapeKind as B;
    let text = concat!(
        "definition let x,y,z be object; pred Pair: x,y local_pair means x = y; ",
        "pred Trip: x,y,z local_trip means x = y; algorithm f(x,y,z) -> object do ",
        "var a,b as object; var c := x, d, e := y; const k := x, l := y; ",
        "var pair_result := not x,y local_pair; var trip_result := not x,y,z local_trip; ",
        "var grouped := not (x),y local_pair; return x; end; end;",
    );
    let output = task257c4c1_frontend_output(text, 163);
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let ast = output.ast.as_ref().unwrap();
    assert!(ast.node_views().all(|v| !v.is_recovered()));
    let bindings = output.tokens.scope_view.frames.iter().flat_map(|frame| &frame.bindings)
        .filter(|binding| matches!(binding.kind, B::Var | B::Const)).collect::<Vec<_>>();
    assert_eq!(bindings.iter().map(|binding| binding.spelling.as_ref()).collect::<Vec<_>>(), ["a", "b", "c", "d", "e", "k", "l", "pair_result", "trip_result", "grouped"]);
    for binding in bindings {
        assert_eq!(&text[binding.introduced_at.start..binding.introduced_at.end], binding.spelling.as_ref());
        assert_eq!(binding.introduced_at.source_id, ast.source_id);
    }
}
