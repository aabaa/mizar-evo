//! Checked framing shared by stage storage and canonical payloads.

#[cfg(test)]
thread_local! {
    static STORAGE_PRODUCER_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(super) fn record_storage_producer_call() {
    STORAGE_PRODUCER_CALLS.with(|calls| calls.set(calls.get() + 1));
}

pub(super) fn checked_size(domain: &[u8], fields: &[&[u8]], limit: usize) -> Option<usize> {
    let mut size = domain.len();
    for field in fields {
        u64::try_from(field.len()).ok()?;
        size = size.checked_add(8)?.checked_add(field.len())?;
        if size > limit {
            return None;
        }
    }
    Some(size)
}

pub(super) fn encode(domain: &[u8], fields: &[&[u8]], limit: usize) -> Option<Vec<u8>> {
    let size = checked_size(domain, fields, limit)?;
    let mut bytes = Vec::with_capacity(size);
    bytes.extend_from_slice(domain);
    for field in fields {
        let length = u64::try_from(field.len()).ok()?;
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(field);
    }
    Some(bytes)
}

pub(super) fn decode<'a, const N: usize>(
    bytes: &'a [u8],
    domain: &[u8],
    limit: usize,
) -> Option<[&'a [u8]; N]> {
    if bytes.len() > limit {
        return None;
    }
    let mut remaining = bytes.strip_prefix(domain)?;
    let mut fields = [&[][..]; N];
    for field in &mut fields {
        let length = remaining
            .get(..8)
            .and_then(|bytes| <[u8; 8]>::try_from(bytes).ok())
            .map(u64::from_le_bytes)
            .and_then(|length| usize::try_from(length).ok())?;
        remaining = &remaining[8..];
        *field = remaining.get(..length)?;
        remaining = &remaining[length..];
    }
    remaining.is_empty().then_some(fields)
}

#[cfg(test)]
mod tests {
    use super::{checked_size, decode, encode};
    use crate::frontend_adapter::*;

    fn assert_retained_stage<T: Clone + std::fmt::Debug + PartialEq + Send + Sync + 'static>(
        snapshot: mizar_session::BuildSnapshotId,
        stage: &str,
        expected: &T,
        private_frame: impl Fn() -> Option<Vec<u8>>,
        public_encode: impl Fn() -> Result<Option<Vec<u8>>, String>,
        public_decode: impl Fn(&[u8]) -> Result<Option<T>, String>,
    ) {
        use mizar_ir::{
            identity::{OutputIdentityInput, SnapshotHandleRegistry},
            storage::{
                AllocateSlotInput, IrStorageService, SealCanonicalOutputInput, StoragePlacement,
                StoragePolicy,
            },
        };
        let calls = || super::STORAGE_PRODUCER_CALLS.with(std::cell::Cell::get);
        let before = calls();
        let bytes = public_encode().unwrap().unwrap();
        // Resolver codecs run in their owner crate, outside the Driver observation hook.
        if stage != "ModuleResolve" {
            assert!(calls() > before, "{stage}: public encoding runs producers");
        }
        let before = calls();
        assert_eq!(public_decode(&bytes).unwrap().as_ref(), Some(expected));
        if stage != "ModuleResolve" {
            assert!(
                calls() > before,
                "{stage}: standalone replay runs producers"
            );
        }
        let before = calls();
        for threshold in [usize::MAX, 0] {
            let storage =
                IrStorageService::with_policy(StoragePolicy::with_blob_spill_threshold(threshold));
            let phase = IrPipelinePhase::new(stage);
            let work_unit = IrWorkUnit::new("alpha:main");
            let output_kind = OutputKind::new(stage);
            let registry = SnapshotHandleRegistry::new();
            registry.register_snapshot(snapshot);
            let lineage = registry
                .register_output(OutputIdentityInput {
                    snapshot,
                    phase: phase.clone(),
                    work_unit: work_unit.clone(),
                    output_kind: output_kind.clone(),
                    content_hash: Hash::from_bytes([1; 32]),
                    side_table_hash: Hash::from_bytes([2; 32]),
                    parents: vec![],
                    named_input_hashes: vec![],
                })
                .unwrap();
            let decoder = publication::retained_native_decoder(&bytes, expected);
            let mut changed = bytes.clone();
            *changed.last_mut().unwrap() ^= 1;
            assert!(decoder.decode(&changed).is_err(), "{stage}: exact bytes");
            let handle = storage
                .seal_canonical(SealCanonicalOutputInput {
                    slot: storage.allocate(AllocateSlotInput {
                        snapshot,
                        phase,
                        work_unit,
                        output_kind,
                        schema_version: SchemaVersion::new(1),
                    }),
                    lineage,
                    side_tables: IrSideTables::default(),
                    payload: expected.clone(),
                    canonical_bytes: private_frame().unwrap(),
                    decode: decoder,
                })
                .unwrap();
            assert_eq!(
                handle.placement() == &StoragePlacement::Resident,
                threshold != 0,
                "{stage}: requested placement"
            );
            for _ in 0..3 {
                assert_eq!(private_frame().unwrap(), bytes, "{stage}: compatible bytes");
                assert_eq!(storage.get(&handle).unwrap().as_ref(), expected);
            }
        }
        assert_eq!(calls(), before, "{stage}: storage never runs producers");
    }

    #[test]
    fn genuine_theorem_storage_retains_outputs_without_replay() {
        use mizar_checker::type_checker::DeclarationChecker;
        use mizar_frontend::lexical_env::*;
        use mizar_resolve::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
        use mizar_session::{InMemorySessionIdAllocator, ModulePath, SnapshotRegistry};

        struct EmptyProvider;
        impl LexicalSummaryProvider for EmptyProvider {
            fn resolve_imports(
                &self,
                _: &LexicalEnvironmentRequest<'_>,
            ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
                Ok(ResolvedImports {
                    imports: vec![],
                    summaries: vec![],
                    diagnostics: vec![],
                })
            }
        }
        let fixture = ImportedFixture::new();
        std::fs::write(
            fixture.root.join("alpha/src/main.miz"),
            "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;",
        )
        .unwrap();
        let ids = InMemorySessionIdAllocator::new();
        let snapshots = SnapshotRegistry::new();
        let (session, _) = fixture.capture(&ids, &snapshots);
        let snapshot = session.captured().snapshot().id;
        let (_, loaded, _) = session
            .captured()
            .native_sources()
            .unwrap()
            .iter()
            .find(|(_, source, _)| source.module_path == ModulePath::new("main"))
            .unwrap();
        let frontend = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(fixture.root.join("alpha"))),
            EmptyProvider,
            MizarParserSeam,
        )
        .run_loaded(source_unit_from_loaded(
            loaded.clone(),
            "src/main.miz".into(),
        ))
        .unwrap();
        assert!(frontend.diagnostics.is_empty());
        let ast = frontend.ast.as_ref().unwrap();
        let module = mizar_resolve::resolved_ast::ModuleId::new(
            PackageId::new("alpha"),
            ModulePath::new("main"),
        );
        let (arena, env) =
            mizar_resolve::symbols::source_theorem_module_original_inputs(ast, &module)
                .unwrap()
                .unwrap();
        let scope = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(ast, &module, &env),
        )
        .unwrap();
        let typed = DeclarationChecker::check_source_theorem_equalities_with_typed_declarations(
            &arena, &env, &scope,
        )
        .unwrap()
        .2;
        assert_retained_stage(
            snapshot,
            "TypedAst",
            &typed,
            || checking::native_theorem_typed_ast_storage_framing(ast, &module),
            || native_theorem_typed_ast_storage_bytes(ast, &module, &typed),
            |bytes| native_theorem_typed_ast_from_storage_bytes(bytes, ast.source_id, &module),
        );
        let module_pair =
            mizar_resolve::symbols::source_theorem_module_candidates(ast, &arena, &env)
                .unwrap()
                .unwrap();
        assert_retained_stage(
            snapshot,
            "ModuleResolve",
            &module_pair,
            || {
                publication::native_source_storage_framing(
                    ast,
                    &module,
                    b"mizar-resolve/source-theorem-module-storage/v1\0",
                )
            },
            || {
                mizar_resolve::symbols::source_theorem_module_candidates_canonical_bytes(
                    ast, &module,
                )
            },
            |bytes| {
                Ok(
                    mizar_resolve::symbols::source_theorem_module_candidates_from_canonical_bytes(
                        bytes,
                        ast.source_id,
                        &module,
                    ),
                )
            },
        );
        let closure = mizar_checker::type_checker::check_source_theorem_registration_closure(
            &arena, &env, &scope, &typed,
        )
        .unwrap();
        assert_retained_stage(
            snapshot,
            "RegistrationClosure",
            &closure,
            || {
                checking::native_theorem_registration_closure_storage_framing(
                    ast, &module, &closure,
                )
            },
            || native_theorem_registration_closure_storage_bytes(ast, &module, &closure),
            |bytes| {
                native_theorem_registration_closure_from_storage_bytes(
                    bytes,
                    ast.source_id,
                    &module,
                )
            },
        );
        let metadata =
            mizar_checker::type_checker::check_source_theorem_metadata(&arena, &env, &scope)
                .unwrap();
        assert_retained_stage(
            snapshot,
            "Metadata",
            &metadata,
            || checking::native_theorem_metadata_storage_framing(ast, &module),
            || native_theorem_metadata_storage_bytes(ast, &module, &metadata),
            |bytes| native_theorem_metadata_from_storage_bytes(bytes, ast.source_id, &module),
        );
        let (proof_scope, labels, resolved) =
            mizar_resolve::symbols::source_proof_inputs(&arena, &env).unwrap();
        let check =
            mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
                &arena,
                &metadata.2,
                &proof_scope,
                &env,
                &labels,
                &resolved,
                None,
            )
            .unwrap();
        let core = mizar_core::elaborator::lower_source_theorem_skeletons(&check, None).unwrap();
        assert_retained_stage(
            snapshot,
            "Core",
            &core,
            || core::native_theorem_core_storage_framing(ast, &module),
            || native_theorem_core_storage_bytes(ast, &module, &core),
            |bytes| native_theorem_core_from_storage_bytes(bytes, ast.source_id, &module),
        );
        let core_bytes = core::native_theorem_core_storage_framing(ast, &module).unwrap();
        let flow = mizar_core::control_flow::build_control_flow_ir(&core);
        let handoff = mizar_core::control_flow::build_obligation_seed_handoff(&core, &flow);
        let preparation = (flow, handoff);
        assert_retained_stage(
            snapshot,
            "Preparation",
            &preparation,
            || core::native_theorem_preparation_storage_framing(&core_bytes),
            || native_theorem_preparation_storage_bytes(ast, &module, &core, &preparation),
            |bytes| native_theorem_preparation_from_storage_bytes(bytes, ast.source_id, &module),
        );
        let generation = mizar_vc::vc_ir::GenerationSchemaVersion::new("retained-generation");
        let schema = mizar_vc::vc_ir::VcSchemaVersion::new("retained-vc");
        let vcs =
            mizar_vc::generator::generate_source_theorem_vcs(&core, snapshot, &generation, &schema)
                .unwrap();
        assert_retained_stage(
            snapshot,
            "VC",
            &vcs,
            || vc::native_theorem_vc_storage_framing(&core_bytes, &generation, &schema),
            || native_theorem_vc_storage_bytes(ast, &module, &core, &vcs, snapshot, &generation),
            |bytes| native_theorem_vc_from_storage_bytes(bytes, ast.source_id, &module, snapshot),
        );
        let policy = mizar_vc::discharge::DischargePolicy {
            computation_limit: mizar_vc::discharge::ComputationLimit {
                policy: mizar_vc::vc_ir::PolicyKey::new("retained-reflexivity"),
                max_steps: 64,
            },
        };
        let discharge_input = || mizar_vc::discharge::DischargeInput {
            vc_set: &vcs,
            policy: &policy,
        };
        let discharge = mizar_vc::discharge::try_discharge(discharge_input()).unwrap();
        let vc_bytes =
            vc::native_theorem_vc_storage_framing(&core_bytes, &generation, &schema).unwrap();
        assert_retained_stage(
            snapshot,
            "Discharge",
            &discharge,
            || vc::native_theorem_discharge_storage_framing(&vc_bytes, &policy),
            || {
                native_theorem_discharge_storage_bytes(
                    ast,
                    &module,
                    &core,
                    discharge_input(),
                    &discharge,
                    &generation,
                )
            },
            |bytes| {
                native_theorem_discharge_from_storage_bytes(
                    bytes,
                    ast.source_id,
                    &module,
                    snapshot,
                    &policy,
                )
            },
        );
        use mizar_atp::problem::*;
        let profile = LogicProfile::try_new(
            "retained-native",
            LogicFragment::Fof,
            EqualitySupport::Supported,
            QuantifierPolicy::FirstOrder,
            SoftTypeStrategy::ScopedGuardPredicates,
            NativePropertySupport::Supported,
            [ConcreteFormat::Tptp].into_iter().collect(),
        )
        .unwrap();
        let id = mizar_vc::vc_ir::VcId::new(0);
        let vc_context = (snapshot, &generation, &schema, id);
        let atp_context = (&policy, &profile, ConcreteFormat::Tptp);
        let candidate = mizar_atp::backend::build_source_theorem_candidate_inputs(
            &core,
            &vcs,
            id,
            &discharge,
            &policy,
            profile.clone(),
            ConcreteFormat::Tptp,
        )
        .unwrap();
        assert_retained_stage(
            snapshot,
            "Candidate",
            &candidate,
            || {
                candidate::native_theorem_candidate_storage_framing(
                    &core_bytes,
                    vc_context,
                    atp_context,
                )
            },
            || {
                native_theorem_candidate_storage_bytes(
                    ast,
                    &module,
                    &core,
                    vc_context,
                    atp_context,
                    &candidate,
                )
            },
            |bytes| {
                native_theorem_candidate_from_storage_bytes(bytes, ast.source_id, &module, snapshot)
            },
        );
        let verifier = mizar_proof::policy::VerifierPolicy::default();
        let (checked_core, checked_vcs, checked_discharge, encoded, evidence, result, decision) =
            mizar_proof::status::check_source_theorem_candidate(
                &arena,
                &check,
                &env,
                snapshot,
                id,
                (&generation, &schema, profile.clone(), ConcreteFormat::Tptp),
                (&policy, &verifier),
            )
            .unwrap();
        assert_eq!(
            (checked_core, checked_vcs, checked_discharge),
            (core.clone(), vcs, discharge)
        );
        assert_eq!((encoded, evidence), candidate);
        let checked = (result, decision);
        let candidate_bytes = candidate::native_theorem_candidate_storage_framing(
            &core_bytes,
            vc_context,
            atp_context,
        )
        .unwrap();
        assert_retained_stage(
            snapshot,
            "CandidateCheck",
            &checked,
            || {
                candidate::native_theorem_candidate_check_storage_framing(
                    &candidate_bytes,
                    &verifier,
                )
            },
            || {
                native_theorem_candidate_check_storage_bytes(
                    ast,
                    &module,
                    &core,
                    vc_context,
                    atp_context,
                    &verifier,
                    (&candidate, &checked),
                )
            },
            |bytes| {
                native_theorem_candidate_check_from_storage_bytes(
                    bytes,
                    ast,
                    &module,
                    vc_context,
                    atp_context,
                    &verifier,
                )
            },
        );
    }

    #[test]
    fn encoding_matches_literal_little_endian_frames() {
        let expected = [
            b'F', 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c',
        ];
        assert_eq!(
            encode(b"F", &[b"", b"abc"], expected.len()),
            Some(expected.to_vec())
        );
    }

    #[test]
    fn decoding_accepts_literal_frame_at_limit_and_rejects_over_limit() {
        let frame = [
            b'F', 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c',
        ];
        assert_eq!(
            decode::<2>(&frame, b"F", frame.len()),
            Some([&b""[..], &b"abc"[..]])
        );
        assert_eq!(decode::<2>(&frame, b"F", frame.len() - 1), None);
    }

    #[test]
    fn malformed_frames_are_rejected() {
        let wrong_domain = *b"X";
        let truncated_length = [b'F', 0, 0, 0];
        let truncated_body = [b'F', 3, 0, 0, 0, 0, 0, 0, 0, b'a', b'b'];
        let overflowing_length = [b'F', 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
        let trailing_data = [b'F', 0, 0, 0, 0, 0, 0, 0, 0, b'x'];

        assert_eq!(decode::<1>(&wrong_domain, b"F", 1), None);
        assert_eq!(
            decode::<1>(&truncated_length, b"F", truncated_length.len()),
            None
        );
        assert_eq!(
            decode::<1>(&truncated_body, b"F", truncated_body.len()),
            None
        );
        assert_eq!(
            decode::<1>(&overflowing_length, b"F", overflowing_length.len()),
            None
        );
        assert_eq!(decode::<1>(&trailing_data, b"F", trailing_data.len()), None);
    }

    #[test]
    fn encoding_rejects_frames_over_the_caller_limit() {
        assert_eq!(checked_size(b"F", &[b"abc"], 11), None);
        assert_eq!(checked_size(b"F", &[b"abc"], 12), Some(12));
        assert_eq!(encode(b"F", &[b"abc"], 11), None);
        assert_eq!(
            encode(b"F", &[b"abc"], 12),
            Some(vec![b'F', 3, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c',])
        );
    }
}
