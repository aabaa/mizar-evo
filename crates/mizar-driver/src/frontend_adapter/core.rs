use super::*;

impl<'a> crate::registry::SourceLoadInputs<'a> {
    /// Lowers genuine theorem Core after whole metadata replay against captured source.
    pub fn native_theorem_core_with_metadata_parent(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
    ) -> Result<Option<mizar_core::core_ir::CoreIr>, String> {
        Ok(self
            .native_theorem_core_retrieval_inputs(input, publisher, false)?
            .map(|(core, _, _, _)| core))
    }

    /// Retrieves owner-rechecked terms from the current authenticated theorem products.
    /// Returns `None` when complete supported typing is unavailable. IDs belong only
    /// to this replayed owner; exact candidates are persisted, other relations scan.
    pub fn native_theorem_term_candidates_with_metadata_parent(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
        query: mizar_core::core_ir::CoreTermId,
        relation: mizar_core::binder_normalization::TermRelation,
        visible: &std::collections::BTreeSet<mizar_core::core_ir::CoreTermId>,
    ) -> Result<Option<Vec<mizar_core::core_ir::CoreTermId>>, String> {
        use mizar_artifact::store::{CanonicalJson, PublishedArtifactPath};
        use mizar_cache::library_index::{LibraryIndexRow, LibraryIndexSegment, LibraryKey};
        use mizar_core::{
            binder_normalization::{TermBank, TermRelation},
            core_ir::{CoreTermId, CoreTermKind},
        };
        let Some((core, Some(context), types, term_types)) =
            self.native_theorem_core_retrieval_inputs(input, publisher, true)?
        else {
            return Ok(None);
        };
        let Some((_, term)) = core.terms().iter().next() else {
            return Ok(None);
        };
        let bank = match TermBank::new(&core, &context, &types, &term_types, &term.source) {
            Ok(bank) => bank,
            Err(_) => return Ok(None),
        };
        // Validate every requested root before allowing the index to narrow it.
        if relation != TermRelation::Exact {
            return bank
                .query(query, relation, visible)
                .map(Some)
                .map_err(|error| format!("{error:?}"));
        }
        let representative = bank
            .representative(query)
            .map_err(|error| format!("{error:?}"))?;
        for root in visible {
            bank.representative(*root)
                .map_err(|error| format!("{error:?}"))?;
        }
        let origin = format!("{:?}", core.module_id());
        let rows = core
            .terms()
            .iter()
            .map(|(id, term)| {
                let mut keys = vec![
                    LibraryKey::Structure(
                        bank.representative(id)
                            .map_err(|error| format!("{error:?}"))?
                            .index()
                            .to_string(),
                    ),
                    LibraryKey::Type(term_types[&id].index().to_string()),
                ];
                let symbol = match &term.kind {
                    CoreTermKind::Const(symbol)
                    | CoreTermKind::Apply {
                        functor: symbol, ..
                    }
                    | CoreTermKind::Select {
                        selector: symbol, ..
                    } => Some(symbol),
                    _ => None,
                };
                if let Some(symbol) = symbol {
                    keys.push(LibraryKey::Symbol(symbol.fqn().as_str().to_owned()));
                }
                Ok(LibraryIndexRow {
                    origin: origin.clone(),
                    occurrence: id.index() as u64,
                    keys,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        // Local IDs are meaningful only under this full, freshly replayed owner binding.
        let binding = CanonicalJson::string(
            mizar_session::hash_text(&format!(
                "theorem-term-bank-v1/{:?}/{:?}/{:?}/{:?}/{:?}",
                self.snapshot, core, context, types, term_types
            ))
            .to_lower_hex(),
        );
        let path = PublishedArtifactPath::new(format!(
            ".mizar-cache/library/typed-terms-{}.bin",
            input.identities().input_hash().to_lower_hex()
        ))
        .map_err(|error| format!("{error:?}"))?;
        let (index, _) = LibraryIndexSegment::read_or_build(
            std::path::Path::new(self.snapshot.workspace_root.as_str()),
            &path,
            binding,
            rows,
        );
        let candidates = index
            .query(
                &LibraryKey::Structure(representative.index().to_string()),
                &std::collections::BTreeSet::from([origin]),
            )
            .into_iter()
            .filter_map(|row| {
                let id = CoreTermId::new(usize::try_from(row.occurrence).ok()?);
                visible.contains(&id).then_some(id)
            })
            .collect();
        bank.query(query, relation, &candidates)
            .map(Some)
            .map_err(|error| format!("{error:?}"))
    }

    #[expect(
        clippy::type_complexity,
        reason = "Returns authenticated owner products without a single-use holder"
    )]
    fn native_theorem_core_retrieval_inputs(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
        with_types: bool,
    ) -> Result<
        Option<(
            mizar_core::core_ir::CoreIr,
            Option<mizar_core::binder_normalization::BinderContext>,
            mizar_checker::type_checker::NormalizedTypeTable,
            std::collections::BTreeMap<
                mizar_core::core_ir::CoreTermId,
                mizar_checker::typed_ast::NormalizedTypeId,
            >,
        )>,
        String,
    > {
        if input.snapshot != self.snapshot.id {
            return Err("native theorem metadata Core snapshot mismatch".to_owned());
        }
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem metadata Core requires a module".to_owned());
        };
        let version = unique(self.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        }))
        .ok_or_else(|| "native theorem metadata Core requires one captured source".to_owned())?;
        let source_key = source_input_hash(version);
        if input.identities().input_hash() != source_key
            || !input.identities().dependency_hashes().is_empty()
            || !self.snapshot.dependency_artifacts.is_empty()
            || !self.module_index.dependency_summaries.is_empty()
            || input.parent_outputs().len() != 1
        {
            return Err("native theorem metadata Core requires the leaf input profile".to_owned());
        }
        let parent = input.parent_outputs()[0].as_output_ref();
        let storage = publisher.storage();
        storage
            .validate_handle(parent)
            .map_err(|error| error.to_string())?;
        publisher
            .validate_output(input.snapshot, parent, OutputAuthorization::Published)
            .map_err(|error| error.to_string())?;
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let named_input_hashes = vec![NamedInputHash {
            name: "source".to_owned(),
            domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
            digest: source_key,
        }];
        if parent.snapshot() != input.snapshot
            || parent.phase() != &IrPipelinePhase::from(PipelinePhase::OverloadResolution)
            || parent.work_unit() != &work_unit
            || parent.output_kind() != &OutputKind::new("SourceTheoremMetadata")
            || parent.schema_version() != SchemaVersion::new(1)
            || parent.lineage().named_input_hashes != named_input_hashes
        {
            return Err("native theorem metadata Core parent binding mismatch".to_owned());
        }
        if parent.lineage().parents.len() != 2 {
            return Err("native theorem metadata Core requires two ancestors".to_owned());
        }
        let ancestors = parent
            .lineage()
            .parents
            .iter()
            .map(|id| publisher.registry().output_lineage(*id))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                "native theorem metadata Core requires registered ancestry".to_owned()
            })?;
        let typed = unique(ancestors.iter().filter(|ancestor| {
            ancestor.phase == IrPipelinePhase::from(PipelinePhase::TypeChecking)
                && ancestor.output_kind == OutputKind::new("SourceTheoremTypedAst")
        }))
        .ok_or_else(|| "native theorem metadata Core requires one Type ancestor".to_owned())?;
        let registration = unique(ancestors.iter().filter(|ancestor| {
            ancestor.phase == IrPipelinePhase::from(PipelinePhase::RegistrationResolution)
                && ancestor.output_kind == OutputKind::new("SourceTheoremRegistrationClosure")
        }))
        .ok_or_else(|| {
            "native theorem metadata Core requires one Registration ancestor".to_owned()
        })?;
        if ancestors.iter().any(|ancestor| {
            ancestor.snapshot != input.snapshot
                || ancestor.work_unit != work_unit
                || ancestor.named_input_hashes != named_input_hashes
        }) || registration.parents != vec![typed.output]
        {
            return Err("native theorem metadata Core ancestry mismatch".to_owned());
        }
        let typed = storage
            .typed_handle::<(
                mizar_checker::binding_env::BindingEnv,
                mizar_checker::type_checker::TermFormulaInferenceOutput,
                mizar_checker::typed_ast::TypedAst,
                mizar_checker::resolved_typed_ast::ResolvedTypedAst,
            )>(parent, &OutputKind::new("SourceTheoremMetadata"))
            .map_err(|error| error.to_string())?;
        let retained = storage.get(&typed).map_err(|error| error.to_string())?;
        let (source, _) = self
            .native_source(version)
            .ok_or_else(|| "native theorem metadata Core capture binding failed".to_owned())?;
        let package = self
            .build_plan
            .packages
            .iter()
            .find(|package| package.package_id == module.package)
            .ok_or_else(|| "native theorem metadata Core requires a bound package".to_owned())?;
        let PackagePlanSource::Workspace { root, .. } = &package.source else {
            return Err("native theorem metadata Core requires a workspace package".to_owned());
        };
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(
                PathBuf::from(self.snapshot.workspace_root.as_str()).join(root),
            )),
            self.dependency_lexical_provider(&[]),
            MizarParserSeam,
        )
        .run_loaded(source)
        .map_err(|error| error.to_string())?;
        if !output.diagnostics.is_empty() || output.cache_keys.ast.is_none() {
            return Ok(None);
        }
        let Some(ast) = output.ast.as_ref() else {
            return Ok(None);
        };
        let resolver_module =
            mizar_resolve::resolved_ast::ModuleId::new(module.package.clone(), module.path.clone());
        if native_theorem_metadata_storage_bytes(ast, &resolver_module, &retained)?.is_none() {
            return Ok(None);
        }
        let Some((arena, env)) =
            mizar_resolve::symbols::source_theorem_module_original_inputs(ast, &resolver_module)?
        else {
            return Ok(None);
        };
        let (scope, labels, resolved) = mizar_resolve::symbols::source_proof_inputs(&arena, &env)?;
        let check =
            mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
                &arena,
                &retained.2,
                &scope,
                &env,
                &labels,
                &resolved,
                None,
            )?;
        let (core, context, term_types) = if with_types {
            mizar_core::elaborator::lower_source_theorem_skeletons_with_types(&check, &retained.1)?
        } else {
            (
                mizar_core::elaborator::lower_source_theorem_skeletons(&check, None)?,
                None,
                std::collections::BTreeMap::new(),
            )
        };
        storage
            .validate_handle(parent)
            .map_err(|error| error.to_string())?;
        publisher
            .validate_output(input.snapshot, parent, OutputAuthorization::Published)
            .map_err(|error| error.to_string())?;
        Ok(Some((
            core,
            context,
            if with_types {
                retained.1.normalized_types().clone()
            } else {
                mizar_checker::type_checker::NormalizedTypeTable::new()
            },
            term_types,
        )))
    }

    /// Seals genuine bounded Core after authenticating its Metadata parent.
    pub fn publish_native_theorem_core_with_metadata_parent(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
    ) -> Result<Option<mizar_ir::storage::PhaseOutputRef<mizar_core::core_ir::CoreIr>>, String>
    {
        let Some(core) = self.native_theorem_core_with_metadata_parent(input, publisher)? else {
            return Ok(None);
        };
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem core publication requires a module".to_owned());
        };
        let version = unique(self.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        }))
        .ok_or_else(|| "native theorem core publication requires one captured source".to_owned())?;
        let parent = input.parent_outputs()[0].as_output_ref();
        let storage = publisher.storage();
        let (source, _) = self.native_source(version).ok_or_else(|| {
            "native theorem metadata Core publication capture binding failed".to_owned()
        })?;
        let package = self
            .build_plan
            .packages
            .iter()
            .find(|package| package.package_id == module.package)
            .ok_or_else(|| {
                "native theorem metadata Core publication requires a bound package".to_owned()
            })?;
        let PackagePlanSource::Workspace { root, .. } = &package.source else {
            return Err(
                "native theorem metadata Core publication requires a workspace package".to_owned(),
            );
        };
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(
                PathBuf::from(self.snapshot.workspace_root.as_str()).join(root),
            )),
            self.dependency_lexical_provider(&[]),
            MizarParserSeam,
        )
        .run_loaded(source)
        .map_err(|error| error.to_string())?;
        if !output.diagnostics.is_empty() || output.cache_keys.ast.is_none() {
            return Ok(None);
        }
        let Some(ast) = output.ast.as_ref() else {
            return Ok(None);
        };
        let resolver_module =
            mizar_resolve::resolved_ast::ModuleId::new(module.package.clone(), module.path.clone());
        let Some(semantic_bytes) =
            native_theorem_core_semantic_payload(ast, &resolver_module, &core)?
        else {
            return Ok(None);
        };
        let Some(storage_bytes) = native_theorem_core_storage_framing(ast, &resolver_module) else {
            return Ok(None);
        };
        let storage_hash = Hash::from_bytes(blake3::derive_key(
            "mizar-driver/native-theorem-core-storage-side-table/v1",
            &storage_bytes,
        ));
        let phase = IrPipelinePhase::from(PipelinePhase::Elaboration);
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let output_kind = OutputKind::new("SourceTheoremCore");
        let decode = publication::retained_native_decoder(&storage_bytes, &core);
        storage
            .validate_handle(parent)
            .map_err(|error| error.to_string())?;
        publisher
            .validate_output(input.snapshot, parent, OutputAuthorization::Published)
            .map_err(|error| error.to_string())?;
        let (origin, target) = source_publication_route(&version.origin);
        publish_native_output(
            publisher,
            input.snapshot,
            (phase, work_unit, output_kind),
            |slot, phase, work_unit, output_kind| PublishOutputInput {
                slot,
                snapshot: input.snapshot,
                phase,
                work_unit,
                output_kind,
                schema_version: SchemaVersion::new(1),
                payload: core,
                canonical_payload: Some(semantic_bytes),
                storage_payload: Some(storage_bytes),
                decode,
                parents: vec![parent.clone()],
                named_input_hashes: vec![NamedInputHash {
                    name: "source".to_owned(),
                    domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
                    digest: source_input_hash(version),
                }],
                side_tables: IrSideTables {
                    source_maps: vec![SideTableRecord::new(
                        "elaborate-theorem-core-storage",
                        version.normalized_path.as_str(),
                        storage_hash,
                    )],
                    ..IrSideTables::default()
                },
                origin,
                target,
            },
        )
        .map(Some)
        .map_err(|error| error.to_string())
    }

    /// Derives theorem-only flow and seed handoff from an authenticated Core parent.
    pub fn native_theorem_preparation_with_core_parent(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
    ) -> Result<
        Option<(
            mizar_core::control_flow::ControlFlowOutput,
            mizar_core::control_flow::ObligationSeedHandoff,
        )>,
        String,
    > {
        if input.snapshot != self.snapshot.id {
            return Err("native theorem preparation snapshot mismatch".to_owned());
        }
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem preparation requires a module".to_owned());
        };
        let version = unique(self.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        }))
        .ok_or_else(|| "native theorem preparation requires one captured source".to_owned())?;
        let source_key = source_input_hash(version);
        if input.identities().input_hash() != source_key
            || !input.identities().dependency_hashes().is_empty()
            || !self.snapshot.dependency_artifacts.is_empty()
            || !self.module_index.dependency_summaries.is_empty()
            || input.parent_outputs().len() != 1
        {
            return Err("native theorem preparation requires the leaf input profile".to_owned());
        }
        let parent = input.parent_outputs()[0].as_output_ref();
        let storage = publisher.storage();
        storage
            .validate_handle(parent)
            .map_err(|error| error.to_string())?;
        publisher
            .validate_output(input.snapshot, parent, OutputAuthorization::Published)
            .map_err(|error| error.to_string())?;
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let named_input_hashes = vec![NamedInputHash {
            name: "source".to_owned(),
            domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
            digest: source_key,
        }];
        if parent.snapshot() != input.snapshot
            || parent.phase() != &IrPipelinePhase::from(PipelinePhase::Elaboration)
            || parent.work_unit() != &work_unit
            || parent.output_kind() != &OutputKind::new("SourceTheoremCore")
            || parent.schema_version() != SchemaVersion::new(1)
            || parent.lineage().named_input_hashes != named_input_hashes
        {
            return Err("native theorem preparation parent binding mismatch".to_owned());
        }
        let [ancestor] = parent.lineage().parents.as_slice() else {
            return Err("native theorem preparation requires one Metadata ancestor".to_owned());
        };
        let ancestor = publisher
            .registry()
            .output_lineage(*ancestor)
            .ok_or_else(|| "native theorem preparation requires registered ancestry".to_owned())?;
        if ancestor.phase != IrPipelinePhase::from(PipelinePhase::OverloadResolution)
            || ancestor.output_kind != OutputKind::new("SourceTheoremMetadata")
            || ancestor.snapshot != input.snapshot
            || ancestor.work_unit != work_unit
            || ancestor.named_input_hashes != named_input_hashes
        {
            return Err("native theorem preparation ancestry mismatch".to_owned());
        }
        let typed = storage
            .typed_handle::<mizar_core::core_ir::CoreIr>(
                parent,
                &OutputKind::new("SourceTheoremCore"),
            )
            .map_err(|error| error.to_string())?;
        let retained = storage.get(&typed).map_err(|error| error.to_string())?;
        let (source, _) = self
            .native_source(version)
            .ok_or_else(|| "native theorem preparation capture binding failed".to_owned())?;
        let package = self
            .build_plan
            .packages
            .iter()
            .find(|package| package.package_id == module.package)
            .ok_or_else(|| "native theorem preparation requires a bound package".to_owned())?;
        let PackagePlanSource::Workspace { root, .. } = &package.source else {
            return Err("native theorem preparation requires a workspace package".to_owned());
        };
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(
                PathBuf::from(self.snapshot.workspace_root.as_str()).join(root),
            )),
            self.dependency_lexical_provider(&[]),
            MizarParserSeam,
        )
        .run_loaded(source)
        .map_err(|error| error.to_string())?;
        if !output.diagnostics.is_empty() || output.cache_keys.ast.is_none() {
            return Ok(None);
        }
        let Some(ast) = output.ast.as_ref() else {
            return Ok(None);
        };
        let resolver_module =
            mizar_resolve::resolved_ast::ModuleId::new(module.package.clone(), module.path.clone());
        if native_theorem_core_storage_bytes(ast, &resolver_module, &retained)?.is_none() {
            return Ok(None);
        }
        if !retained.algorithms().is_empty() {
            return Ok(None);
        }
        let flow = mizar_core::control_flow::build_control_flow_ir(&retained);
        let handoff = mizar_core::control_flow::build_obligation_seed_handoff(&retained, &flow);
        storage
            .validate_handle(parent)
            .map_err(|error| error.to_string())?;
        publisher
            .validate_output(input.snapshot, parent, OutputAuthorization::Published)
            .map_err(|error| error.to_string())?;
        Ok(Some((flow, handoff)))
    }

    /// Seals genuine theorem preparation with coherent semantic and storage streams.
    pub fn publish_native_theorem_preparation(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
    ) -> Result<
        Option<
            mizar_ir::storage::PhaseOutputRef<(
                mizar_core::control_flow::ControlFlowOutput,
                mizar_core::control_flow::ObligationSeedHandoff,
            )>,
        >,
        String,
    > {
        let Some(preparation) =
            self.native_theorem_preparation_with_core_parent(input, publisher)?
        else {
            return Ok(None);
        };
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem preparation publication requires a module".to_owned());
        };
        let version = unique(self.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        }))
        .ok_or_else(|| {
            "native theorem preparation publication requires one captured source".to_owned()
        })?;
        let parent = input.parent_outputs()[0].as_output_ref();
        let storage = publisher.storage();
        let typed = storage
            .typed_handle::<mizar_core::core_ir::CoreIr>(
                parent,
                &OutputKind::new("SourceTheoremCore"),
            )
            .map_err(|error| error.to_string())?;
        let core = storage.get(&typed).map_err(|error| error.to_string())?;
        let (source, _) = self.native_source(version).ok_or_else(|| {
            "native theorem preparation publication capture binding failed".to_owned()
        })?;
        let package = self
            .build_plan
            .packages
            .iter()
            .find(|package| package.package_id == module.package)
            .ok_or_else(|| {
                "native theorem preparation publication requires a bound package".to_owned()
            })?;
        let PackagePlanSource::Workspace { root, .. } = &package.source else {
            return Err(
                "native theorem preparation publication requires a workspace package".to_owned(),
            );
        };
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(
                PathBuf::from(self.snapshot.workspace_root.as_str()).join(root),
            )),
            self.dependency_lexical_provider(&[]),
            MizarParserSeam,
        )
        .run_loaded(source)
        .map_err(|error| error.to_string())?;
        if !output.diagnostics.is_empty() || output.cache_keys.ast.is_none() {
            return Ok(None);
        }
        let Some(ast) = output.ast.as_ref() else {
            return Ok(None);
        };
        let resolver_module =
            mizar_resolve::resolved_ast::ModuleId::new(module.package.clone(), module.path.clone());
        let Some(core_semantics) =
            native_theorem_core_semantic_payload(ast, &resolver_module, &core)?
        else {
            return Ok(None);
        };
        let Some(core_bytes) = native_theorem_core_storage_framing(ast, &resolver_module) else {
            return Ok(None);
        };
        let Some(storage_bytes) = native_theorem_preparation_storage_framing(&core_bytes) else {
            return Ok(None);
        };
        let domain = b"mizar-driver/native-theorem-preparation-content/v1\0";
        let Some(size) = u64::try_from(core_semantics.len())
            .ok()
            .and_then(|_| domain.len().checked_add(8))
            .and_then(|size| size.checked_add(core_semantics.len()))
            .filter(|size| *size <= 32 * 1024 * 1024)
        else {
            return Ok(None);
        };
        let mut semantic_bytes = Vec::with_capacity(size);
        semantic_bytes.extend_from_slice(domain);
        semantic_bytes.extend_from_slice(&(core_semantics.len() as u64).to_le_bytes());
        semantic_bytes.extend_from_slice(&core_semantics);
        let storage_hash = Hash::from_bytes(blake3::derive_key(
            "mizar-driver/native-theorem-preparation-storage-side-table/v1",
            &storage_bytes,
        ));
        let phase = IrPipelinePhase::from(PipelinePhase::AlgorithmPreparation);
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let output_kind = OutputKind::new("SourceTheoremPreparation");
        let decode = publication::retained_native_decoder(&storage_bytes, &preparation);
        storage
            .validate_handle(parent)
            .map_err(|error| error.to_string())?;
        publisher
            .validate_output(input.snapshot, parent, OutputAuthorization::Published)
            .map_err(|error| error.to_string())?;
        let (origin, target) = source_publication_route(&version.origin);
        publish_native_output(
            publisher,
            input.snapshot,
            (phase, work_unit, output_kind),
            |slot, phase, work_unit, output_kind| PublishOutputInput {
                slot,
                snapshot: input.snapshot,
                phase,
                work_unit,
                output_kind,
                schema_version: SchemaVersion::new(1),
                payload: preparation,
                canonical_payload: Some(semantic_bytes),
                storage_payload: Some(storage_bytes),
                decode,
                parents: vec![parent.clone()],
                named_input_hashes: vec![NamedInputHash {
                    name: "source".to_owned(),
                    domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
                    digest: source_input_hash(version),
                }],
                side_tables: IrSideTables {
                    source_maps: vec![SideTableRecord::new(
                        "prepare-theorem-storage",
                        version.normalized_path.as_str(),
                        storage_hash,
                    )],
                    ..IrSideTables::default()
                },
                origin,
                target,
            },
        )
        .map(Some)
        .map_err(|error| error.to_string())
    }
}
pub(crate) struct SourceTheoremElaborationService;

impl PhaseService for SourceTheoremElaborationService {
    fn phase(&self) -> PhaseDescriptor {
        PhaseDescriptor::new(
            "SourceTheoremElaboration",
            PhaseOwner::MizarCore,
            vec![PipelinePhase::Elaboration],
            "mizar-core/source-theorem-core-publication/v1",
            "SourceTheoremCore",
        )
        .expect("source theorem elaboration descriptor is fixed and valid")
    }

    fn cache_key(&self, _input: &PhaseInput, _context: &PhaseCacheContext) -> PhaseCacheIntent {
        PhaseCacheIntent::NoKey {
            reason: "source theorem elaboration has no complete dependency footprint".to_owned(),
        }
    }

    fn execute(&self, input: PhaseInput, context: PhaseExecutionContext<'_>) -> PhaseResult {
        if context.common.snapshot != input.snapshot || context.common.work_unit != input.work_unit
        {
            return blocking();
        }
        if let Some(token) = context.cancellation {
            return if token.snapshot == input.snapshot {
                PhaseResult {
                    status: PhaseStatus::Cancelled,
                    ..blocking()
                }
            } else {
                blocking()
            };
        }
        let Some(publisher) = context.output_publisher else {
            return blocking();
        };
        let Some(inputs) = context.source_load else {
            return blocking();
        };
        if inputs.snapshot.id != input.snapshot
            || publisher.validate_current_snapshot(input.snapshot).is_err()
        {
            return blocking();
        }
        match inputs.publish_native_theorem_core_with_metadata_parent(&input, &publisher) {
            Ok(Some(handle)) => PhaseResult {
                output_refs: vec![handle.erase()],
                ..PhaseResult::complete()
            },
            Ok(None) | Err(_) => blocking(),
        }
    }
}

pub(crate) struct SourceTheoremAlgorithmPreparationService;

impl PhaseService for SourceTheoremAlgorithmPreparationService {
    fn phase(&self) -> PhaseDescriptor {
        PhaseDescriptor::new(
            "SourceTheoremAlgorithmPreparation",
            PhaseOwner::MizarCore,
            vec![PipelinePhase::AlgorithmPreparation],
            "mizar-core/source-theorem-preparation-publication/v1",
            "SourceTheoremPreparation",
        )
        .expect("source theorem algorithm preparation descriptor is fixed and valid")
    }

    fn cache_key(&self, _input: &PhaseInput, _context: &PhaseCacheContext) -> PhaseCacheIntent {
        PhaseCacheIntent::NoKey {
            reason: "source theorem algorithm preparation has no complete dependency footprint"
                .to_owned(),
        }
    }

    fn execute(&self, input: PhaseInput, context: PhaseExecutionContext<'_>) -> PhaseResult {
        if context.common.snapshot != input.snapshot || context.common.work_unit != input.work_unit
        {
            return blocking();
        }
        if let Some(token) = context.cancellation {
            return if token.snapshot == input.snapshot {
                PhaseResult {
                    status: PhaseStatus::Cancelled,
                    ..blocking()
                }
            } else {
                blocking()
            };
        }
        let Some(publisher) = context.output_publisher else {
            return blocking();
        };
        let Some(inputs) = context.source_load else {
            return blocking();
        };
        if inputs.snapshot.id != input.snapshot
            || publisher.validate_current_snapshot(input.snapshot).is_err()
        {
            return blocking();
        }
        match inputs.publish_native_theorem_preparation(&input, &publisher) {
            Ok(Some(handle)) => PhaseResult {
                output_refs: vec![handle.erase()],
                ..PhaseResult::complete()
            },
            Ok(None) | Err(_) => blocking(),
        }
    }
}

/// Associates retained source syntax with genuine Core semantic content.
pub fn native_theorem_core_semantic_payload(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    core: &mizar_core::core_ir::CoreIr,
) -> Result<Option<Vec<u8>>, String> {
    let Some((arena, env)) =
        mizar_resolve::symbols::source_theorem_module_original_inputs(ast, module)?
    else {
        return Ok(None);
    };
    if mizar_resolve::symbols::source_theorem_module_candidates(ast, &arena, &env)?.is_none() {
        return Ok(None);
    }
    let scope = mizar_resolve::names::SourceVariableScopeResolver::resolve_proof_occurrences(
        mizar_resolve::names::SourceVariableScopeInput::new(ast, module, &env),
    )
    .map_err(|error| format!("{error:?}"))?;
    let metadata =
        mizar_checker::type_checker::check_source_theorem_metadata(&arena, &env, &scope)?;
    let (scope, labels, resolved) = mizar_resolve::symbols::source_proof_inputs(&arena, &env)?;
    let check =
        mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
            &arena,
            &metadata.2,
            &scope,
            &env,
            &labels,
            &resolved,
            None,
        )?;
    mizar_core::elaborator::source_theorem_core_semantic_payload(&check, core).map(Some)
}

/// Stores lossless source syntax only when genuine replay reproduces the supplied Core.
pub fn native_theorem_core_storage_bytes(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    core: &mizar_core::core_ir::CoreIr,
) -> Result<Option<Vec<u8>>, String> {
    let Some(bytes) = native_theorem_core_storage_framing(ast, module) else {
        return Ok(None);
    };
    let Some(replayed) = native_theorem_core_from_storage_bytes(&bytes, ast.source_id, module)?
    else {
        return Ok(None);
    };
    Ok((replayed == *core).then_some(bytes))
}

pub(super) fn native_theorem_core_storage_framing(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
) -> Option<Vec<u8>> {
    publication::native_source_storage_framing(
        ast,
        module,
        b"mizar-driver/native-theorem-core-storage/v1\0",
    )
}

/// Rebinds stored syntax to an existing source id and replays the genuine lower owners.
pub fn native_theorem_core_from_storage_bytes(
    bytes: &[u8],
    source_id: mizar_session::SourceId,
    module: &mizar_resolve::resolved_ast::ModuleId,
) -> Result<Option<mizar_core::core_ir::CoreIr>, String> {
    let domain = b"mizar-driver/native-theorem-core-storage/v1\0";
    let Some(fields) = framing::decode::<3>(bytes, domain, 32 * 1024 * 1024) else {
        return Ok(None);
    };
    if fields[0] != module.package().as_str().as_bytes()
        || fields[1] != module.path().as_str().as_bytes()
    {
        return Ok(None);
    }
    let Some(ast) =
        <MizarParserSeam as ParserSeam>::Ast::from_canonical_bytes(fields[2], source_id)
    else {
        return Ok(None);
    };
    publication::record_storage_producer_call!();
    let Some((arena, env)) =
        mizar_resolve::symbols::source_theorem_module_original_inputs(&ast, module)?
    else {
        return Ok(None);
    };
    publication::record_storage_producer_call!();
    if mizar_resolve::symbols::source_theorem_module_candidates(&ast, &arena, &env)?.is_none() {
        return Ok(None);
    }
    publication::record_storage_producer_call!();
    let scope = mizar_resolve::names::SourceVariableScopeResolver::resolve_proof_occurrences(
        mizar_resolve::names::SourceVariableScopeInput::new(&ast, module, &env),
    )
    .map_err(|error| format!("{error:?}"))?;
    publication::record_storage_producer_call!();
    let metadata =
        mizar_checker::type_checker::check_source_theorem_metadata(&arena, &env, &scope)?;
    publication::record_storage_producer_call!();
    let (scope, labels, resolved) = mizar_resolve::symbols::source_proof_inputs(&arena, &env)?;
    publication::record_storage_producer_call!();
    let check =
        mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
            &arena,
            &metadata.2,
            &scope,
            &env,
            &labels,
            &resolved,
            None,
        )?;
    publication::record_storage_producer_call!();
    Ok(Some(
        mizar_core::elaborator::lower_source_theorem_skeletons(&check, None)?,
    ))
}

const ALGORITHM_CORE_V1: &[u8] = b"mizar-driver/native-algorithm-core-storage/v1\0";
const ALGORITHM_CORE_V2: &[u8] = b"mizar-driver/native-algorithm-core-storage/v2\0";

// Native replay uses the plain source checker. Its original profile allowed
// multiple exits, but only one parameter and at most one ensures clause.
pub(super) fn requires_algorithm_core_v2(core: &mizar_core::core_ir::CoreIr) -> bool {
    core.algorithms()
        .iter()
        .any(|(_, row)| row.params.len() != 1 || row.contracts.ensures.len() > 1)
}

/// Stores lossless source syntax only when genuine replay reproduces the supplied Core.
/// Original profiles retain their v1 framing even inside VC v2.
pub fn native_algorithm_core_storage_bytes(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    core: &mizar_core::core_ir::CoreIr,
) -> Result<Option<Vec<u8>>, String> {
    let Some(syntax) = ast.canonical_bytes() else {
        return Ok(None);
    };
    let domain = if requires_algorithm_core_v2(core) {
        ALGORITHM_CORE_V2
    } else {
        ALGORITHM_CORE_V1
    };
    let fields = [
        module.package().as_str().as_bytes(),
        module.path().as_str().as_bytes(),
        syntax.as_slice(),
    ];
    let Some(bytes) = framing::encode(domain, &fields, 32 * 1024 * 1024) else {
        return Ok(None);
    };
    let Some(replayed) = native_algorithm_core_from_storage_bytes(&bytes, ast.source_id, module)?
    else {
        return Ok(None);
    };
    Ok((replayed == *core).then_some(bytes))
}

/// Rebinds stored syntax to an existing source id and replays the genuine lower owners.
pub fn native_algorithm_core_from_storage_bytes(
    bytes: &[u8],
    source_id: mizar_session::SourceId,
    module: &mizar_resolve::resolved_ast::ModuleId,
) -> Result<Option<mizar_core::core_ir::CoreIr>, String> {
    let generalized = bytes.starts_with(ALGORITHM_CORE_V2);
    let domain = if generalized {
        ALGORITHM_CORE_V2
    } else {
        ALGORITHM_CORE_V1
    };
    let Some(fields) = framing::decode::<3>(bytes, domain, 32 * 1024 * 1024) else {
        return Ok(None);
    };
    if fields[0] != module.package().as_str().as_bytes()
        || fields[1] != module.path().as_str().as_bytes()
    {
        return Ok(None);
    }
    let Some(ast) =
        <MizarParserSeam as ParserSeam>::Ast::from_canonical_bytes(fields[2], source_id)
    else {
        return Ok(None);
    };
    let Some((arena, env)) =
        mizar_resolve::symbols::source_theorem_module_original_inputs(&ast, module)?
    else {
        return Ok(None);
    };
    let typed = mizar_checker::typed_ast::TypedArena::try_new(
        Some(mizar_checker::typed_ast::TypedNodeId::new(
            arena.arena().root().index(),
        )),
        arena
            .arena()
            .iter()
            .map(|(id, node)| {
                mizar_checker::typed_ast::TypedNode::new(
                    format!("{:?}", node.kind()),
                    node.origin().anchor().clone(),
                )
                .with_resolved_node(id)
                .with_children(
                    node.children()
                        .iter()
                        .map(|child| mizar_checker::typed_ast::TypedNodeId::new(child.index()))
                        .collect(),
                )
            })
            .collect(),
    )
    .map_err(|error| error.to_string())?;
    let check = mizar_checker::type_checker::check_source_algorithm_types(&arena, &typed, &env)?;
    let core = mizar_core::elaborator::lower_source_algorithms(&check)?;
    Ok((generalized == requires_algorithm_core_v2(&core)).then_some(core))
}

/// Stores a deterministic replay of the genuine theorem preparation pair.
pub fn native_theorem_preparation_storage_bytes(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    core: &mizar_core::core_ir::CoreIr,
    preparation: &(
        mizar_core::control_flow::ControlFlowOutput,
        mizar_core::control_flow::ObligationSeedHandoff,
    ),
) -> Result<Option<Vec<u8>>, String> {
    let Some(core_bytes) = native_theorem_core_storage_bytes(ast, module, core)? else {
        return Ok(None);
    };
    if !core.algorithms().is_empty() {
        return Ok(None);
    }
    let Some(bytes) = native_theorem_preparation_storage_framing(&core_bytes) else {
        return Ok(None);
    };
    publication::record_storage_producer_call!();
    let flow = mizar_core::control_flow::build_control_flow_ir(core);
    publication::record_storage_producer_call!();
    let handoff = mizar_core::control_flow::build_obligation_seed_handoff(core, &flow);
    if &(flow, handoff) != preparation {
        return Ok(None);
    }
    Ok(Some(bytes))
}

pub(super) fn native_theorem_preparation_storage_framing(core_bytes: &[u8]) -> Option<Vec<u8>> {
    framing::encode(
        b"mizar-driver/native-theorem-preparation-storage/v1\0",
        &[core_bytes],
        32 * 1024 * 1024,
    )
}

/// Rebuilds the genuine theorem preparation pair from opaque existing Core bytes.
pub fn native_theorem_preparation_from_storage_bytes(
    bytes: &[u8],
    source_id: mizar_session::SourceId,
    module: &mizar_resolve::resolved_ast::ModuleId,
) -> Result<
    Option<(
        mizar_core::control_flow::ControlFlowOutput,
        mizar_core::control_flow::ObligationSeedHandoff,
    )>,
    String,
> {
    let domain = b"mizar-driver/native-theorem-preparation-storage/v1\0";
    if bytes.len() > 32 * 1024 * 1024 {
        return Ok(None);
    }
    let Some(mut remaining) = bytes.strip_prefix(domain) else {
        return Ok(None);
    };
    let Some(length) = remaining
        .get(..8)
        .and_then(|bytes| <[u8; 8]>::try_from(bytes).ok())
        .map(u64::from_le_bytes)
        .and_then(|length| usize::try_from(length).ok())
    else {
        return Ok(None);
    };
    remaining = &remaining[8..];
    if remaining.len() != length {
        return Ok(None);
    }
    let Some(core) = native_theorem_core_from_storage_bytes(remaining, source_id, module)? else {
        return Ok(None);
    };
    if !core.algorithms().is_empty() {
        return Ok(None);
    }
    publication::record_storage_producer_call!();
    let flow = mizar_core::control_flow::build_control_flow_ir(&core);
    publication::record_storage_producer_call!();
    let handoff = mizar_core::control_flow::build_obligation_seed_handoff(&core, &flow);
    Ok(Some((flow, handoff)))
}
