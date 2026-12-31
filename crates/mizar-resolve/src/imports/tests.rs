use super::*;
use crate::module_index::{
    DependencyModuleSummaryRef, ModuleIndexLocation, NamespaceIndexEntry, PackageIndexEntry,
    WorkspaceStubModuleIndexProvider,
};
use mizar_build::module_index::PackageIndexSource;
use mizar_session::{
    BuildSnapshotId, Edition, Hash, InMemorySessionIdAllocator, ModulePath, PackageId,
    SessionIdAllocator, SourceId,
};
use semver::Version;

#[derive(Clone)]
struct NoImportedSummaries;

impl mizar_frontend::lexical_env::LexicalSummaryProvider for NoImportedSummaries {
    fn resolve_imports(
        &self,
        _request: &mizar_frontend::lexical_env::LexicalEnvironmentRequest<'_>,
    ) -> Result<
        mizar_frontend::lexical_env::ResolvedImports,
        mizar_frontend::lexical_env::FrontendLexicalEnvironmentError,
    > {
        Ok(mizar_frontend::lexical_env::ResolvedImports {
            imports: Vec::new(),
            summaries: Vec::new(),
            diagnostics: Vec::new(),
        })
    }
}

fn parsed_import_ast(text: &str) -> mizar_syntax::SurfaceAst {
    parsed_import_output(text, "main")
        .ast
        .expect("represented parser AST")
}

fn publication_summary(path: &str) -> ModuleSummary {
    use mizar_artifact::module_summary::{ModuleLexicalSummary, current_schema_version};
    let mut summary = ModuleSummary {
        schema_version: current_schema_version(),
        module: ModuleSummaryIdentity {
            package_id: "dep".into(),
            package_version: Some("0.1.0".into()),
            lockfile_identity: None,
            module_path: path.into(),
            language_edition: "2026".into(),
        },
        source_hash: Hash::from_bytes([1; Hash::BYTE_LEN]),
        interface_hash: Hash::from_bytes([0; Hash::BYTE_LEN]),
        exported_symbols: Vec::new(),
        exported_labels: Vec::new(),
        lexical_summary: ModuleLexicalSummary {
            schema_version: "mizar-resolve/exported-lexical/v1".into(),
            fingerprint: Some(Hash::from_bytes([2; Hash::BYTE_LEN])),
            contributions: Vec::new(),
        },
        reexports: Vec::new(),
        dependency_interfaces: Vec::new(),
    };
    summary.refresh_interface_hash().unwrap();
    summary
}

fn publication_values(summaries: &[ModuleSummary]) -> BTreeMap<ModuleId, CanonicalJson> {
    summaries
        .iter()
        .map(|summary| {
            (
                summary_module(&summary.module),
                mizar_artifact::module_summary::module_summary_json(summary).unwrap(),
            )
        })
        .collect()
}

fn publication_value(
    values: &BTreeMap<ModuleId, CanonicalJson>,
    module: &IndexedModuleId,
) -> Option<CanonicalJson> {
    values
        .get(&module_id(module.package.as_str(), module.path.as_str()))
        .cloned()
}

fn publication_provider(
    values: &BTreeMap<ModuleId, CanonicalJson>,
) -> WorkspaceStubModuleIndexProvider {
    use mizar_artifact::{
        module_summary::{MODULE_SUMMARY_SCHEMA_FAMILY, current_schema_version},
        store::artifact_hash_domain,
    };
    let domain = artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, current_schema_version());
    let references = values
        .iter()
        .map(|(module, value)| DependencyModuleSummaryRef {
            module: indexed_module(module.package().as_str(), module.path().as_str()),
            artifact: format!("{}.summary", module.path().as_str()),
            content_hash: domain.hash(value, &[]),
        })
        .collect::<Vec<_>>();
    let mut modules = vec![workspace_module("app", "main")];
    modules.extend(references.iter().map(|reference| {
        let mut module = dependency_module(
            reference.module.package.as_str(),
            reference.module.path.as_str(),
        );
        module.location = ModuleIndexLocation::DependencySummary {
            artifact: reference.artifact.clone(),
            content_hash: reference.content_hash,
        };
        module
    }));
    WorkspaceStubModuleIndexProvider::new(
        vec![package("app"), package("dep")],
        vec![namespace(NamespaceRoot::PackageName, &["dep"], "dep")],
        modules,
        references,
    )
}

fn publication_output(
    text: &str,
    values: &BTreeMap<ModuleId, CanonicalJson>,
) -> mizar_frontend::orchestration::FrontendOutput<SurfaceAst> {
    struct Summaries<'a> {
        index: WorkspaceStubModuleIndexProvider,
        values: &'a BTreeMap<ModuleId, CanonicalJson>,
    }
    impl mizar_frontend::lexical_env::LexicalSummaryProvider for Summaries<'_> {
        fn resolve_imports(
            &self,
            request: &mizar_frontend::lexical_env::LexicalEnvironmentRequest<'_>,
        ) -> Result<
            mizar_frontend::lexical_env::ResolvedImports,
            mizar_frontend::lexical_env::FrontendLexicalEnvironmentError,
        > {
            use crate::module_summary_reuse::{ModuleSummaryReuse, ModuleSummaryReuseRequest};
            use mizar_frontend::lexical_env::{
                FrontendLexicalEnvironmentError, ResolvedImport, ResolvedImportEntry,
                ResolvedImports,
            };
            let index = ModuleIndexInput::new(&self.index);
            let mut imports = Vec::new();
            let mut summaries = BTreeMap::new();
            for candidate in ImportPathCandidate::from_frontend_imports(request).unwrap() {
                // Provisional lexical loading resolves paths, independently of local alias conflicts.
                let resolution = ImportPathResolver::new(index)
                    .resolve(&module_id("app", "main"), std::slice::from_ref(&candidate));
                let Some(binding) = resolution.resolved().first() else {
                    continue;
                };
                let module = indexed_module(
                    binding.target().package().as_str(),
                    binding.target().path().as_str(),
                );
                let lexical = self
                    .values
                    .get(binding.target())
                    .and_then(|value| {
                        ModuleSummaryReuse::new(index).read_lexical_summary(
                            ModuleSummaryReuseRequest::new(
                                &module,
                                SourceAnchor::Range(candidate.range()),
                            ),
                            value,
                        )
                    })
                    .ok_or_else(|| FrontendLexicalEnvironmentError::ProviderUnavailable {
                        message: "invalid test dependency lexical summary".into(),
                    })?;
                imports.push(ResolvedImportEntry {
                    stub_ordinal: candidate.ordinal(),
                    stub_span: candidate.range(),
                    import: ResolvedImport {
                        module_id: lexical.module_id.clone(),
                    },
                });
                summaries.insert(lexical.module_id.clone(), lexical);
            }
            Ok(ResolvedImports {
                imports,
                summaries: summaries.into_values().collect(),
                diagnostics: Vec::new(),
            })
        }
    }
    parsed_import_output_with_provider(
        text,
        "main",
        Summaries {
            index: publication_provider(values),
            values,
        },
    )
}

#[test]
fn publication_preserves_source_bindings_and_only_explicit_forwarding() {
    let values = publication_values(&[publication_summary("logic")]);
    let provider = publication_provider(&values);
    let resolver = ImportPathResolver::new(ModuleIndexInput::new(&provider));
    let empty = parsed_import_output("definition\nend;", "main");
    let empty_view = resolver
        .publish_frontend(&empty, &empty.source, |_, _| panic!("empty inventory"))
        .unwrap();
    assert_eq!(empty_view.visible_surfaces().unwrap().count(), 0);
    assert!(empty_view.visible_symbols().unwrap().is_empty());
    assert!(empty_view.visible_labels().unwrap().is_empty());
    assert_eq!(empty_view.module(), &module_id("app", "main"));
    assert_eq!(empty_view.source_id(), empty.source.source_id);
    assert_eq!(empty_view.source_hash(), empty.source.source_hash);
    let ordinary = publication_output("import dep.logic;", &values);
    let ordinary_view = resolver
        .publish_frontend(&ordinary, &ordinary.source, |module, _| {
            publication_value(&values, module)
        })
        .unwrap();
    let ordinary_surfaces = ordinary_view
        .visible_surfaces()
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(ordinary_surfaces.len(), 1);
    assert_eq!(ordinary_surfaces[0].0.alias(), "logic");
    assert_eq!(ordinary_surfaces[0].0.target(), &module_id("dep", "logic"));
    assert!(ordinary_view.reexports().is_empty());
    for (text, forwarding) in [
        (
            "import dep.logic as L, dep.logic as L;\ndefinition\nend;",
            false,
        ),
        (
            "import dep.logic as L, dep.logic as L;\nexport L, L;\ndefinition\nend;",
            true,
        ),
    ] {
        let output = publication_output(text, &values);
        let view = resolver
            .publish_frontend(&output, &output.source, |module, _| {
                publication_value(&values, module)
            })
            .unwrap();
        assert_eq!(view.resolution().resolved().len(), 2);
        assert_ne!(
            view.resolution().resolved()[0].range(),
            view.resolution().resolved()[1].range()
        );
        assert_eq!(view.visible_surfaces().unwrap().count(), 2);
        assert_eq!(view.summaries().len(), 1);
        assert_eq!(view.exports().len(), if forwarding { 2 } else { 0 });
        assert_eq!(view.reexports().len(), usize::from(forwarding));
        assert_eq!(view.dependency_interfaces()[0].module.module_path, "logic");
    }
}

#[test]
fn publication_keeps_conflicts_unavailable_and_refuses_bad_exports() {
    let values = publication_values(&[publication_summary("logic"), publication_summary("other")]);
    let provider = publication_provider(&values);
    let resolver = ImportPathResolver::new(ModuleIndexInput::new(&provider));
    {
        let output = publication_output("import dep.logic as X, dep.other as X;", &values);
        let view = resolver
            .publish_frontend(&output, &output.source, |_, _| {
                panic!("unavailable surface")
            })
            .unwrap();
        assert!(view.visible_surfaces().is_none());
        assert!(view.visible_symbols().is_none());
        assert!(view.visible_labels().is_none());
        assert!(view.resolution().has_unresolved());
        assert!(view.summaries().is_empty());
        let mut source_summary = publication_summary("main");
        source_summary.module.package_id = "app".into();
        source_summary.source_hash = output.source.source_hash;
        source_summary.refresh_interface_hash().unwrap();
        assert!(view.compose_summary(source_summary).is_none());
    }
    let missing = publication_output("import dep.absent;", &values);
    assert!(!missing.diagnostics.is_empty());
    assert!(
        resolver
            .resolve_frontend(&missing, &missing.source)
            .unwrap()
            .has_unresolved()
    );
    assert!(
        resolver
            .publish_frontend(&missing, &missing.source, |_, _| None)
            .is_none()
    );
    for text in [
        "export dep.logic;",
        "import dep.logic; export dep.other;",
        "import dep.logic; definition\nend; export dep.logic;",
        "import dep.logic; export ;",
    ] {
        let output = publication_output(text, &values);
        assert!(
            resolver
                .publish_frontend(&output, &output.source, |module, _| {
                    publication_value(&values, module)
                })
                .is_none(),
            "{text}"
        );
    }
    let mut inconsistent = parsed_import_output("", "main");
    inconsistent.source.source_hash = Hash::from_bytes([0; Hash::BYTE_LEN]);
    assert!(
        resolver
            .publish_frontend(&inconsistent, &inconsistent.source, |_, _| None)
            .is_none()
    );
    let mut diagnosed = parsed_import_output("", "main");
    diagnosed.diagnostics = parsed_import_output("import ;", "main").diagnostics;
    assert!(!diagnosed.diagnostics.is_empty());
    assert!(
        resolver
            .publish_frontend(&diagnosed, &diagnosed.source, |_, _| None)
            .is_none()
    );
    let mut tampered = publication_output("import dep.logic as L; export L;", &values);
    tampered.ast = Some(rebuild_import_ast(tampered.ast.as_ref().unwrap(), |node| {
        if let SurfaceNodeKind::Token(token) = &mut node.kind
            && token.text.as_ref() == "export"
        {
            token.text = "import".into();
        }
    }));
    assert!(
        resolver
            .publish_frontend(&tampered, &tampered.source, |_, _| None)
            .is_none()
    );
}

#[test]
fn publication_canonical_composition_ignores_import_and_export_permutations() {
    let values = publication_values(&[publication_summary("logic"), publication_summary("other")]);
    let provider = publication_provider(&values);
    let resolver = ImportPathResolver::new(ModuleIndexInput::new(&provider));
    let mut interfaces = Vec::new();
    for text in [
        "import dep.logic as L, dep.other as O; export L, O;",
        "import dep.other as O, dep.logic as L; export O, L;",
    ] {
        let output = publication_output(text, &values);
        let view = resolver
            .publish_frontend(&output, &output.source, |module, _| {
                publication_value(&values, module)
            })
            .unwrap();
        let mut source_summary = publication_summary("main");
        source_summary.module.package_id = "app".into();
        source_summary.source_hash = output.source.source_hash;
        source_summary.refresh_interface_hash().unwrap();
        interfaces.push(view.compose_summary(source_summary).unwrap().interface_hash);
    }
    assert_eq!(interfaces[0], interfaces[1]);
}

#[test]
fn publication_validates_public_closure_without_rehoming_lexical_payloads() {
    use mizar_artifact::module_summary::{
        ExportedSymbolSummary, LexicalContributionSummary, SourceRangeSummary,
    };
    use mizar_artifact::store::canonical_json_string;
    use mizar_lexer::{ExportRank, ExportedSymbolShape, UserSymbolArity, UserSymbolKind};
    let mut logic = publication_summary("logic");
    logic.exported_symbols.push(ExportedSymbolSummary {
        origin_id: "f-origin".into(),
        fully_qualified_name: "dep.logic.f".into(),
        namespace_path: vec![],
        visibility: "public".into(),
        declaration_kind: "functor".into(),
        source_range: SourceRangeSummary {
            start_byte: 0,
            end_byte: 1,
        },
        rendered_signature: "f".into(),
        interface_fingerprint: Hash::from_bytes([3; Hash::BYTE_LEN]),
        proof_status: None,
    });
    logic.exported_labels.push(ExportedLabelSummary {
        origin_id: "label-origin".into(),
        label: "Fact".into(),
        owner_fully_qualified_name: "dep.logic.f".into(),
        visibility: "public".into(),
        source_range: SourceRangeSummary {
            start_byte: 0,
            end_byte: 1,
        },
        target_kind: "definition".into(),
    });
    let identity = logic.module.canonical_json().unwrap();
    let shape = ExportedSymbolShape {
        spelling: "f".into(),
        symbol_id: mizar_lexer::SymbolId::new(canonical_json_string(&CanonicalJson::array([
            identity.clone(),
            CanonicalJson::string("f-origin"),
        ]))),
        source_module: mizar_lexer::ModuleId::new(canonical_json_string(&identity)),
        export_rank: ExportRank::new(0),
        kind: UserSymbolKind::Functor,
        arity: UserSymbolArity::exact(0),
        operator: None,
    };
    logic
        .lexical_summary
        .contributions
        .push(LexicalContributionSummary {
            kind: "exported-symbol".into(),
            key: "f-origin".into(),
            payload: String::from_utf8(shape.canonical_bytes().unwrap()).unwrap(),
        });
    logic.refresh_interface_hash().unwrap();
    let mut facade = publication_summary("facade");
    facade.reexports.push(ModuleReexportSummary {
        target_module: logic.module.clone(),
        target_item_origin_id: None,
        exported_name: None,
        provenance_origin_id: None,
    });
    facade.dependency_interfaces.push(DependencyInterfaceRef {
        module: logic.module.clone(),
        interface_hash: logic.interface_hash,
    });
    facade.refresh_interface_hash().unwrap();
    let values = publication_values(&[facade.clone(), logic.clone()]);
    let output = publication_output("import dep.facade as F; export F;", &values);
    let provider = publication_provider(&values);
    let resolver = ImportPathResolver::new(ModuleIndexInput::new(&provider));
    let publish = || {
        resolver
            .publish_frontend(&output, &output.source, |module, expected| {
                if module.path.as_str() == "logic" {
                    assert_eq!(expected, Some(logic.interface_hash));
                }
                publication_value(&values, module)
            })
            .unwrap()
    };
    let view = publish();
    assert_eq!(view, publish());
    assert_eq!(view.dependency_interfaces().len(), 2);
    let surfaces = view.visible_surfaces().unwrap().collect::<Vec<_>>();
    assert_eq!(surfaces.len(), 2);
    assert!(surfaces.iter().all(|(binding, _)| binding.alias() == "F"));
    assert_eq!(view.reexports()[0].target_module, facade.module);
    assert_eq!(view.summaries()[0].lexical_summary.contributions.len(), 0);
    assert_eq!(view.summaries()[1], logic);
    for (text, alias) in [
        ("import dep.logic as L;", "L"),
        ("import dep.facade as F;", "F"),
    ] {
        let output = publication_output(text, &values);
        let access_view = resolver
            .publish_frontend(&output, &output.source, |module, _| {
                publication_value(&values, module)
            })
            .unwrap();
        let symbols = access_view.visible_symbols().unwrap();
        assert_eq!(symbols[0].3, [alias, "f"]);
        assert_eq!(symbols[0].1, &logic.module);
        assert_eq!(symbols[0].2, &logic.exported_symbols[0]);
        let labels = access_view.visible_labels().unwrap();
        assert_eq!(labels[0].3, [alias, "Fact"]);
        assert_eq!(labels[0].1, &logic.module);
        assert_eq!(labels[0].2.origin_id, "label-origin");
    }
    let mut source_summary = publication_summary("main");
    source_summary.module.package_id = "app".into();
    source_summary.source_hash = output.source.source_hash;
    source_summary.refresh_interface_hash().unwrap();
    let before = source_summary.interface_hash;
    let outgoing = view.compose_summary(source_summary.clone()).unwrap();
    let mut without_forwarding = outgoing.clone();
    without_forwarding.reexports.clear();
    without_forwarding.refresh_interface_hash().unwrap();
    assert_eq!(
        outgoing.dependency_interfaces,
        without_forwarding.dependency_interfaces
    );
    assert_ne!(outgoing.interface_hash, without_forwarding.interface_hash);
    assert!(outgoing.exported_symbols.is_empty());
    assert!(outgoing.lexical_summary.contributions.is_empty());
    assert_eq!(outgoing.reexports, view.reexports());
    assert_eq!(outgoing.dependency_interfaces, view.dependency_interfaces());
    assert_ne!(outgoing.interface_hash, before);
    assert!(view.compose_summary(outgoing).is_none());
    source_summary.source_hash = Hash::from_bytes([9; Hash::BYTE_LEN]);
    source_summary.refresh_interface_hash().unwrap();
    assert!(view.compose_summary(source_summary).is_none());
    for (index, mut broken) in [
        facade.clone(),
        facade.clone(),
        facade.clone(),
        facade.clone(),
    ]
    .into_iter()
    .enumerate()
    {
        match index {
            0 => broken.dependency_interfaces.clear(),
            1 => {
                broken.dependency_interfaces[0].interface_hash =
                    Hash::from_bytes([9; Hash::BYTE_LEN])
            }
            2 => broken.reexports[0].target_item_origin_id = Some("f-origin".into()),
            _ => {
                broken.reexports[0].target_module = broken.module.clone();
                broken.dependency_interfaces[0].module = broken.module.clone();
            }
        }
        broken.refresh_interface_hash().unwrap();
        let bad_values = publication_values(&[broken, logic.clone()]);
        let bad_provider = publication_provider(&bad_values);
        assert!(
            ImportPathResolver::new(ModuleIndexInput::new(&bad_provider))
                .publish_frontend(&output, &output.source, |module, _| {
                    publication_value(&bad_values, module)
                })
                .is_none()
        );
    }
    // A private row or an unpaired/foreign lexical envelope cannot become a public facade surface.
    for index in 0..11 {
        let mut broken = logic.clone();
        match index {
            0 => broken.exported_symbols[0].visibility = "private".into(),
            1 => broken.lexical_summary.contributions[0].key = "missing".into(),
            2 => broken.lexical_summary.schema_version = "unsupported/v1".into(),
            3 => broken.lexical_summary.contributions[0].payload = "unsupported".into(),
            4 => broken.exported_symbols[0].namespace_path = vec!["wrong".into()],
            5 => broken.exported_symbols[0].fully_qualified_name = "dep.other.f".into(),
            6 => {
                broken.exported_symbols[0].fully_qualified_name =
                    "dep::logic::contribution=0:kind=functor".into()
            }
            7 => broken.exported_labels[0].owner_fully_qualified_name = "dep.logic.missing".into(),
            8 => broken.exported_labels[0].label = "not a label".into(),
            9 => broken.exported_symbols[0].declaration_kind = "unknown-role".into(),
            _ => broken.exported_labels[0].target_kind = "unknown-role".into(),
        }
        broken.refresh_interface_hash().unwrap();
        let bad_values = publication_values(&[broken]);
        let bad_provider = publication_provider(&bad_values);
        let direct = publication_output("import dep.logic;", &values);
        let mut reads = Vec::new();
        let published = ImportPathResolver::new(ModuleIndexInput::new(&bad_provider))
            .publish_frontend(&direct, &direct.source, |module, _| {
                reads.push(module.clone());
                publication_value(&bad_values, module)
            });
        assert_eq!(reads, [indexed_module("dep", "logic")], "mutation {index}");
        assert!(published.is_none(), "mutation {index}");
    }
    assert!(
        resolver
            .publish_frontend(&output, &output.source, |_, _| None)
            .is_none()
    );
    let wrong = BTreeMap::from([(
        module_id("dep", "facade"),
        mizar_artifact::module_summary::module_summary_json(&publication_summary("wrong")).unwrap(),
    )]);
    let wrong_provider = publication_provider(&wrong);
    assert!(
        ImportPathResolver::new(ModuleIndexInput::new(&wrong_provider))
            .publish_frontend(&output, &output.source, |_, _| wrong
                .values()
                .next()
                .cloned())
            .is_none()
    );
}

#[test]
fn exported_lexical_pair_keeps_only_the_public_owner_of_shared_local_notation() {
    use crate::declarations::DeclarationShellCollector;
    use crate::env::{ContributionKind, ExportStatus, NamespacePath, Visibility};
    use crate::symbols::SignatureProjectionExtractor;
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{DiskSourceLoader, SourceInput, SourceOriginInput, normalize_path};

    let original = ":: removed before lexing\r\ndefinition\r\n\
        let x, y be set;\r\n\
        private func Hidden: x combine y -> set equals x;\r\n\
        let a, b be object;\r\n\
        public func Visible: a combine b -> set equals a;\r\nend;\r\n";
    let root = std::env::temp_dir().join(format!("resolve-lexical-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/main.miz");
    std::fs::write(&path, original).unwrap();
    let module = module_id("app", "main");
    let output = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImportedSummaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{:064x}",
                17
            ))
            .unwrap(),
            input: SourceInput {
                package_id: module.package().clone(),
                module_path: module.path().clone(),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2026"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let ast = output.ast.as_ref().unwrap();
    let root = ast.root_view().unwrap();
    assert_eq!(root.kind(), &SurfaceNodeKind::Root);
    assert_eq!(root.range().source_id, output.source.source_id);
    let shells = DeclarationShellCollector::new(ast, &module).collect();
    let [block, hidden, visible] = shells.declarations() else {
        panic!("expected a definition block with two functors")
    };
    assert_eq!(block.parent(), None);
    let collection = SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new("main"))
        .collect(&module);
    assert!(collection.diagnostics().is_empty());
    let env = collection.env();
    let source_id = output.source.source_id;
    let contributions = env.contributions().by_source(source_id);
    let [local] = contributions.as_slice() else {
        panic!("expected one local source contribution")
    };
    assert_eq!(local.kind(), &ContributionKind::LocalSource { source_id });
    assert_eq!(local.module(), &module);
    assert_eq!(local.anchor(), &SourceAnchor::Range(block.range()));
    assert_eq!(local.effects().symbols().len(), 2);

    let view = collection.source_notation_view(&output).unwrap();
    let [private, public] = view.declarations() else {
        panic!("both notation declarations must remain local")
    };
    assert_ne!(private.owner().symbol(), public.owner().symbol());
    assert_eq!(private.owner().visibility(), Visibility::Private);
    assert_eq!(private.owner().export_status(), ExportStatus::LocalOnly);
    assert_eq!(public.owner().visibility(), Visibility::Public);
    assert_eq!(public.owner().export_status(), ExportStatus::Exported);
    for (piece, shell, offset) in [
        (private, hidden, original.find("combine").unwrap()),
        (public, visible, original.rfind("combine").unwrap()),
    ] {
        let owner = piece.owner();
        assert_eq!(shell.parent(), Some(block.id()));
        let node = ast.node_view(shell.node_id()).unwrap();
        assert_eq!(node.kind(), &SurfaceNodeKind::FunctorDefinition);
        assert_eq!(owner.origin().module_id(), &module);
        assert_eq!(owner.origin().source_id(), source_id);
        assert_eq!(owner.origin().anchor(), &SourceAnchor::Range(node.range()));
        assert_eq!(owner.contribution(), local.id());
        assert!(local.effects().symbols().contains(owner.symbol()));
        let span = piece.declared_at();
        assert!(node.range().start <= span.primary.start && span.primary.end <= node.range().end);
        let input = span.original_input.unwrap();
        assert_eq!(input.start, offset);
        assert_eq!(&original[input.start..input.end], "combine");
    }

    let locals = &output.tokens.local_declarations().user_symbols;
    assert_eq!(locals.len(), 2);
    assert!(locals.iter().all(|local| local.spelling == "combine"));
    let pairs = collection
        .pair_frontend_lexical_declarations(&output)
        .unwrap();
    let [(owner, declaration)] = pairs.as_slice() else {
        panic!("only the public notation may be exported")
    };
    assert_eq!(*owner, public.owner());
    assert!(std::ptr::eq(*declaration, &locals[1]));
}

#[test]
fn source_notation_candidate_passes_typed_reader_for_synonym_and_antonym_rows() {
    use crate::declarations::DeclarationShellCollector;
    use crate::module_summary_reuse::{ModuleSummaryReuse, ModuleSummaryReuseRequest};
    use crate::symbols::SignatureProjectionExtractor;
    use mizar_artifact::module_summary::{
        MODULE_SUMMARY_SCHEMA_FAMILY, ModuleSummaryIdentity, current_schema_version,
        module_summary_json,
    };
    use mizar_artifact::store::artifact_hash_domain;

    let text = "definition\n\
        let x, y be set;\n\
        func Base: x base y -> set equals x;\n\
        pred Related: x related y means thesis;\n\
end;\n\
definition\n\
        let x, y be set;\n\
        synonym x alias y for x base y;\n\
end;\n\
definition\n\
        let x, y be set;\n\
        antonym x opposite y for x related y;\n\
end;\n";
    let output = parsed_import_output(text, "main");
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let ast = output.ast.as_ref().unwrap();
    let module = ModuleId::new(
        output.source.package_id.clone(),
        output.source.module_path.clone(),
    );
    let shells = DeclarationShellCollector::new(ast, &module).collect();
    let collection = SignatureProjectionExtractor::new(
        ast,
        &shells,
        crate::env::NamespacePath::new(module.path().as_str()),
    )
    .collect(&module);
    assert!(collection.diagnostics().is_empty());
    let identity = ModuleSummaryIdentity {
        package_id: output.source.package_id.as_str().to_owned(),
        package_version: Some("0.1.0".to_owned()),
        lockfile_identity: None,
        module_path: output.source.module_path.as_str().to_owned(),
        language_edition: output.source.edition.as_str().to_owned(),
    };
    let summary = collection
        .source_notation_module_summary_candidate(&output, &identity)
        .unwrap()
        .expect("complete resolver-produced summary candidate");
    let origin_for_spelling = |spelling: &str| {
        summary
            .lexical_summary
            .contributions
            .iter()
            .find_map(|entry| {
                let shape = mizar_lexer::ExportedSymbolShape::from_canonical_bytes(
                    entry.payload.as_bytes(),
                )?;
                (shape.spelling == spelling).then(|| entry.key.clone())
            })
            .expect("source spelling has an exported origin row")
    };
    let alias_origin = origin_for_spelling("alias");
    let antonym_origin = origin_for_spelling("opposite");
    assert!(
        summary
            .exported_symbols
            .iter()
            .any(|row| row.origin_id == alias_origin)
    );
    assert!(
        summary
            .exported_symbols
            .iter()
            .any(|row| row.origin_id == antonym_origin)
    );
    assert_ne!(alias_origin, antonym_origin);

    let read_through_owner = |summary: &ModuleSummary| {
        let json = module_summary_json(summary).unwrap();
        let domain = artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, current_schema_version());
        let content_hash = domain.hash(&json, &[]);
        let indexed = indexed_module("app", "main");
        let artifact = "app.main.summary".to_owned();
        let mut module_entry = dependency_module("app", "main");
        module_entry.location = ModuleIndexLocation::DependencySummary {
            artifact: artifact.clone(),
            content_hash,
        };
        let provider = WorkspaceStubModuleIndexProvider::new(
            vec![package("app")],
            Vec::new(),
            vec![module_entry],
            vec![DependencyModuleSummaryRef {
                module: indexed.clone(),
                artifact,
                content_hash,
            }],
        );
        let request = ModuleSummaryReuseRequest::new(
            &indexed,
            SourceAnchor::Range(ast.node_view(ast.root().unwrap()).unwrap().range()),
        )
        .with_expected_interface_hash(summary.interface_hash);
        let reuse = ModuleSummaryReuse::new(ModuleIndexInput::new(&provider));
        (
            reuse.read_lexical_shapes(request.clone(), &json),
            reuse.read_public_summary(request, &json),
        )
    };
    let (shapes, validated_summary) = read_through_owner(&summary);
    let shapes = shapes.expect("typed lexical envelopes bind to exported rows");
    assert!(validated_summary.is_some());
    for origin in [&alias_origin, &antonym_origin] {
        let row = summary
            .exported_symbols
            .iter()
            .find(|row| &row.origin_id == origin)
            .unwrap();
        let shape = shapes
            .iter()
            .find(|shape| {
                shape.spelling
                    == if origin == &alias_origin {
                        "alias"
                    } else {
                        "opposite"
                    }
            })
            .expect("alias spelling retained by validated reader");
        let expected_id = mizar_artifact::store::canonical_json_string(
            &mizar_artifact::store::CanonicalJson::array([
                identity.canonical_json().unwrap(),
                mizar_artifact::store::CanonicalJson::string(&row.origin_id),
            ]),
        );
        assert_eq!(shape.symbol_id.as_str(), expected_id);
    }

    let mut unpaired = summary.clone();
    unpaired
        .lexical_summary
        .contributions
        .iter_mut()
        .find(|entry| entry.key == alias_origin)
        .unwrap()
        .key = "missing-origin".to_owned();
    unpaired.refresh_interface_hash().unwrap();
    let (unpaired_shapes, unpaired_public) = read_through_owner(&unpaired);
    assert!(unpaired_shapes.is_none());
    assert!(unpaired_public.is_none());

    let mut foreign_envelope = summary.clone();
    let base_payload = foreign_envelope
        .lexical_summary
        .contributions
        .iter()
        .find(|entry| entry.key != alias_origin && entry.key != antonym_origin)
        .unwrap()
        .payload
        .clone();
    foreign_envelope
        .lexical_summary
        .contributions
        .iter_mut()
        .find(|entry| entry.key == alias_origin)
        .unwrap()
        .payload = base_payload;
    foreign_envelope.refresh_interface_hash().unwrap();
    let (foreign_shapes, foreign_public) = read_through_owner(&foreign_envelope);
    assert!(foreign_shapes.is_none());
    assert!(foreign_public.is_none());
}

fn parsed_import_output(
    text: &str,
    module_path: &str,
) -> mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst> {
    parsed_import_output_with_provider(text, module_path, NoImportedSummaries)
}

fn parsed_import_output_with_provider(
    text: &str,
    module_path: &str,
    summaries: impl mizar_frontend::lexical_env::LexicalSummaryProvider,
) -> mizar_frontend::orchestration::FrontendOutput<mizar_syntax::SurfaceAst> {
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{DiskSourceLoader, SourceInput, SourceOriginInput, normalize_path};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "mizar-resolve-parsed-imports-{}-{}",
        std::process::id(),
        NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let path = root.join(format!("src/{}.miz", module_path.replace('.', "/")));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    let output = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        summaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "17".repeat(Hash::BYTE_LEN)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: PackageId::new("app"),
                module_path: ModulePath::new(module_path),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2026"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert_eq!(output.source.source_text.as_ref(), text);
    output
}

#[test]
fn local_type_alias_visibility_uses_the_reference_position() {
    let original = "definition type Pool = set; type First = Pool; end;
                    definition type Pool = object; type Second = Pool; end;";
    let output = parsed_import_output(original, "pools");
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let ast = output.ast.as_ref().unwrap();
    assert!(ast.node_views().all(|node| !node.is_recovered()));
    let source =
        crate::resolved_ast::SurfaceResolvedArena::lower(ast, &module_id("app", "pools")).unwrap();
    let aliases = crate::symbols::source_type_aliases(&source).unwrap();
    let [first, second] = aliases["Pool"].as_slice() else {
        panic!("expected one Pool per definition block");
    };
    let text = |range: SourceRange| {
        assert_eq!(range.source_id, output.source.source_id);
        &original[range.start..range.end]
    };
    assert_eq!(text(first.range), "type Pool = set;");
    assert_eq!(text(second.range), "type Pool = object;");

    for (name, local, other, radix) in [
        ("First", first, second, "set"),
        ("Second", second, first, "object"),
    ] {
        let usage = &aliases[name][0];
        assert_eq!(text(usage.range), format!("type {name} = Pool;"));
        let site = source
            .arena()
            .iter()
            .find_map(|(_, node)| match (node.kind(), node.origin().anchor()) {
                (SurfaceNodeKind::TypeHead, SourceAnchor::Range(site))
                    if usage.range.start <= site.start && site.end <= usage.range.end =>
                {
                    Some(*site)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(text(site), "Pool");
        assert!(!local.public);
        assert!(local.visible_at(site));
        assert!(!other.visible_at(site));
        assert_eq!(usage.expansion, local.expansion);
        let token = source.arena().node(usage.expansion).unwrap();
        let SourceAnchor::Range(origin) = token.origin().anchor() else {
            panic!("expected the original builtin");
        };
        assert!(local.range.start <= origin.start && origin.end <= local.range.end);
        assert_eq!(text(*origin), radix);
    }
}

#[test]
fn template_parameter_navigation_tracks_original_generator_identifiers_by_scope() {
    use crate::names::TemplateTypeParameterSourceCollector;
    use crate::resolved_ast::SurfaceResolvedArena;
    use mizar_frontend::{
        orchestration::Frontend,
        parsing::MizarParserSeam,
        source::{FrontendSourceLoader, SourceUnitLoader, SourceUnitRequest},
    };
    use mizar_session::{DiskSourceLoader, SourceInput, SourceOriginInput, normalize_path};

    let text = concat!(
        "\u{feff}definition\r\n  let Ty be type;\r\n",
        "  func First: first[Ty] -> set equals { x where x is Ty : not x in x };\r\n",
        "  func Second: second[Ty] -> set equals { y where y is Ty : not y in y };\r\nend;\r\n",
        "definition\r\n  let Ty be type;\r\n",
        "  func Last: last[Ty] -> set equals { z where z is Ty : not z in z };\r\nend;\r\n",
    );
    let root = std::env::temp_dir().join(format!("mizar-template-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/templates.miz");
    std::fs::write(&path, text).unwrap();
    let loader = FrontendSourceLoader::new(DiskSourceLoader::new(&root));
    let ids = InMemorySessionIdAllocator::new();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "07".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    let source = loader
        .load_source_unit(
            SourceUnitRequest {
                snapshot,
                input: SourceInput {
                    package_id: PackageId::new("app"),
                    module_path: ModulePath::new("templates"),
                    normalized_path: normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Disk { path: path.clone() },
                },
            },
            &ids,
        )
        .unwrap();
    let (output, witness) = Frontend::new(loader, NoImportedSummaries, MizarParserSeam)
        .run_loaded_with_comment_metadata(source.clone(), text)
        .unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let resolved = SurfaceResolvedArena::lower_edition_bound_frontend(
        &output,
        Some(&source),
        witness.as_ref(),
    )
    .unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root.join("src")).unwrap();
    std::fs::remove_dir(root).unwrap();

    let collector = TemplateTypeParameterSourceCollector::new(
        output.ast.as_ref().unwrap(),
        resolved.module(),
        &resolved,
    )
    .unwrap();
    let rows = collector.collect().unwrap();
    let owners = rows.bindings().iter().collect::<Vec<_>>();
    assert_eq!(owners.len(), 2);
    assert_ne!(
        owners[0].1.definition_block(),
        owners[1].1.definition_block()
    );
    let [first, arg1, x, arg2, y, second, arg3, z]: [SourceRange; 8] = text
        .match_indices("Ty")
        .map(|(start, name)| SourceRange {
            source_id: source.source_id,
            start,
            end: start + name.len(),
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let at = |byte| collector.navigation_at(source.source_id, byte);
    for (owner, declaration, uses) in [
        (owners[0].0, first, vec![x, y]),
        (owners[1].0, second, vec![z]),
    ] {
        for site in std::iter::once(&declaration).chain(&uses) {
            for byte in site.start..site.end {
                assert_eq!(at(byte), Some((owner, declaration, uses.clone())));
            }
            assert_eq!(at(site.end), None);
        }
    }
    for byte in [
        text.find("let").unwrap(),
        arg1.start,
        arg2.start,
        arg3.start,
    ] {
        assert_eq!(at(byte), None);
    }
    assert_eq!(
        collector.navigation_at(ids.next_source_id(snapshot).unwrap(), first.start),
        None
    );
}

#[test]
fn parsed_import_candidates_preserve_real_prelude_order_and_provenance() {
    let ast = parsed_import_ast(
        "import dep.logic as L, .sibling, ..common;\nimport app.{alpha, beta};\ndefinition\nend;",
    );
    let candidates = ImportPathCandidate::from_surface_ast(&ast).unwrap();
    assert_eq!(
        candidates
            .iter()
            .map(ImportPathCandidate::spelling)
            .collect::<Vec<_>>(),
        ["dep.logic", ".sibling", "..common", "app.alpha", "app.beta"]
    );
    assert_eq!(
        candidates
            .iter()
            .map(ImportPathCandidate::ordinal)
            .collect::<Vec<_>>(),
        [0, 1, 2, 3, 4]
    );
    assert_eq!(candidates[0].alias(), Some("L"));
    assert_eq!(candidates[0].prefix(), ImportPathPrefix::Unprefixed);
    assert_eq!(candidates[1].prefix(), ImportPathPrefix::Current);
    assert_eq!(candidates[2].prefix(), ImportPathPrefix::Parent);
    assert!(
        candidates[..3]
            .iter()
            .all(|candidate| candidate.branch_base_range().is_none())
    );
    for (candidate, member) in candidates[3..].iter().zip(["alpha", "beta"]) {
        assert_eq!(candidate.components(), ["app", member]);
        assert_eq!(
            candidate.branch_base_range(),
            candidates[3].branch_base_range()
        );
        assert!(candidate.branch_member_range().is_some());
    }
    assert_eq!(
        ImportPathCandidate::from_surface_ast(&parsed_import_ast("definition\nend;")),
        Some(Vec::new())
    );
}

#[test]
fn source_bound_frontend_resolves_real_paths_and_preserves_import_provenance() {
    let output = parsed_import_output(
        "import dep.logic as L, .sibling, ..common;\nimport app.{alpha, beta};\ndefinition\nend;",
        "dir.main",
    );
    let provider = fixture_provider();
    let resolution = ImportPathResolver::new(ModuleIndexInput::new(&provider))
        .resolve_frontend(&output, &output.source)
        .unwrap();
    assert!(!resolution.has_unresolved());
    assert_eq!(
        resolved_targets(&resolution),
        [
            "dep:logic",
            "app:dir.sibling",
            "app:common",
            "app:alpha",
            "app:beta"
        ]
    );
    assert_eq!(resolution.resolved()[0].alias(), "L");
    let candidates = ImportPathCandidate::from_surface_ast(output.ast.as_ref().unwrap()).unwrap();
    for (resolved, candidate) in resolution.resolved().iter().zip(&candidates) {
        assert_eq!(resolved.ordinal(), candidate.ordinal());
        assert_eq!(resolved.range(), candidate.range());
        assert_eq!(resolved.branch_base_range(), candidate.branch_base_range());
        assert_eq!(
            resolved.branch_member_range(),
            candidate.branch_member_range()
        );
    }
}

#[test]
fn parent_branch_miss_keeps_local_provenance_and_later_targets() {
    let output = parsed_import_output(
        "import ..dep.{absent, logic}, dep.logic as External, .sibling;",
        "dir.main",
    );
    let provider = fixture_provider();
    let result = ImportPathResolver::new(ModuleIndexInput::new(&provider))
        .resolve_frontend(&output, &output.source)
        .unwrap();
    let text = |range: SourceRange| {
        assert_eq!(range.source_id, output.source.source_id);
        &output.source.source_text[range.start..range.end]
    };

    assert_eq!(
        unresolved_classes(&result),
        [ImportPathFailureClass::UnknownModule]
    );
    let miss = &result.unresolved()[0];
    assert_eq!(miss.ordinal(), 0);
    assert_eq!(miss.spelling(), "..dep.absent");
    assert_eq!(text(miss.branch_base_range().unwrap()), "..dep");
    assert_eq!(text(miss.branch_member_range().unwrap()), "absent");
    assert!(miss.candidate_target().is_none());
    let partial = miss.partial().unwrap();
    assert_eq!(partial.package(), Some(&output.source.package_id));
    assert_eq!(partial.namespace_root(), None);
    assert!(partial.matched_prefix().is_empty());
    assert_eq!(partial.remaining_components(), ["dep", "absent"]);

    assert_eq!(
        resolved_targets(&result),
        ["app:dep.logic", "dep:logic", "app:dir.sibling"]
    );
    let resolved = result.resolved();
    assert_eq!(resolved[0].ordinal(), 1);
    assert_eq!(resolved[0].range(), miss.range());
    assert_eq!(text(resolved[0].branch_member_range().unwrap()), "logic");
    assert_eq!(resolved[1].alias(), "External");
}

#[test]
fn locked_import_candidates_recover_original_branch_and_alias_ranges() {
    use mizar_frontend::lexical_env::LexicalEnvironmentRequest;
    use mizar_session::{
        LoadedToOriginalRangeKind, TextRange, WorkspaceRoot, hash_text, normalize_source_text,
    };
    use std::fs;

    let root = std::env::temp_dir().join(format!("import-ranges-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='grove'\nversion='0.1.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    ).unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='grove'\nversion='0.1.0'\n",
    )
    .unwrap();
    for name in ["oak", "elm", "twig"] {
        fs::write(root.join(format!("src/{name}.miz")), "definition\nend;").unwrap();
    }
    // The comment repeats every spelling before its actual import occurrence.
    let raw = "\u{feff}::=🦉 grove oak elm Leaf=::\r\nimport grove.{oak,\r\n  elm},\r\n  .twig as Leaf;\r\n";
    fs::write(root.join("src/main.miz"), raw).unwrap();
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let locked = LockedWorkspace::read(&workspace, None).unwrap();
    let package = locked.members().next().unwrap().1.package_id.clone();
    let entry = ModuleId::new(package, ModulePath::new("main"));
    let mut observed = None;
    let graph = ModuleResolver::load_with_frontends(
        &workspace,
        &entry,
        hash_text(&normalize_source_text(raw).0),
        BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{:064x}",
            17
        ))
        .unwrap(),
        &InMemorySessionIdAllocator::new(),
        &BTreeMap::new(),
        |id, output, witness| {
            if id == &entry {
                assert!(witness.matches_output(output));
                let source = &output.source;
                let parsed =
                    ImportPathCandidate::from_surface_ast(output.ast.as_ref().unwrap()).unwrap();
                let prescan =
                    ImportPathCandidate::from_frontend_imports(&LexicalEnvironmentRequest {
                        source_id: source.source_id,
                        import_stubs: &output.preprocessed.import_stubs,
                        edition: source.edition.clone(),
                    })
                    .unwrap();
                observed = Some((parsed, prescan, source.clone()));
            }
            Ok(())
        },
    )
    .unwrap();
    fs::remove_dir_all(root).unwrap();

    let (parsed, prescan, source) = observed.unwrap();
    assert_eq!(graph.imports().source_id(), source.source_id);
    let disk = graph.source_comments(&entry).unwrap().original_text();
    assert_eq!(disk, raw);
    let map = source.loading_map.as_ref().unwrap();
    let original = |range: SourceRange| {
        source.line_map.validate_range(range).unwrap();
        let loaded = TextRange {
            start: range.start,
            end: range.end,
        };
        let mapped = map
            .original_range_for_loaded(range.source_id, loaded)
            .unwrap();
        assert_eq!(mapped.kind, LoadedToOriginalRangeKind::Exact);
        let span = mapped.original;
        let text = &disk[span.start..span.end];
        assert_eq!(&source.source_text[range.start..range.end], text);
        (span.start, text)
    };
    for candidates in [parsed, prescan] {
        let [oak, elm, twig] = candidates.as_slice() else {
            panic!("expected two branch members and one aliased import");
        };
        for (candidate, member) in [(oak, (48, "oak")), (elm, (56, "elm"))] {
            assert_eq!(
                candidate.branch_base_range().map(original),
                Some((41, "grove"))
            );
            assert_eq!(candidate.branch_member_range().map(original), Some(member));
            assert_eq!(candidate.alias_range(), None);
        }
        assert_eq!(twig.branch_base_range(), None);
        assert_eq!(twig.branch_member_range(), None);
        assert_eq!(twig.alias_range().map(original), Some((74, "Leaf")));
    }
}

#[test]
fn partial_namespace_keeps_import_prefix_and_alias_declaration_distinct() {
    use crate::names::{
        NamespaceFailureClass, NamespacePartialOrigin, NamespacePathCandidate,
        NamespacePathSegment, NamespaceResolutionOrigin, NamespaceResolver,
    };

    let text = "import dep.logic as Lib;\nthesis by Lib.Fact, Lib.extra.Fact;";
    let output = parsed_import_output(text, "main");
    let provider = fixture_provider();
    let index = ModuleIndexInput::new(&provider);
    let imports = ImportPathResolver::new(index)
        .resolve_frontend(&output, &output.source)
        .unwrap();
    assert!(imports.unresolved().is_empty());
    let [import] = imports.resolved() else {
        panic!("expected one resolved import");
    };
    let binding = import.binding().unwrap();
    assert_eq!(binding.matched_prefix(), ["dep"]);
    assert_eq!(binding.remaining_components(), ["logic"]);
    let first_span = |spelling: &str| {
        let start = text.find(spelling).unwrap();
        SourceRange {
            source_id: output.source.source_id,
            start,
            end: start + spelling.len(),
        }
    };
    assert_eq!(import.alias_range(), Some(first_span("Lib")));

    let ast = output.ast.as_ref().unwrap();
    let paths = ast
        .node_views()
        .filter_map(|node| node.as_namespace_path())
        .enumerate()
        .map(|(ordinal, path)| {
            let segments = path
                .child_views()
                .filter_map(|node| node.as_path_segment())
                .map(|segment| {
                    let spelling = import_segment(ast, ast.node(segment.id()).unwrap()).unwrap();
                    NamespacePathSegment::new(spelling, segment.range())
                })
                .collect();
            NamespacePathCandidate::new(segments, path.range(), ordinal)
        })
        .collect::<Vec<_>>();
    let namespaces = NamespaceResolver::new(index).resolve(
        &module_id("app", "main"),
        imports.resolved(),
        imports.unresolved(),
        &paths,
    );
    let ([resolved], [failed]) = (namespaces.resolved(), namespaces.unresolved()) else {
        panic!("expected Lib to resolve and Lib.extra to fail");
    };
    assert_eq!(resolved.target(), &module_id("dep", "logic"));
    assert_eq!(
        resolved.origin(),
        &NamespaceResolutionOrigin::ImportAlias {
            alias: "Lib".into(),
            alias_range: import.alias_range(),
        }
    );
    assert_eq!(
        failed.class(),
        NamespaceFailureClass::UnknownNamespaceSegment
    );
    assert_eq!(failed.spelling(), "Lib.extra");
    assert_eq!(failed.range(), first_span("Lib.extra"));
    let partial = failed.partial().unwrap();
    assert_eq!(partial.origin(), NamespacePartialOrigin::ImportAlias);
    assert_eq!(partial.matched_prefix(), ["Lib"]);
    assert_eq!(partial.remaining_segments(), ["extra"]);
    assert_eq!(partial.package(), Some(import.target().package()));
    let segment = failed.failed_segment().unwrap();
    assert_eq!(segment.spelling(), "extra");
    assert_eq!(segment.range(), first_span("extra"));
    assert!(failed.candidate_targets().is_empty());
    assert!(failed.import_dependencies().is_empty());
}

#[test]
fn source_bound_frontend_keeps_empty_and_typed_unresolved_imports_distinct() {
    let provider = fixture_provider();
    let resolver = ImportPathResolver::new(ModuleIndexInput::new(&provider));
    let empty = parsed_import_output("definition\nend;", "main");
    let result = resolver.resolve_frontend(&empty, &empty.source).unwrap();
    assert!(result.resolved().is_empty());
    assert!(result.unresolved().is_empty());

    let missing = parsed_import_output("import dep.absent;\ndefinition\nend;", "main");
    let result = resolver
        .resolve_frontend(&missing, &missing.source)
        .unwrap();
    assert!(result.resolved().is_empty());
    assert_eq!(
        unresolved_classes(&result),
        [ImportPathFailureClass::UnknownModule]
    );
    assert_eq!(result.unresolved()[0].ordinal(), 0);
    assert_eq!(result.unresolved()[0].spelling(), "dep.absent");
}

#[test]
fn source_bound_frontend_rejects_changed_source_ast_key_prescan_and_framing() {
    use mizar_syntax::{SurfaceNodeKind, SyntaxRecoveryKind};

    let output = parsed_import_output("import dep.logic;\ndefinition\nend;", "main");
    let provider = fixture_provider();
    let resolver = ImportPathResolver::new(ModuleIndexInput::new(&provider));
    assert!(resolver.resolve_frontend(&output, &output.source).is_some());

    let mut wrong_source = output.source.clone();
    wrong_source.module_path = ModulePath::new("other");
    assert!(resolver.resolve_frontend(&output, &wrong_source).is_none());

    let mut absent_ast = output.clone();
    absent_ast.ast = None;
    assert!(
        resolver
            .resolve_frontend(&absent_ast, &absent_ast.source)
            .is_none()
    );
    let mut absent_key = output.clone();
    absent_key.cache_keys.ast = None;
    assert!(
        resolver
            .resolve_frontend(&absent_key, &absent_key.source)
            .is_none()
    );

    let mut mismatched_ast = output.clone();
    mismatched_ast.ast = Some(rebuild_import_ast(output.ast.as_ref().unwrap(), |node| {
        if let SurfaceNodeKind::Token(token) = &mut node.kind
            && token.text.as_ref() == "logic"
        {
            token.text = "other".into();
        }
    }));
    assert!(
        resolver
            .resolve_frontend(&mismatched_ast, &mismatched_ast.source)
            .is_none()
    );

    let mut recovered = output.clone();
    recovered.ast = Some(rebuild_import_ast(output.ast.as_ref().unwrap(), |node| {
        if matches!(&node.kind, SurfaceNodeKind::Token(token) if token.text.as_ref() == "end") {
            node.kind = SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::SkippedToken);
        }
    }));
    assert!(
        resolver
            .resolve_frontend(&recovered, &recovered.source)
            .is_none()
    );

    let mut mismatched_prescan = output.clone();
    mismatched_prescan.preprocessed.import_stubs[0]
        .path
        .spelling = "dep.other".into();
    assert!(
        resolver
            .resolve_frontend(&mismatched_prescan, &mismatched_prescan.source)
            .is_none()
    );
    let mut invalid_span = output.clone();
    invalid_span.preprocessed.import_stubs[0].span.end = output.source.source_text.len() + 1;
    assert!(
        resolver
            .resolve_frontend(&invalid_span, &invalid_span.source)
            .is_none()
    );

    let mut changed_text = output.clone();
    changed_text.source.source_text = output
        .source
        .source_text
        .replacen("import", "imporX", 1)
        .into();
    let expected_source = changed_text.source.clone();
    assert!(
        resolver
            .resolve_frontend(&changed_text, &expected_source)
            .is_none()
    );
}

#[test]
fn parsed_imports_reserve_mml_but_leave_std_ordinary() {
    let packages = vec![
        package("app"),
        package("dep"),
        package("std"),
        package("mml_pkg"),
    ];
    let bindings = vec![
        namespace(NamespaceRoot::PackageName, &["app"], "app"),
        namespace(NamespaceRoot::PackageName, &["dep"], "dep"),
        namespace(NamespaceRoot::PackageName, &["std"], "std"),
        namespace(NamespaceRoot::Std, &[], "mml_pkg"),
    ];
    let modules = vec![
        workspace_module("app", "main"),
        workspace_module("app", "mml.core"),
        workspace_module("app", "std.core"),
        workspace_module("dep", "logic"),
        workspace_module("dep", "mml"),
        workspace_module("std", "core"),
        workspace_module("mml_pkg", "core"),
    ];
    let bound = WorkspaceStubModuleIndexProvider::new(
        packages.clone(),
        bindings.clone(),
        modules.clone(),
        Vec::new(),
    );
    let unbound = WorkspaceStubModuleIndexProvider::new(
        packages,
        bindings[..3].to_vec(),
        modules,
        Vec::new(),
    );
    let resolve = |text: &str, provider: &WorkspaceStubModuleIndexProvider| {
        let ast = parsed_import_ast(text);
        let candidates = ImportPathCandidate::from_surface_ast(&ast).unwrap();
        assert_eq!(candidates.len(), 1);
        ImportPathResolver::new(ModuleIndexInput::new(provider))
            .resolve(&module_id("app", "main"), &candidates)
    };

    let mml = resolve("import mml.core;", &bound);
    assert_eq!(mml.resolved()[0].target(), &module_id("mml_pkg", "core"));
    assert_eq!(
        unresolved_classes(&resolve("import mml.core;", &unbound)),
        [ImportPathFailureClass::UnknownNamespaceOrPackage]
    );
    for text in ["import dep.logic as mml;", "import dep.mml;"] {
        assert_eq!(
            unresolved_classes(&resolve(text, &bound)),
            [ImportPathFailureClass::AliasRootConflict],
            "{text}"
        );
    }
    let std_package = resolve("import std.core;", &bound);
    assert_eq!(
        std_package.resolved()[0].target(),
        &module_id("std", "core")
    );
    let std_alias = resolve("import dep.logic as std;", &bound);
    assert_eq!(std_alias.resolved()[0].alias(), "std");
    let local = WorkspaceStubModuleIndexProvider::new(
        vec![package("app")],
        vec![namespace(NamespaceRoot::PackageName, &["app"], "app")],
        vec![
            workspace_module("app", "main"),
            workspace_module("app", "std.core"),
        ],
        Vec::new(),
    );
    let std_local = resolve("import std.core;", &local);
    assert_eq!(
        std_local.resolved()[0].target(),
        &module_id("app", "std.core")
    );
}

#[test]
fn parsed_import_candidates_reject_real_incomplete_framing_and_late_recovery() {
    for text in [
        "import dep.logic",
        "import dep.logic as ;",
        "import dep.logic, ;",
        "import app.{alpha,};",
        "import app.{alpha;",
        "import dep.logic;\nimport app.{alpha;",
        "definition\nend;\nimport dep.logic;",
    ] {
        let ast = parsed_import_ast(text);
        if matches!(
            text,
            "import dep.logic"
                | "import dep.logic as ;"
                | "import dep.logic, ;"
                | "import app.{alpha;"
        ) {
            assert!(
                !ast.node_views().any(|node| node.is_recovered()),
                "parser must expose malformed framing without recovery: {text}"
            );
        }
        assert!(
            ImportPathCandidate::from_surface_ast(&ast).is_none(),
            "{text}"
        );
    }
}

#[test]
fn late_import_keeps_its_resolved_origin_without_an_import_projection() {
    use crate::resolved_ast::{NodeResolutionState, RecoveryState, SurfaceResolvedArena};
    use mizar_frontend::orchestration::DiagnosticCode;
    use mizar_syntax::{SurfaceNodeKind::TheoremItem, SyntaxRecoveryKind};

    let output = parsed_import_output(
        include_str!("../../../../tests/miz/fail/parser/fail_parser_import_late_001.miz"),
        "main",
    );
    assert_eq!(output.diagnostics.len(), 1);
    assert_eq!(
        output.diagnostics[0].code,
        DiagnosticCode::Syntax("unexpected_top_level_token".into())
    );
    let source = &output.source;
    let module = ModuleId::new(source.package_id.clone(), source.module_path.clone());
    let ast = output.ast.as_ref().unwrap();
    let lowered = SurfaceResolvedArena::lower(ast, &module).unwrap();
    let items = ast
        .node_views()
        .find_map(|node| node.as_item_list())
        .unwrap();
    let skipped = SurfaceNodeKind::ErrorRecovery(SyntaxRecoveryKind::SkippedToken);
    let expected = [
        (TheoremItem, "theorem T: thesis;", RecoveryState::Normal),
        (skipped, "import Late.Module;", RecoveryState::Recovered),
        (TheoremItem, "theorem U: thesis;", RecoveryState::Normal),
    ];
    assert_eq!(items.children().len(), expected.len());
    for (&item, (kind, text, recovery)) in items.children().iter().zip(expected) {
        let surface = ast.node_view(item).unwrap();
        let range = surface.range();
        assert_eq!(&source.source_text[range.start..range.end], text);
        assert_eq!(surface.kind(), &kind);
        assert_eq!(surface.is_recovered(), recovery == RecoveryState::Recovered);

        let id = lowered.resolved_node_for(surface.id()).unwrap();
        let resolved = lowered.arena().node(id).unwrap();
        assert_eq!(id.index(), surface.id().index());
        assert_eq!(resolved.kind(), surface.kind());
        assert_eq!(resolved.recovery(), recovery);
        let origin = resolved.origin();
        assert_eq!(origin.source_id(), source.source_id);
        assert_eq!(origin.module_id(), &module);
        assert_eq!(origin.anchor(), &SourceAnchor::Range(range));
        assert_eq!(
            origin.structural_path(),
            &[u32::try_from(surface.id().index()).unwrap()]
        );
        assert_eq!(origin.is_recovered(), surface.is_recovered());
        assert_eq!(origin.import_edge(), None);
        assert_eq!(resolved.resolution(), NodeResolutionState::NotApplicable);
        assert_eq!(resolved.reference_key(), None);
    }
    assert_eq!(ImportPathCandidate::from_surface_ast(ast), None);
}

fn rebuild_import_ast(
    ast: &mizar_syntax::SurfaceAst,
    mut change: impl FnMut(&mut mizar_syntax::SurfaceNode),
) -> mizar_syntax::SurfaceAst {
    use mizar_syntax::{SurfaceAstBuilder, SurfaceNodeKind};
    let mut builder = SurfaceAstBuilder::new(ast.source_id);
    let mut ids = Vec::new();
    for original in ast.nodes() {
        let mut node = original.clone();
        change(&mut node);
        let children = node.children.iter().map(|id| ids[id.index()]).collect();
        let id = match node.kind {
            SurfaceNodeKind::Token(token) => builder.add_token(token.kind, token.text, node.range),
            SurfaceNodeKind::ErrorRecovery(kind) => {
                builder.add_recovery(kind, node.range, children)
            }
            kind => builder.add_node(kind, node.range, children),
        };
        ids.push(id);
    }
    builder.finish(Some(ids[ast.root().unwrap().index()]), None)
}

#[test]
fn parsed_import_candidates_reject_structural_and_source_mutations() {
    use mizar_syntax::SurfaceNodeKind;
    let ast = parsed_import_ast("import dep.logic as L;\ndefinition\nend;");
    let candidate = ImportPathCandidate::from_surface_ast(&ast).unwrap();
    let alias_range = candidate[0].alias_range().unwrap();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "19".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    let ids = InMemorySessionIdAllocator::new();
    let _ = ids.next_source_id(snapshot).unwrap();
    let foreign = ids.next_source_id(snapshot).unwrap();
    for change in 0..6 {
        let changed = rebuild_import_ast(&ast, |node| match change {
            0 if matches!(node.kind, SurfaceNodeKind::CompilationUnit) => {
                node.kind = SurfaceNodeKind::PlaceholderItem;
            }
            1 if matches!(node.kind, SurfaceNodeKind::ImportItem) => {
                node.children.pop();
            }
            2 if matches!(node.kind, SurfaceNodeKind::ImportAliasDecl) => {
                node.range.source_id = foreign;
            }
            3 if matches!(node.kind, SurfaceNodeKind::ImportAliasDecl) => {
                node.range.start = node.range.end + 1;
            }
            4 if matches!(node.kind, SurfaceNodeKind::PathSegment) && node.range == alias_range => {
                node.kind = SurfaceNodeKind::RelativePrefix;
            }
            5 if matches!(node.kind, SurfaceNodeKind::PathSegment) && node.range == alias_range => {
                node.range.end += 1;
            }
            _ => {}
        });
        assert!(
            ImportPathCandidate::from_surface_ast(&changed).is_none(),
            "case {change}"
        );
    }
}

#[test]
fn parsed_import_candidates_ignore_nested_nonimport_recovery_and_imports() {
    use mizar_syntax::{SurfaceAstBuilder, SurfaceNodeKind, SyntaxRecoveryKind};
    let source = source_id();
    let range = SourceRange {
        source_id: source,
        start: 0,
        end: 1,
    };
    let mut builder = SurfaceAstBuilder::new(source);
    let recovery = builder.add_recovery(SyntaxRecoveryKind::SkippedToken, range, Vec::new());
    let nested_import = builder.add_node(SurfaceNodeKind::ImportItem, range, Vec::new());
    let item = builder.add_node(
        SurfaceNodeKind::PlaceholderItem,
        range,
        vec![recovery, nested_import],
    );
    let items = builder.add_node(SurfaceNodeKind::ItemList, range, vec![item]);
    let unit = builder.add_node(SurfaceNodeKind::CompilationUnit, range, vec![items]);
    let root = builder.add_node(SurfaceNodeKind::Root, range, vec![unit]);
    let ast = builder.finish(Some(root), None);
    assert_eq!(
        ImportPathCandidate::from_surface_ast(&ast),
        Some(Vec::new())
    );
}

#[test]
fn frontend_import_candidates_preserve_real_preprocessed_provenance() {
    use mizar_frontend::{
        lexical_env::LexicalEnvironmentRequest,
        preprocess::preprocess,
        source::{FrontendSourceLoader, SourceUnitLoader, SourceUnitRequest, register_source_unit},
        span_bridge::SpanBridge,
    };
    use mizar_session::{DiskSourceLoader, SourceInput, SourceOriginInput, normalize_path};

    let root = std::env::temp_dir().join(format!(
        "mizar-resolve-provisional-imports-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path = root.join("src/dir/main.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "16".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    let ids = InMemorySessionIdAllocator::new();
    for (case, text) in [
        "\u{feff}::: imports\r\nimport dep.logic as L, .sibling, ..common;\r\nimport app.{alpha, beta};\r\ndefinition\r\nend;",
        "import dep.logic as ;\ndefinition\nend;",
        "definition\nend;",
    ]
    .into_iter()
    .enumerate()
    {
        std::fs::write(&path, text).unwrap();
        let source = FrontendSourceLoader::new(DiskSourceLoader::new(&root))
            .load_source_unit(
                SourceUnitRequest {
                    snapshot,
                    input: SourceInput {
                        package_id: PackageId::new("app"),
                        module_path: ModulePath::new("dir.main"),
                        normalized_path: normalize_path(&root, &path).unwrap(),
                        edition: Edition::new("2026"),
                        origin: SourceOriginInput::Disk { path: path.clone() },
                    },
                },
                &ids,
            )
            .unwrap();
        let mut bridge = SpanBridge::new();
        register_source_unit(&mut bridge, &source).unwrap();
        let preprocessed = preprocess(&source, &mut bridge).unwrap();
        let request = LexicalEnvironmentRequest {
            source_id: source.source_id,
            import_stubs: &preprocessed.import_stubs,
            edition: source.edition.clone(),
        };
        let candidates = ImportPathCandidate::from_frontend_imports(&request).unwrap();
        assert_eq!(candidates.len(), [5, 1, 0][case]);
        assert_eq!(preprocessed.diagnostics.is_empty(), case != 1);
        for (ordinal, (candidate, stub)) in candidates.iter().zip(request.import_stubs).enumerate() {
            assert_eq!(candidate.ordinal(), ordinal);
            assert_eq!(candidate.range(), stub.span);
            assert_eq!(candidate.range().source_id, source.source_id);
            assert_eq!(candidate.alias(), stub.alias.as_ref().map(|alias| alias.spelling.as_ref()));
            assert_eq!(candidate.alias_range(), stub.alias.as_ref().map(|alias| alias.span));
            assert!(!candidate.recovered()); // No AST recovery claim is available in this request.
        }
        if case == 1 {
            assert_eq!(candidates[0].spelling(), "dep.logic");
        }
        if case != 0 {
            assert!(candidates.iter().all(|candidate| candidate.branch_base_range().is_none()));
            continue;
        }
        assert!(source.loading_map.is_some());
        assert_eq!(preprocessed.doc_comments.len(), 1);
        assert_eq!(
            candidates.iter().map(ImportPathCandidate::spelling).collect::<Vec<_>>(),
            ["dep.logic", ".sibling", "..common", "app.alpha", "app.beta"]
        );
        assert_eq!(candidates[0].prefix(), ImportPathPrefix::Unprefixed);
        assert_eq!(candidates[1].prefix(), ImportPathPrefix::Current);
        assert_eq!(candidates[2].prefix(), ImportPathPrefix::Parent);
        let loaded_text = |range: SourceRange| &source.source_text[range.start..range.end];
        assert_eq!(loaded_text(candidates[0].alias_range().unwrap()), "L");
        assert_eq!(loaded_text(candidates[1].range()), ".sibling");
        assert!(candidates[..3].iter().all(|candidate| candidate.branch_base_range().is_none()
            && candidate.branch_member_range().is_none()));
        for (candidate, member) in candidates[3..].iter().zip(["alpha", "beta"]) {
            assert_eq!(loaded_text(candidate.branch_base_range().unwrap()), "app");
            assert_eq!(loaded_text(candidate.branch_member_range().unwrap()), member);
        }
        let provider = fixture_provider(); // Module-index fixture, not a lexical-summary producer.
        let resolution = ImportPathResolver::new(ModuleIndexInput::new(&provider))
            .resolve(&module_id("app", "dir.main"), &candidates);
        assert!(!resolution.has_unresolved());
        assert_eq!(resolved_targets(&resolution), ["dep:logic", "app:dir.sibling", "app:common", "app:alpha", "app:beta"]);
        assert_eq!(resolution.resolved()[0].alias(), "L");
        for (resolved, candidate) in resolution.resolved().iter().zip(&candidates) {
            assert_eq!(resolved.ordinal(), candidate.ordinal());
            assert_eq!(resolved.range(), candidate.range());
            assert_eq!(resolved.branch_base_range(), candidate.branch_base_range());
            assert_eq!(resolved.branch_member_range(), candidate.branch_member_range());
        }
        // Mutate every range location independently; no partial batch may survive.
        for index in 0..6 {
            for wrong_source in [false, true] {
                let mut stubs = preprocessed.import_stubs.clone();
                let range = match index {
                    0 => &mut stubs[0].span,
                    1 => &mut stubs[0].path.span,
                    2 => &mut stubs[0].path.source_segments[0],
                    3 => &mut stubs[0].alias.as_mut().unwrap().span,
                    4 => &mut stubs[3].path.source_segments[0],
                    _ => &mut stubs[3].path.source_segments[1],
                };
                if wrong_source {
                    range.source_id = ids.next_source_id(snapshot).unwrap();
                } else {
                    range.start = range.end + 1;
                }
                assert!(ImportPathCandidate::from_frontend_imports(&LexicalEnvironmentRequest {
                    import_stubs: &stubs,
                    ..request.clone()
                }).is_none());
            }
        }
        for count in [0, 3] {
            let mut stubs = preprocessed.import_stubs.clone();
            stubs[0].path.source_segments = vec![stubs[0].path.span; count];
            assert!(ImportPathCandidate::from_frontend_imports(&LexicalEnvironmentRequest {
                import_stubs: &stubs,
                ..request.clone()
            }).is_none());
        }
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn acyclic_fixture_builds_expected_graph_and_dependency_first_order() {
    let provider = fixture_provider();
    let graph = ImportGraphBuilder::new(ModuleIndexInput::new(&provider))
        .build(&[
            module_candidates(
                module_id("app", "main"),
                vec![
                    candidate("dep", "logic", 20, 24, 2),
                    candidate("app", "util", 10, 14, 0),
                    candidate("dep", "logic", 30, 34, 1),
                    candidate("dep", "logic", 25, 29, 1),
                ],
            ),
            module_candidates(
                module_id("app", "util"),
                vec![candidate("dep", "logic", 40, 44, 0)],
            ),
            module_candidates(module_id("dep", "logic"), Vec::new()),
        ])
        .unwrap();

    assert!(!graph.has_cycles());
    assert_eq!(
        module_paths(graph.graph().nodes()),
        vec!["app:main", "app:util", "dep:logic"]
    );
    assert_eq!(
        edge_paths(graph.graph().edges()),
        vec![
            ("app:main", "app:util", 0, (10, 14)),
            ("app:main", "dep:logic", 1, (25, 29)),
            ("app:util", "dep:logic", 0, (40, 44)),
        ]
    );
    assert_eq!(
        module_paths(graph.graph().topological_order()),
        vec!["dep:logic", "app:util", "app:main"]
    );
}

#[test]
fn independent_acyclic_components_use_canonical_ready_ties() {
    let provider = fixture_provider();
    let graph = ImportGraphBuilder::new(ModuleIndexInput::new(&provider))
        .build(&[
            module_candidates(
                module_id("app", "main"),
                vec![candidate("app", "util", 10, 14, 0)],
            ),
            module_candidates(
                module_id("app", "alpha"),
                vec![candidate("dep", "logic", 20, 24, 0)],
            ),
            module_candidates(module_id("app", "util"), Vec::new()),
            module_candidates(module_id("app", "beta"), Vec::new()),
            module_candidates(module_id("dep", "logic"), Vec::new()),
        ])
        .unwrap();

    assert_eq!(
        module_paths(graph.graph().topological_order()),
        vec!["app:beta", "app:util", "app:main", "dep:logic", "app:alpha",]
    );
}

#[test]
fn cycle_fixture_is_rejected_deterministically() {
    let provider = fixture_provider();
    let first = ImportGraphBuilder::new(ModuleIndexInput::new(&provider))
        .build(&cycle_fixture_one())
        .unwrap();
    let second = ImportGraphBuilder::new(ModuleIndexInput::new(&provider))
        .build(&cycle_fixture_two())
        .unwrap();

    assert_eq!(first, second);
    assert!(first.has_cycles());
    assert_eq!(first.cycles().len(), 1);
    assert_eq!(
        module_paths(first.cycles()[0].modules()),
        vec!["app:main", "app:util"]
    );
    assert_eq!(
        edge_paths(first.cycles()[0].edges()),
        vec![
            ("app:main", "app:util", 0, (10, 14)),
            ("app:util", "app:main", 0, (20, 24)),
        ]
    );
    assert_eq!(
        module_paths(first.graph().topological_order()),
        vec!["dep:logic", "app:facade"]
    );
    assert_eq!(
        edge_paths(first.graph().edges()),
        vec![("app:facade", "dep:logic", 0, (30, 34))]
    );
}

#[test]
fn self_cycle_is_rejected_deterministically() {
    let provider = fixture_provider();
    let graph = ImportGraphBuilder::new(ModuleIndexInput::new(&provider))
        .build(&[module_candidates(
            module_id("app", "main"),
            vec![candidate("app", "main", 50, 54, 0)],
        )])
        .unwrap();

    assert!(graph.has_cycles());
    assert_eq!(module_paths(graph.cycles()[0].modules()), vec!["app:main"]);
    assert!(graph.graph().nodes().is_empty());
    assert!(graph.graph().edges().is_empty());
    assert!(graph.graph().topological_order().is_empty());
}

#[test]
fn independent_cycles_sort_by_source_provenance() {
    let provider = fixture_provider();
    let graph = ImportGraphBuilder::new(ModuleIndexInput::new(&provider))
        .build(&[
            module_candidates(
                module_id("app", "alpha"),
                vec![candidate("app", "beta", 100, 104, 0)],
            ),
            module_candidates(
                module_id("app", "beta"),
                vec![candidate("app", "alpha", 110, 114, 0)],
            ),
            module_candidates(
                module_id("app", "yankee"),
                vec![candidate("app", "zulu", 10, 14, 0)],
            ),
            module_candidates(
                module_id("app", "zulu"),
                vec![candidate("app", "yankee", 20, 24, 0)],
            ),
        ])
        .unwrap();

    assert_eq!(graph.cycles().len(), 2);
    assert_eq!(
        module_paths(graph.cycles()[0].modules()),
        vec!["app:yankee", "app:zulu"]
    );
    assert_eq!(
        module_paths(graph.cycles()[1].modules()),
        vec!["app:alpha", "app:beta"]
    );
}

#[test]
fn unknown_modules_are_rejected_before_graph_publication() {
    let provider = fixture_provider();
    let builder = ImportGraphBuilder::new(ModuleIndexInput::new(&provider));

    let unknown_source = builder
        .build(&[module_candidates(module_id("missing", "main"), Vec::new())])
        .unwrap_err();
    match unknown_source {
        ImportGraphBuildError::UnknownSourceModule { module, lookup } => {
            assert_eq!(module_key(&module), "missing:main");
            match *lookup {
                ModuleIndexProviderError::UnknownModule { module } => {
                    assert_eq!(module.package.as_str(), "missing");
                    assert_eq!(module.path.as_str(), "main");
                }
                other => panic!("expected unknown source module lookup, got {other:?}"),
            }
        }
        other => panic!("expected unknown source module, got {other:?}"),
    }

    let unknown_target = builder
        .build(&[module_candidates(
            module_id("app", "main"),
            vec![candidate("missing", "dep", 60, 64, 0)],
        )])
        .unwrap_err();
    match unknown_target {
        ImportGraphBuildError::UnknownTargetModule {
            source,
            target,
            range: actual_range,
            ordinal,
            lookup,
        } => {
            assert_eq!(module_key(&source), "app:main");
            assert_eq!(module_key(&target), "missing:dep");
            assert_eq!(actual_range, range(60, 64));
            assert_eq!(ordinal, 0);
            match *lookup {
                ModuleIndexProviderError::UnknownModule { module } => {
                    assert_eq!(module.package.as_str(), "missing");
                    assert_eq!(module.path.as_str(), "dep");
                }
                other => panic!("expected unknown target module lookup, got {other:?}"),
            }
        }
        other => panic!("expected unknown target module, got {other:?}"),
    }
}

#[test]
fn aliases_do_not_change_canonical_targets_or_graph_candidates() {
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let resolution = ImportPathResolver::new(input).resolve(
        &module_id("app", "main"),
        &[
            path_candidate(
                &["dep", "logic"],
                ImportPathPrefix::Unprefixed,
                None,
                10,
                14,
                0,
            ),
            path_candidate(
                &["dep", "logic"],
                ImportPathPrefix::Unprefixed,
                Some("LogicAlias"),
                20,
                24,
                1,
            )
            .with_alias_range(range(25, 35)),
        ],
    );

    assert!(resolution.unresolved().is_empty());
    assert_eq!(
        resolved_imports(&resolution),
        vec![
            ("dep:logic".to_owned(), "logic".to_owned(), None),
            (
                "dep:logic".to_owned(),
                "LogicAlias".to_owned(),
                Some("LogicAlias".to_owned())
            ),
        ]
    );

    let graph_candidates = resolution.module_candidates(module_id("app", "main"));
    assert_eq!(
        graph_candidates
            .imports()
            .iter()
            .map(|candidate| module_key(candidate.target()).to_owned())
            .collect::<Vec<_>>(),
        vec!["dep:logic", "dep:logic"]
    );
}

#[test]
fn relative_prefixes_use_dot_separated_module_directories() {
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let nested = ImportPathResolver::new(input).resolve(
        &module_id("app", "dir.main"),
        &[
            path_candidate(&["sibling"], ImportPathPrefix::Current, None, 10, 14, 0),
            path_candidate(&["common"], ImportPathPrefix::Parent, None, 20, 24, 1),
            path_candidate(&["missing"], ImportPathPrefix::Current, None, 25, 29, 2),
        ],
    );

    assert_eq!(
        resolved_targets(&nested),
        vec!["app:dir.sibling", "app:common"]
    );
    assert_eq!(
        unresolved_classes(&nested),
        vec![ImportPathFailureClass::UnknownModule]
    );
    assert_eq!(
        nested.unresolved()[0]
            .partial()
            .and_then(ImportPathPartialCandidate::package)
            .map(PackageId::as_str),
        Some("app")
    );
    assert_eq!(
        nested.unresolved()[0]
            .partial()
            .map(ImportPathPartialCandidate::remaining_components),
        Some(&["dir".to_owned(), "missing".to_owned()][..])
    );

    let recovered = ImportPathResolver::new(input).resolve(
        &module_id("app", "main"),
        &[
            path_candidate(&["util"], ImportPathPrefix::Parent, None, 30, 34, 0),
            path_candidate(&["util"], ImportPathPrefix::Unprefixed, None, 40, 44, 1),
        ],
    );

    assert_eq!(resolved_targets(&recovered), vec!["app:util"]);
    assert_eq!(
        unresolved_classes(&recovered),
        vec![ImportPathFailureClass::RelativePathEscapesPackage]
    );
}

#[test]
fn namespace_bindings_win_over_package_local_fallback() {
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let resolution = ImportPathResolver::new(input).resolve(
        &module_id("app", "main"),
        &[
            path_candidate(
                &["dep", "logic"],
                ImportPathPrefix::Unprefixed,
                None,
                10,
                14,
                0,
            ),
            path_candidate(&["util"], ImportPathPrefix::Unprefixed, None, 20, 24, 1),
            path_candidate(
                &["pub", "math", "logic"],
                ImportPathPrefix::Unprefixed,
                None,
                30,
                34,
                2,
            ),
            path_candidate(
                &["dep", "missing"],
                ImportPathPrefix::Unprefixed,
                None,
                40,
                44,
                3,
            ),
            path_candidate(
                &["mml", "missing"],
                ImportPathPrefix::Unprefixed,
                None,
                50,
                54,
                4,
            ),
        ],
    );

    assert_eq!(
        resolved_targets(&resolution),
        vec!["dep:logic", "app:util", "dep:logic"]
    );
    assert_eq!(
        unresolved_classes(&resolution),
        vec![
            ImportPathFailureClass::UnknownModule,
            ImportPathFailureClass::UnknownNamespaceOrPackage,
        ]
    );
    assert_eq!(
        resolution.unresolved()[0]
            .partial()
            .and_then(ImportPathPartialCandidate::package)
            .map(PackageId::as_str),
        Some("dep")
    );
    assert_eq!(
        resolution.unresolved()[1]
            .partial()
            .and_then(ImportPathPartialCandidate::namespace_root),
        Some(NamespaceRoot::Std)
    );
}

#[test]
fn unresolved_imports_do_not_abort_later_candidates() {
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let resolution = ImportPathResolver::new(input).resolve(
        &module_id("app", "main"),
        &[
            path_candidate(&["missing"], ImportPathPrefix::Unprefixed, None, 10, 14, 0),
            path_candidate(&["util"], ImportPathPrefix::Unprefixed, None, 20, 24, 1),
            path_candidate(&["logic"], ImportPathPrefix::Unprefixed, None, 30, 34, 2)
                .with_recovered(),
        ],
    );

    assert_eq!(resolved_targets(&resolution), vec!["app:util"]);
    assert_eq!(
        unresolved_classes(&resolution),
        vec![
            ImportPathFailureClass::UnknownModule,
            ImportPathFailureClass::RecoveredSyntax,
        ]
    );
    assert!(resolution.unresolved()[1].recovered());
    assert_eq!(
        resolution.unresolved()[1].components(),
        &["logic".to_owned()]
    );
}

#[test]
fn duplicate_aliases_and_reserved_aliases_are_unresolved_deterministically() {
    let provider = fixture_provider();
    let input = ModuleIndexInput::new(&provider);
    let resolution = ImportPathResolver::new(input).resolve(
        &module_id("app", "main"),
        &[
            path_candidate(
                &["dep", "logic"],
                ImportPathPrefix::Unprefixed,
                Some("Shared"),
                10,
                14,
                0,
            )
            .with_alias_range(range(15, 21)),
            path_candidate(
                &["util"],
                ImportPathPrefix::Unprefixed,
                Some("Shared"),
                20,
                24,
                1,
            )
            .with_alias_range(range(25, 31))
            .with_branch_provenance(range(22, 24), range(25, 31)),
            path_candidate(
                &["dep", "logic"],
                ImportPathPrefix::Unprefixed,
                Some("Logic"),
                30,
                34,
                2,
            )
            .with_branch_provenance(range(32, 33), range(33, 34)),
            path_candidate(
                &["dep", "logic"],
                ImportPathPrefix::Unprefixed,
                Some("Logic"),
                40,
                44,
                3,
            ),
            path_candidate(
                &["dep", "logic"],
                ImportPathPrefix::Unprefixed,
                Some("mml"),
                50,
                54,
                4,
            )
            .with_alias_range(range(55, 58)),
        ],
    );

    assert_eq!(
        resolved_imports(&resolution),
        vec![
            (
                "dep:logic".to_owned(),
                "Logic".to_owned(),
                Some("Logic".to_owned())
            ),
            (
                "dep:logic".to_owned(),
                "Logic".to_owned(),
                Some("Logic".to_owned())
            ),
        ]
    );
    assert_eq!(
        resolution
            .resolved()
            .iter()
            .map(|candidate| {
                (
                    candidate.branch_base_range().map(range_key),
                    candidate.branch_member_range().map(range_key),
                )
            })
            .collect::<Vec<_>>(),
        vec![(Some((32, 33)), Some((33, 34))), (None, None)]
    );
    assert_eq!(
        unresolved_classes(&resolution),
        vec![
            ImportPathFailureClass::DuplicateAlias,
            ImportPathFailureClass::DuplicateAlias,
            ImportPathFailureClass::AliasRootConflict,
        ]
    );
    assert_eq!(
        resolution
            .unresolved()
            .iter()
            .map(|candidate| (
                candidate.alias().map(str::to_owned),
                candidate.alias_range().map(range_key),
                candidate.candidate_target().map(module_key),
            ))
            .collect::<Vec<_>>(),
        vec![
            (Some("Shared".to_owned()), Some((15, 21)), Some("dep:logic")),
            (Some("Shared".to_owned()), Some((25, 31)), Some("app:util")),
            (Some("mml".to_owned()), Some((55, 58)), None),
        ]
    );
    assert_eq!(
        resolution.unresolved()[1]
            .branch_base_range()
            .map(range_key),
        Some((22, 24))
    );
    assert_eq!(
        resolution.unresolved()[1]
            .branch_member_range()
            .map(range_key),
        Some((25, 31))
    );
}

fn cycle_fixture_one() -> Vec<ModuleImportCandidates> {
    vec![
        module_candidates(
            module_id("app", "main"),
            vec![candidate("app", "util", 10, 14, 0)],
        ),
        module_candidates(
            module_id("app", "util"),
            vec![candidate("app", "main", 20, 24, 0)],
        ),
        module_candidates(
            module_id("app", "facade"),
            vec![candidate("dep", "logic", 30, 34, 0)],
        ),
        module_candidates(module_id("dep", "logic"), Vec::new()),
    ]
}

fn cycle_fixture_two() -> Vec<ModuleImportCandidates> {
    vec![
        module_candidates(module_id("dep", "logic"), Vec::new()),
        module_candidates(
            module_id("app", "facade"),
            vec![candidate("dep", "logic", 30, 34, 0)],
        ),
        module_candidates(
            module_id("app", "util"),
            vec![candidate("app", "main", 20, 24, 0)],
        ),
        module_candidates(
            module_id("app", "main"),
            vec![candidate("app", "util", 10, 14, 0)],
        ),
    ]
}

fn module_candidates(
    module: ModuleId,
    imports: Vec<ImportEdgeCandidate>,
) -> ModuleImportCandidates {
    ModuleImportCandidates::new(module, imports)
}

fn candidate(
    package: &str,
    path: &str,
    start: usize,
    end: usize,
    ordinal: usize,
) -> ImportEdgeCandidate {
    ImportEdgeCandidate::new(module_id(package, path), range(start, end), ordinal)
}

fn path_candidate(
    components: &[&str],
    prefix: ImportPathPrefix,
    alias: Option<&str>,
    start: usize,
    end: usize,
    ordinal: usize,
) -> ImportPathCandidate {
    ImportPathCandidate::new(
        components
            .iter()
            .map(|component| (*component).to_owned())
            .collect(),
        prefix,
        alias.map(str::to_owned),
        range(start, end),
        ordinal,
    )
}

fn fixture_provider() -> WorkspaceStubModuleIndexProvider {
    WorkspaceStubModuleIndexProvider::new(
        vec![package("app"), package("dep")],
        vec![
            namespace(NamespaceRoot::PackageName, &["app"], "app"),
            namespace(NamespaceRoot::PackageName, &["dep"], "dep"),
            namespace(NamespaceRoot::Pub, &["math"], "dep"),
        ],
        vec![
            workspace_module("app", "main"),
            workspace_module("app", "util"),
            workspace_module("app", "common"),
            workspace_module("app", "dir.main"),
            workspace_module("app", "dir.sibling"),
            workspace_module("app", "dep.logic"),
            workspace_module("app", "dep.missing"),
            workspace_module("app", "mml.missing"),
            workspace_module("app", "facade"),
            workspace_module("app", "alpha"),
            workspace_module("app", "beta"),
            workspace_module("app", "yankee"),
            workspace_module("app", "zulu"),
            dependency_module("dep", "logic"),
            dependency_module("dep", "algebra.group"),
        ],
        vec![DependencyModuleSummaryRef {
            module: indexed_module("dep", "logic"),
            artifact: "dep.logic.summary".to_owned(),
            content_hash: Hash::from_bytes([9; Hash::BYTE_LEN]),
        }],
    )
}

fn namespace(root: NamespaceRoot, prefix: &[&str], package_id: &str) -> NamespaceIndexEntry {
    NamespaceIndexEntry {
        root,
        prefix: prefix
            .iter()
            .map(|component| (*component).to_owned())
            .collect(),
        package_id: PackageId::new(package_id),
    }
}

fn package(package_id: &str) -> PackageIndexEntry {
    PackageIndexEntry {
        package_id: PackageId::new(package_id),
        version: Version::new(0, 1, 0),
        edition: Edition::new("2026"),
        source: PackageIndexSource::Workspace {
            package_root: format!("/workspace/{package_id}"),
            source_root: format!("/workspace/{package_id}/src"),
            manifest_path: format!("/workspace/{package_id}/mizar.toml"),
        },
        dependencies: Vec::new(),
    }
}

fn workspace_module(package_id: &str, path: &str) -> crate::module_index::ModuleIndexEntry {
    crate::module_index::ModuleIndexEntry {
        module: indexed_module(package_id, path),
        package_id: PackageId::new(package_id),
        module_path: ModulePath::new(path),
        location: ModuleIndexLocation::WorkspaceFile {
            source_root: format!("/workspace/{package_id}/src"),
            normalized_path: format!("/workspace/{package_id}/src/{path}.miz"),
            source_relative_path: format!("{path}.miz"),
        },
        edition: Edition::new("2026"),
    }
}

fn dependency_module(package_id: &str, path: &str) -> crate::module_index::ModuleIndexEntry {
    crate::module_index::ModuleIndexEntry {
        module: indexed_module(package_id, path),
        package_id: PackageId::new(package_id),
        module_path: ModulePath::new(path),
        location: ModuleIndexLocation::DependencySummary {
            artifact: format!("{package_id}.{path}.summary"),
            content_hash: Hash::from_bytes([9; Hash::BYTE_LEN]),
        },
        edition: Edition::new("2026"),
    }
}

fn indexed_module(package_id: &str, path: &str) -> IndexedModuleId {
    IndexedModuleId::new(PackageId::new(package_id), ModulePath::new(path))
}

fn module_id(package: &str, path: &str) -> ModuleId {
    ModuleId::new(PackageId::new(package), ModulePath::new(path))
}

fn module_paths(modules: &[ModuleId]) -> Vec<String> {
    modules
        .iter()
        .map(|module| format!("{}:{}", module.package().as_str(), module.path().as_str()))
        .collect()
}

fn edge_paths(edges: &[ImportGraphEdge]) -> Vec<(&str, &str, usize, (usize, usize))> {
    edges
        .iter()
        .map(|edge| {
            (
                module_key(edge.source()),
                module_key(edge.target()),
                edge.ordinal(),
                range_key(edge.range()),
            )
        })
        .collect()
}

fn module_key(module: &ModuleId) -> &str {
    match (module.package().as_str(), module.path().as_str()) {
        ("app", "main") => "app:main",
        ("app", "util") => "app:util",
        ("app", "common") => "app:common",
        ("app", "dir.main") => "app:dir.main",
        ("app", "dir.sibling") => "app:dir.sibling",
        ("app", "dep.logic") => "app:dep.logic",
        ("app", "dep.missing") => "app:dep.missing",
        ("app", "mml.missing") => "app:mml.missing",
        ("app", "facade") => "app:facade",
        ("app", "alpha") => "app:alpha",
        ("app", "beta") => "app:beta",
        ("app", "yankee") => "app:yankee",
        ("app", "zulu") => "app:zulu",
        ("dep", "logic") => "dep:logic",
        ("dep", "algebra.group") => "dep:algebra.group",
        ("missing", "dep") => "missing:dep",
        ("missing", "main") => "missing:main",
        _ => "unknown",
    }
}

fn resolved_targets(resolution: &ImportPathResolution) -> Vec<&str> {
    resolution
        .resolved()
        .iter()
        .map(|candidate| module_key(candidate.target()))
        .collect()
}

fn resolved_imports(resolution: &ImportPathResolution) -> Vec<(String, String, Option<String>)> {
    resolution
        .resolved()
        .iter()
        .map(|candidate| {
            (
                module_key(candidate.target()).to_owned(),
                candidate.alias().to_owned(),
                candidate.explicit_alias().map(str::to_owned),
            )
        })
        .collect()
}

fn unresolved_classes(resolution: &ImportPathResolution) -> Vec<ImportPathFailureClass> {
    resolution
        .unresolved()
        .iter()
        .map(UnresolvedImportCandidate::class)
        .collect()
}

fn source_id() -> SourceId {
    let snapshot_id = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "03".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    InMemorySessionIdAllocator::new()
        .next_source_id(snapshot_id)
        .unwrap()
}

fn range(start: usize, end: usize) -> SourceRange {
    SourceRange {
        source_id: source_id(),
        start,
        end,
    }
}

#[test]
fn explicit_export_and_symbol_visibility_share_the_locked_source() {
    use crate::declarations::DeclarationShellCollector;
    use crate::env::{
        ExportStatus::{Exported, LocalOnly},
        NamespacePath,
        Visibility::{Private, Public},
    };
    use crate::resolved_ast::NameResolution;
    use mizar_session::{WorkspaceRoot, hash_text};
    use std::fs;

    let root = std::env::temp_dir().join(format!("export-shell-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='ridge'\nversion='0.1.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='ridge'\nversion='0.1.0'\n",
    )
    .unwrap();
    // Identical declarations in both imports make spelling alone insufficient.
    let leaf = "private theorem Hidden: 0 = 0; public theorem Mark: 0 = 0;";
    fs::write(root.join("src/east.miz"), leaf).unwrap();
    fs::write(root.join("src/west.miz"), leaf).unwrap();
    let text = "import .east as Other, .west as Pick; export Pick;
private theorem Hidden: 0 = 0; public theorem Mark: 0 = 0 by Pick.Mark;";
    fs::write(root.join("src/trail.miz"), text).unwrap();
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let locked = LockedWorkspace::read(&workspace, None).unwrap();
    let package = locked.members().next().unwrap().1.package_id.clone();
    let entry = ModuleId::new(package.clone(), ModulePath::new("trail"));
    let west = ModuleId::new(package, ModulePath::new("west"));
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{:064x}",
        19
    ))
    .unwrap();
    let mut shells = BTreeMap::new();
    let graph = ModuleResolver::load_with_frontends(
        &workspace,
        &entry,
        hash_text(text),
        snapshot,
        &InMemorySessionIdAllocator::new(),
        &BTreeMap::new(),
        |id, output, _| {
            let ast = output.ast.as_ref().unwrap();
            let collected = DeclarationShellCollector::new(ast, id).collect();
            shells.insert(id.clone(), collected);
            Ok(())
        },
    )
    .unwrap();
    fs::remove_dir_all(root).unwrap();

    let [export] = shells[&entry].exports() else {
        panic!("one explicit export")
    };
    let [path] = export.paths() else {
        panic!("one module path")
    };
    assert!(!export.recovered());
    assert_eq!(export.module(), &entry);
    let item = export.range();
    assert_eq!(item.source_id, graph.imports().source_id());
    assert_eq!(&text[item.start..item.end], "export Pick;");
    assert_eq!(path.spelling(), "Pick");
    let [(range, target)] = graph.imports().exports() else {
        panic!("only Pick is exported")
    };
    assert_eq!(*range, path.range());
    assert_eq!(&text[range.start..range.end], "Pick");
    assert_eq!(summary_module(target), west);

    for module in [&entry, &west] {
        let (source, env) = graph.source(module).unwrap();
        let symbols = env.symbols();
        let namespace = NamespacePath::new(module.path().as_str());
        let [hidden, mark] = shells[module].declarations() else {
            panic!("two declarations")
        };
        for (shell, name, visibility, status) in [
            (hidden, "Hidden", Private, LocalOnly),
            (mark, "Mark", Public, Exported),
        ] {
            let [symbol] = symbols.visible_candidates(&namespace, name)[..] else {
                panic!("unique {name}")
            };
            assert_eq!(symbol.visibility(), visibility);
            assert_eq!(symbol.export_status(), status);
            assert_eq!(symbol.symbol().module(), module);
            let origin = symbol.origin();
            assert_eq!(origin.anchor(), &SourceAnchor::Range(shell.range()));
            assert_eq!(origin.source_id(), source.source_id());
            if visibility == Public {
                assert_eq!(symbols.exported_by_module(module), [symbol]);
            }
        }
    }

    // The export names a module. The qualified citation identifies a declaration.
    let references = graph.references().unwrap();
    assert_eq!(references.len(), 1);
    let (_, reference) = references.iter().next().unwrap();
    let site = reference.site().range();
    assert_eq!(site.source_id, graph.imports().source_id());
    assert_eq!(&text[site.start..site.end], "Pick.Mark");
    let NameResolution::Resolved(cited) = reference.resolution() else {
        panic!("Pick.Mark")
    };
    let (_, owner) = graph.source(&west).unwrap();
    assert_eq!(
        cited.symbol(),
        owner.symbols().exported_by_module(&west)[0].symbol()
    );
}

#[test]
fn aliased_theorem_citation_reports_the_first_label_error() {
    use crate::env::Visibility;
    use crate::resolved_ast::NameResolution;
    use mizar_session::{WorkspaceRoot, hash_text};
    use std::fs;

    let root = std::env::temp_dir().join(format!("citation-order-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='ridge'\nversion='0.1.0'\nedition='2024'\n\
         [package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='ridge'\nversion='0.1.0'\n",
    )
    .unwrap();
    let quarry = "private theorem Pebble: for k being set holds k = k;
        public theorem Cairn: for k being set holds k = k by Pebble;";
    fs::write(root.join("src/quarry.miz"), quarry).unwrap();
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let packages = LockedWorkspace::read(&workspace, None).unwrap();
    let (_, package, _) = packages.members().next().unwrap();
    let entry = ModuleId::new(package.package_id.clone(), ModulePath::new("trail"));
    let owner = ModuleId::new(package.package_id.clone(), ModulePath::new("quarry"));
    let load = |text: &str| {
        fs::write(root.join("src/trail.miz"), text).unwrap();
        ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(text),
            BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{:064x}",
                1
            ))
            .unwrap(),
            &InMemorySessionIdAllocator::new(),
            &BTreeMap::new(),
        )
        .unwrap()
    };

    let import = "import .quarry as Spur;";
    let public = format!("{import}\ntheorem Cairn: for u being set holds u = u by Spur.Cairn;");
    let graph = load(&public);
    let (original, env) = graph.source(&owner).unwrap();
    let (dependencies, _) = graph.references_and_selectors(&owner, None).unwrap();
    let uses = graph.references().unwrap();
    for (refs, site, text, citation, visibility) in [
        (dependencies, &owner, quarry, "Pebble", Visibility::Private),
        (uses, &entry, &public, "Spur.Cairn", Visibility::Public),
    ] {
        assert_eq!(refs.len(), 1);
        let (_, reference) = refs.iter().next().unwrap();
        let NameResolution::Resolved(target) = reference.resolution() else {
            panic!("expected {citation}");
        };
        let declaration = env.symbols().get(target.symbol()).unwrap();
        let label = citation.rsplit('.').next().unwrap();
        assert_eq!(declaration.primary_spelling(), label);
        assert_eq!(reference.site().spelling(), label);
        assert_eq!(declaration.visibility(), visibility);
        assert_eq!(declaration.origin().source_id(), original.source_id());
        assert_eq!(target.symbol().module(), &owner);
        assert_eq!(reference.origin().module_id(), site);
        let range = target.range();
        assert_eq!(range, reference.site().range());
        assert_eq!(range.source_id, graph.source(site).unwrap().0.source_id());
        assert_eq!(range.start, text.rfind(citation).unwrap());
        assert_eq!(&text[range.start..range.end], citation);
    }
    let private = public.replace("Spur.Cairn", "Spur.Pebble");
    let duplicate = "theorem Steps: for v being set holds v = v proof let v be set;
        Mark: v = v; Mark: v = v; thus thesis by Mark; end;";
    let first = load(&format!("{private}\n{duplicate}")).references();
    let reversed = private.replace(import, &format!("{import}\n{duplicate}"));
    let second = load(&reversed).references();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(first.unwrap_err(), "name.private: Pebble");
    assert_eq!(second.unwrap_err(), "name.ambiguous: Mark");
}

// EN §§12.3–6, 23.2. Both owners deliberately have identical source and module paths.
#[test]
fn authenticated_source_imports() {
    use mizar_artifact::{
        module_summary::{MODULE_SUMMARY_SCHEMA_FAMILY, module_summary_json},
        store::{PublishedArtifactPath, artifact_hash_domain, write_published_artifact},
    };
    use mizar_session::{WorkspaceRoot, hash_text};
    use std::fs;

    let root = std::env::temp_dir().join(format!(
        "source-imports-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let owner = "private theorem Hidden: 0 = 0 proof thus 0 = 0; end;
public theorem Beacon: 0 = 0 proof thus 0 = 0 by Hidden; end;
lemma Trace: 0 = 0 proof thus 0 = 0 by Beacon; end;";
    let client = "import .ledger as Near, remote.ledger as Far;
theorem Use: 0 = 0 by Near.Beacon, Far.Trace;";
    for name in ["coast", "island"] {
        let dir = root.join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(dir.join("src/ledger.miz"), owner).unwrap();
        let deps = if name == "coast" {
            "[dependencies]\nremote={package='island',path='../island'}"
        } else {
            ""
        };
        fs::write(dir.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='1.2.3'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n{deps}\n"
        )).unwrap();
    }
    fs::write(root.join("coast/src/signal.miz"), client).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver='3'\nmembers=['coast','island']\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4
[[package]]
name='coast'
version='1.2.3'
dependencies=['island']
[[package]]
name='island'
version='1.2.3'
",
    )
    .unwrap();
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let packages = LockedWorkspace::read(&workspace, Some("coast")).unwrap();
    let (_, package, _) = packages.members().next().unwrap();
    let entry = ModuleId::new(package.package_id.clone(), ModulePath::new("signal"));
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{:064x}",
        17
    ))
    .unwrap();
    let mut originals = BTreeMap::new();
    let graph = ModuleResolver::load_with_frontends(
        &workspace,
        &entry,
        hash_text(client),
        snapshot,
        &InMemorySessionIdAllocator::new(),
        &BTreeMap::new(),
        |id, output, _| {
            if id != &entry {
                let ast = output.ast.as_ref().unwrap();
                let shells = crate::declarations::DeclarationShellCollector::new(ast, id).collect();
                let collection = crate::symbols::SignatureProjectionExtractor::new(
                    ast,
                    &shells,
                    crate::env::NamespacePath::new("ledger"),
                )
                .collect(id);
                let identity = ModuleSummaryIdentity {
                    package_id: id.package().as_str().into(),
                    module_path: "ledger".into(),
                    package_version: Some("1.2.3".into()),
                    language_edition: "2026".into(),
                    lockfile_identity: None,
                };
                let summary = collection
                    .source_theorem_module_summary_candidate(output, &identity)?
                    .unwrap();
                originals.insert(id.clone(), summary);
            }
            Ok(())
        },
    )
    .unwrap();
    assert!(graph.current_interface(snapshot).is_some());
    assert_eq!(originals.len(), 2);
    let save = |id: &ModuleId, summary: &ModuleSummary, file: &str| {
        let domain = artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version);
        let write = write_published_artifact(
            &root,
            &PublishedArtifactPath::new(file).unwrap(),
            &module_summary_json(summary).unwrap(),
            &domain,
            &[],
        )
        .unwrap();
        DependencyModuleSummaryRef {
            module: indexed_module_id(id),
            artifact: file.into(),
            content_hash: write.artifact_hash,
        }
    };
    let refs = originals
        .iter()
        .enumerate()
        .map(|(i, (id, summary))| save(id, summary, &format!("owner{i}.summary")))
        .collect::<Vec<_>>();
    let access = |refs: &[DependencyModuleSummaryRef]| graph.source_imports(snapshot, &root, refs);
    let view = access(&refs).unwrap();
    let symbols = view.visible_symbols().unwrap();
    let labels = view.visible_labels().unwrap();
    assert_eq!((symbols.len(), labels.len()), (4, 4));
    let citations = graph.references().unwrap();
    assert_eq!(citations.len(), 2);
    for (_, reference) in citations.iter() {
        let crate::resolved_ast::NameResolution::Resolved(target) = reference.resolution() else {
            panic!("expected a resolved citation");
        };
        let at = reference.site().range();
        let spelling = &client[at.start..at.end];
        assert!(
            labels
                .iter()
                .any(|(_, module, row, path)| path.join(".") == spelling
                    && summary_module(module) == *target.symbol().module()
                    && row.owner_fully_qualified_name == target.symbol().fqn().as_str())
        );
    }
    for (id, original) in &originals {
        let alias = if id.package() == entry.package() {
            "Near"
        } else {
            "Far"
        };
        let (arena, env) = graph.source(id).unwrap();
        assert_eq!(
            view.source_captures[&original.module],
            (
                arena.source_id(),
                mizar_session::SourceOrigin::Disk,
                hash_text(owner)
            )
        );
        assert!(view.summaries().contains(original));
        assert!(
            view.dependency_interfaces()
                .iter()
                .any(|dep| dep.module == original.module
                    && dep.interface_hash == original.interface_hash)
        );
        for name in ["Beacon", "Trace"] {
            let declared = env
                .symbols()
                .iter()
                .find(|e| e.primary_spelling() == name)
                .unwrap();
            let fqn = declared.symbol().fqn().as_str();
            assert!(
                symbols
                    .iter()
                    .any(|(binding, module, row, path)| binding.target() == id
                        && *module == &original.module
                        && row.origin_id == fqn
                        && row.fully_qualified_name == fqn
                        && row.proof_status.is_none()
                        && path == &[alias, name])
            );
            assert!(
                labels
                    .iter()
                    .any(|(binding, module, row, path)| binding.target() == id
                        && *module == &original.module
                        && row.owner_fully_qualified_name == fqn
                        && row.label == name
                        && path == &[alias, name])
            );
        }
    }
    let load = |text: &str, saved: &BTreeMap<ModuleId, CanonicalJson>| {
        ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(text),
            snapshot,
            &InMemorySessionIdAllocator::new(),
            saved,
        )
    };
    let raw = originals
        .iter()
        .map(|(id, summary)| (id.clone(), module_summary_json(summary).unwrap()))
        .collect();
    assert_eq!(
        load(client, &raw).unwrap_err(),
        "summary.interface-mismatch"
    );
    for (binding, summary) in view.visible_surfaces().unwrap() {
        assert!(qualified_symbol_path(binding, summary, &summary.exported_symbols[0]).is_none());
    }
    let mut reversed = refs.clone();
    reversed.reverse();
    assert_eq!(access(&reversed), Some(view));
    assert!(access(&refs[..1]).is_none());
    assert!(access(&[refs[0].clone(), refs[0].clone()]).is_none());
    let foreign_snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{:064x}",
        18
    ))
    .unwrap();
    assert!(
        graph
            .source_imports(foreign_snapshot, &root, &refs)
            .is_none()
    );
    let mut wrong = refs.clone();
    wrong[0].content_hash = refs[1].content_hash;
    assert!(access(&wrong).is_none());
    wrong[0] = refs[1].clone();
    wrong[0].module = refs[0].module.clone();
    assert!(access(&wrong).is_none());

    // All replacements pass the store digest and schema checks in their own right.
    let (id, original) = originals.first_key_value().unwrap();
    for case in 0..7 {
        let mut forged = original.clone();
        let row = &mut forged.exported_symbols[0];
        match case {
            0 => forged.source_hash = hash_text(":: stale"),
            1 => forged.exported_labels[0].label = "Hidden".into(),
            2 => {
                row.proof_status =
                    Some(mizar_artifact::module_summary::ProofStatusSummary::Accepted)
            }
            3 => row.source_range.end_byte += 1,
            4 => forged.dependency_interfaces.push(DependencyInterfaceRef {
                module: originals.last_key_value().unwrap().1.module.clone(),
                interface_hash: originals.last_key_value().unwrap().1.interface_hash,
            }),
            5 => row.origin_id = "fabricated".into(),
            _ => row.fully_qualified_name = format!("{}::ledger::Hidden", forged.module.package_id),
        }
        row.interface_fingerprint = row
            .compute_interface_fingerprint(forged.schema_version, &forged.module)
            .unwrap();
        forged.refresh_interface_hash().unwrap();
        wrong[0] = save(id, &forged, &format!("replacement{case}.summary"));
        assert!(access(&wrong).is_none(), "case {case}");
    }
    for (citation, error) in [
        ("Near.Hidden", "name.private: Hidden"),
        ("ledger.Beacon", "name.unresolved: ledger.Beacon"),
    ] {
        let changed = client.replace("Near.Beacon", citation);
        fs::write(root.join("coast/src/signal.miz"), &changed).unwrap();
        let other = load(&changed, &BTreeMap::new()).unwrap();
        let surface = other.source_imports(snapshot, &root, &refs).unwrap();
        assert!(
            !surface
                .visible_labels()
                .unwrap()
                .iter()
                .any(|(_, _, _, path)| path.join(".") == citation)
        );
        assert_eq!(other.references().unwrap_err(), error);
        assert!(access(&refs).is_none());
    }
    fs::write(root.join("coast/src/signal.miz"), client).unwrap();
    assert!(access(&refs).is_some());
    fs::write(
        root.join("island/src/ledger.miz"),
        format!("{owner}\n:: changed"),
    )
    .unwrap();
    assert!(access(&refs).is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn authenticated_multihop_source_imports() {
    use mizar_artifact::{
        module_summary::{MODULE_SUMMARY_SCHEMA_FAMILY, module_summary_json},
        store::{PublishedArtifactPath, artifact_hash_domain, write_published_artifact},
    };
    use mizar_session::{WorkspaceRoot, hash_text};
    use std::fs;

    let root = std::env::temp_dir().join(format!(
        "mizar-relay-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let mut lock = String::from("version = 4\n");
    for (name, dep, alias) in [
        ("reader", "bridge", "via"),
        ("bridge", "origin", "upstream"),
        ("origin", "", ""),
    ] {
        let dir = root.join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        lock.push_str(&format!("[[package]]\nname='{name}'\nversion='1.0.0'\n"));
        let mut manifest = format!(
            "[package]\nname='{name}'\nversion='1.0.0'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n"
        );
        if !dep.is_empty() {
            lock.push_str(&format!("dependencies=['{dep}']\n"));
            manifest.push_str(&format!(
                "[dependencies]\n{alias}={{package='{dep}',path='../{dep}'}}\n"
            ));
        }
        fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    }
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver='3'\nmembers=['reader','bridge','origin']\n",
    )
    .unwrap();
    fs::write(root.join("Cargo.lock"), lock).unwrap();
    let owner = "private theorem Secret: 0 = 0 proof thus 0 = 0; end;
public theorem Signal: 0 = 0 proof thus 0 = 0 by Secret; end;";
    let inner = "import upstream.record as Leaf, .record as Other; export Leaf;";
    let outer = "import .inner as Next; export Next;";
    let client = "import via.outer as Local, via.inner as Second;
theorem Use: 0 = 0 by Local.Signal, Second.Signal;";
    let entry_file = root.join("reader/src/page.miz");
    let inner_file = root.join("bridge/src/inner.miz");
    let owner_file = root.join("origin/src/record.miz");
    fs::write(&owner_file, owner).unwrap();
    fs::write(root.join("bridge/src/record.miz"), owner).unwrap();
    fs::write(&inner_file, inner).unwrap();
    fs::write(root.join("bridge/src/outer.miz"), outer).unwrap();
    fs::write(&entry_file, client).unwrap();
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let locked = LockedWorkspace::read(&workspace, Some("reader")).unwrap();
    let entry = ModuleId::new(
        locked.members().next().unwrap().1.package_id.clone(),
        ModulePath::new("page"),
    );
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{:064x}",
        29
    ))
    .unwrap();
    let load = |text: &str| {
        fs::write(&entry_file, text).unwrap();
        ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(text),
            snapshot,
            &InMemorySessionIdAllocator::new(),
            &BTreeMap::new(),
        )
        .unwrap()
    };
    let graph = load(client);
    let ordinary = graph.imports().clone();
    let replay = graph.source_leaf_imports().unwrap();
    assert_eq!(replay.summaries().len(), 4);
    let save = |summary: &ModuleSummary, file: String| {
        let domain = artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version);
        let write = write_published_artifact(
            &root,
            &PublishedArtifactPath::new(&file).unwrap(),
            &module_summary_json(summary).unwrap(),
            &domain,
            &[],
        )
        .unwrap();
        DependencyModuleSummaryRef {
            module: indexed_module_id(&summary_module(&summary.module)),
            artifact: file,
            content_hash: write.artifact_hash,
        }
    };
    let refs = replay
        .summaries()
        .iter()
        .enumerate()
        .map(|(i, summary)| save(summary, format!("{i}.summary")))
        .collect::<Vec<_>>();
    let access = |refs: &[DependencyModuleSummaryRef]| graph.source_imports(snapshot, &root, refs);
    let view = access(&refs).unwrap();
    assert_eq!(view, replay);
    assert_eq!(graph.imports(), &ordinary);
    let labels = view.visible_labels().unwrap();
    let symbols = view.visible_symbols().unwrap();
    let references = graph.references().unwrap();
    assert_eq!((labels.len(), symbols.len(), references.len()), (2, 2, 2));
    let origin = locked
        .packages()
        .iter()
        .find(|(key, _)| key.name == "origin")
        .unwrap()
        .1;
    let original = ModuleId::new(origin.package_id.clone(), ModulePath::new("record"));
    for (_, reference) in references.iter() {
        let crate::resolved_ast::NameResolution::Resolved(target) = reference.resolution() else {
            panic!("expected original label");
        };
        assert_eq!(target.symbol().module(), &original);
        let at = reference.site().range();
        let spelling = &client[at.start..at.end];
        let fqn = target.symbol().fqn().as_str();
        assert!(
            labels
                .iter()
                .any(|(binding, module, label, path)| path.join(".") == spelling
                    && binding.target() != &original
                    && summary_module(module) == original
                    && label.owner_fully_qualified_name == fqn)
        );
        assert!(
            symbols
                .iter()
                .any(|(_, module, row, path)| path.join(".") == spelling
                    && summary_module(module) == original
                    && row.origin_id == fqn
                    && row.proof_status.is_none())
        );
    }
    for summary in view.summaries() {
        assert_eq!(view.source_captures[&summary.module].2, summary.source_hash);
        for dep in &summary.dependency_interfaces {
            assert!(view.dependency_interfaces().contains(dep));
            assert!(
                view.summaries()
                    .iter()
                    .any(|s| s.module == dep.module && s.interface_hash == dep.interface_hash)
            );
        }
        if !summary.reexports.is_empty() {
            assert!(summary.exported_labels.is_empty() && summary.exported_symbols.is_empty());
            assert_eq!(summary.reexports.len(), 1);
        }
    }
    let mut wrong = refs.clone();
    wrong.reverse();
    assert_eq!(access(&wrong), Some(view.clone()));
    assert!(access(&refs[1..]).is_none());
    wrong.push(refs[0].clone());
    assert!(access(&wrong).is_none());
    let owner_index = view
        .summaries()
        .iter()
        .position(|s| summary_module(&s.module) == original)
        .unwrap();
    let inner_index = view
        .summaries()
        .iter()
        .position(|s| s.module.module_path == "inner")
        .unwrap();
    let mut wrong = refs.clone();
    let peer = view
        .summaries()
        .iter()
        .position(|s| s.module.module_path == "record" && summary_module(&s.module) != original)
        .unwrap();
    assert_eq!(view.summaries()[peer].source_hash, hash_text(owner));
    wrong[owner_index] = refs[peer].clone();
    assert!(access(&wrong).is_none());
    wrong[owner_index].module = refs[owner_index].module.clone();
    assert!(access(&wrong).is_none());

    // A canonical artifact with a fresh store digest cannot redirect a forwarding edge.
    let mut changed = view.summaries()[inner_index].clone();
    assert_eq!(changed.dependency_interfaces.len(), 2);
    let other = changed
        .dependency_interfaces
        .iter()
        .find(|d| d.module != changed.reexports[0].target_module)
        .unwrap();
    changed.reexports[0].target_module = other.module.clone();
    changed.refresh_interface_hash().unwrap();
    let mut wrong = refs.clone();
    wrong[inner_index] = save(&changed, "redirect.summary".into());
    assert!(access(&wrong).is_none());
    let mut changed = view.summaries()[inner_index].clone();
    changed.dependency_interfaces[0].interface_hash = hash_text("stale dependency");
    changed.refresh_interface_hash().unwrap();
    wrong[inner_index] = save(&changed, "stale.summary".into());
    assert!(access(&wrong).is_none());

    let mut claimed = view.summaries()[owner_index].clone();
    let row = &mut claimed.exported_symbols[0];
    row.proof_status = Some(mizar_artifact::module_summary::ProofStatusSummary::Accepted);
    row.interface_fingerprint = row
        .compute_interface_fingerprint(claimed.schema_version, &claimed.module)
        .unwrap();
    claimed.refresh_interface_hash().unwrap();
    let mut wrong = refs.clone();
    wrong[owner_index] = save(&claimed, "claimed.summary".into());
    assert!(access(&wrong).is_none());

    for (path, error) in [
        ("Local.Secret", "name.private: Secret"),
        ("Local.Missing", "name.unresolved: Local.Missing"),
        ("Leaf.Signal", "name.unresolved: Leaf.Signal"),
    ] {
        let invalid = load(&client.replace("Local.Signal", path));
        assert_eq!(invalid.references().unwrap_err(), error);
        assert!(
            !invalid
                .source_imports(snapshot, &root, &refs)
                .unwrap()
                .visible_labels()
                .unwrap()
                .iter()
                .any(|(_, _, _, access)| access.join(".") == path)
        );
    }
    fs::write(
        &inner_file,
        inner.replace("export Leaf;", "export Leaf, Other;"),
    )
    .unwrap();
    let ambiguous = load(client);
    assert_eq!(
        ambiguous.references().unwrap_err(),
        "name.ambiguous: Signal"
    );
    assert!(ambiguous.source_leaf_imports().is_none());
    assert!(access(&refs).is_none());
    fs::write(
        &inner_file,
        format!("{inner} private theorem Extra: 0 = 0 proof thus 0 = 0; end;"),
    )
    .unwrap();
    assert!(load(client).source_leaf_imports().is_none());
    fs::write(&inner_file, inner).unwrap();
    assert!(access(&refs).is_some());
    fs::write(&owner_file, format!("{owner}\n:: different source")).unwrap();
    assert!(access(&refs).is_none());
    let current = load(client);
    let fresh = current.source_leaf_imports().unwrap();
    assert_eq!(fresh.dependency_interfaces(), view.dependency_interfaces());
    assert_ne!(fresh.summaries()[owner_index].source_hash, hash_text(owner));
    assert!(current.source_imports(snapshot, &root, &refs).is_none());
    let mut updated = refs.clone();
    updated[owner_index] = save(&fresh.summaries()[owner_index], "updated.summary".into());
    assert_eq!(
        current.source_imports(snapshot, &root, &updated),
        Some(fresh)
    );
}

#[test]
fn authenticated_public_lemma_declarations() {
    use mizar_artifact::{
        module_summary::{MODULE_SUMMARY_SCHEMA_FAMILY, module_summary_json},
        store::{PublishedArtifactPath, artifact_hash_domain, write_published_artifact},
    };
    use mizar_session::{WorkspaceRoot, hash_text};
    use std::fs;

    let root = std::env::temp_dir().join(format!("lemma-leaf-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='prism'\nversion='3.4.1'\nedition='2024'\n[package.metadata.mizar]\nedition='2026'\n",
    )
    .unwrap();
    fs::write(
        root.join("Cargo.lock"),
        "version = 4\n[[package]]\nname='prism'\nversion='3.4.1'\n",
    )
    .unwrap();
    let leaf = root.join("src/hue.miz");
    let owner = "private theorem Shade: 8 = 8 proof thus 8 = 8; end;
public lemma Indigo: 8 = 8 proof thus 8 = 8 by Shade; end;
public theorem Cyan: 8 = 8 proof thus 8 = 8 by Indigo; end;";
    let client = "import .hue as Tint; theorem Palette: 8 = 8 by Tint.Indigo, Tint.Cyan;";
    fs::write(&leaf, owner).unwrap();
    fs::write(root.join("src/glass.miz"), client).unwrap();
    let workspace = WorkspaceRoot::new(root.to_str().unwrap());
    let locked = LockedWorkspace::read(&workspace, None).unwrap();
    let package = locked.members().next().unwrap().1.package_id.clone();
    let entry = ModuleId::new(package.clone(), ModulePath::new("glass"));
    let origin = ModuleId::new(package, ModulePath::new("hue"));
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{:064x}",
        41
    ))
    .unwrap();
    let load = || {
        ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(client),
            snapshot,
            &InMemorySessionIdAllocator::new(),
            &BTreeMap::new(),
        )
        .unwrap()
    };
    let graph = load();
    let (arena, symbols) = graph.source(&origin).unwrap();
    assert_eq!(symbols.symbols().len(), 3);
    assert!(graph.current_interface(snapshot).is_some());
    let ast = crate::symbols::validated_source_symbol_ast(arena, symbols).unwrap();
    assert!(
        crate::labels::source_public_theorem_label_candidates(&ast, arena, symbols)
            .unwrap()
            .is_none()
    );
    assert!(
        crate::symbols::source_theorem_module_candidates(&ast, arena, symbols)
            .unwrap()
            .is_none()
    );

    let ordinary = graph.imports().clone();
    let replay = graph.source_leaf_imports().unwrap();
    let [summary] = replay.summaries() else {
        panic!("expected one leaf")
    };
    assert_eq!(summary.module.package_version.as_deref(), Some("3.4.1"));
    assert_eq!(summary_module(&summary.module), origin);
    assert_eq!(summary.source_hash, hash_text(owner));
    assert_eq!(summary.exported_symbols.len(), 2);
    assert_eq!(summary.exported_labels.len(), 2);
    assert!(
        crate::symbols::source_public_theorem_export_candidates(
            &ast,
            arena,
            symbols,
            &summary.module
        )
        .unwrap()
        .is_none()
    );
    assert_eq!(
        ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(client),
            snapshot,
            &InMemorySessionIdAllocator::new(),
            &publication_values(replay.summaries()),
        )
        .unwrap_err(),
        "summary.interface-mismatch"
    );
    for (kind, name) in [("lemma", "Indigo"), ("theorem", "Cyan")] {
        let symbol = symbols
            .symbols()
            .iter()
            .find(|s| s.primary_spelling() == name)
            .unwrap()
            .symbol();
        let fqn = symbol.fqn().as_str();
        let row = summary
            .exported_symbols
            .iter()
            .find(|s| s.origin_id == fqn)
            .unwrap();
        let label = summary
            .exported_labels
            .iter()
            .find(|l| l.label == name)
            .unwrap();
        assert_eq!(row.fully_qualified_name, fqn);
        assert_eq!(label.owner_fully_qualified_name, fqn);
        assert_eq!(label.origin_id, fqn);
        assert_eq!(row.declaration_kind, kind);
        assert_eq!(label.target_kind, kind);
        assert_eq!(row.visibility, "public");
        assert_eq!(label.visibility, "public");
        assert_eq!(row.proof_status, None);
        assert_eq!(row.rendered_signature, format!("{kind} {name} : 8 = 8"));
        let span = row.source_range;
        let declaration = owner
            .lines()
            .find(|line| line.starts_with(&format!("public {kind} ")))
            .unwrap();
        assert_eq!(
            &owner[span.start_byte as usize..span.end_byte as usize],
            &declaration["public ".len()..]
        );
        let span = label.source_range;
        assert_eq!(
            &owner[span.start_byte as usize..span.end_byte as usize],
            name
        );
    }
    let file = "hue.summary";
    let saved = write_published_artifact(
        &root,
        &PublishedArtifactPath::new(file).unwrap(),
        &module_summary_json(summary).unwrap(),
        &artifact_hash_domain(MODULE_SUMMARY_SCHEMA_FAMILY, summary.schema_version),
        &[],
    )
    .unwrap();
    let refs = [DependencyModuleSummaryRef {
        module: indexed_module_id(&origin),
        artifact: file.into(),
        content_hash: saved.artifact_hash,
    }];
    assert_eq!(graph.source_imports(snapshot, &root, &refs), Some(replay));
    assert_eq!(graph.imports(), &ordinary);
    fs::write(&leaf, format!(":: moved\n{owner}")).unwrap();
    assert!(graph.source_imports(snapshot, &root, &refs).is_none());
    let moved = load();
    assert!(moved.source_leaf_imports().is_some());
    assert!(moved.source_imports(snapshot, &root, &refs).is_none());
    fs::write(&leaf, format!("{owner}\ntheorem Unfinished: 9 = 9;")).unwrap();
    assert!(load().source_leaf_imports().is_none());
    fs::remove_dir_all(root).unwrap();
}
