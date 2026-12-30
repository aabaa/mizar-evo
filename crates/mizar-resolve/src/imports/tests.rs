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

mod original_metadata {
    use super::*;
    use mizar_session::{TextRange, hash_text};

    const TREE: &str = "abcdef0123456789abcdef0123456789abcdef01";
    const OWNER: &str = "archive/cape/beacons.miz";
    const CLIENT: &str = "archive/bay/trip.miz";
    const LAW: &str =
        ":: 灯台\ndefinition let x,y be set; public pred Glint: glows(x,y) means x = y; end;";
    const USE: &str = ":: 港\nimport ..cape.beacons as Shore;\ntheorem Pier: for a,b being set st glows(a,b) holds b = a by Unknown;";

    fn span(text: &str, needle: &str) -> TextRange {
        let start = text.find(needle).unwrap();
        TextRange::new(start, start + needle.len())
    }

    const BASE: &str = "isles/depot.miz";
    const DEPOT: &str = ":: 倉庫\n\
        definition public struct CrateBox where field cargo -> set; end; end;
        definition let b be CrateBox;
          private func Keep: hideBox(b) -> CrateBox equals b;
          public func Unpack: unpackBox(b) -> set equals b.cargo;
        end;
        private theorem Inside: for v being CrateBox holds v = v by Unchecked;";

    #[test]
    fn collection_lexical_locations() {
        use mizar_lexer::UserSymbolKind::{Functor, Structure};
        let files = originals(&[(BASE, DEPOT)]);
        let (ast, locals) = comparison_syntax(BASE, files[BASE], Some(&[]), false).unwrap();
        assert_eq!(locals.len(), 3);
        for (rank, (name, kind, arity)) in [
            ("CrateBox", Structure, 0),
            ("hideBox", Functor, 1),
            ("unpackBox", Functor, 1),
        ]
        .into_iter()
        .enumerate()
        {
            let at = span(DEPOT, name);
            let shape = &locals[&at.start];
            assert_eq!(shape.spelling, name);
            assert_eq!(shape.source_module.as_str(), BASE);
            assert_eq!(
                shape.symbol_id.as_str(),
                format!("{BASE}#local:{rank}:{name}")
            );
            assert_eq!(shape.kind, kind);
            assert_eq!(shape.arity, mizar_lexer::UserSymbolArity::exact(arity));
            assert!(ast.token_views().any(|v| v.range()
                == SourceRange {
                    source_id: files[BASE].0,
                    start: at.start,
                    end: at.end
                }));
        }
    }

    #[test]
    fn intake_metadata_has_original_sites_and_distinct_result_domains() {
        let files = originals(&[(BASE, DEPOT)]);
        let (ast, locals) = comparison_syntax(BASE, files[BASE], Some(&[]), false).unwrap();
        let rows = comparison_declarations(BASE, DEPOT, &ast, locals, &[], None).unwrap();
        let [layout, keep, unpack, inside] = rows.as_slice() else {
            panic!("expected a Structure, two functions and one theorem");
        };
        let at = |needle: &str| {
            let r = span(DEPOT, needle);
            SourceRange {
                source_id: files[BASE].0,
                start: r.start,
                end: r.end,
            }
        };
        assert_eq!(layout.name, at("CrateBox"));
        assert_eq!(
            layout.range,
            at("struct CrateBox where field cargo -> set; end;")
        );
        let owner = &layout.symbol.as_ref().unwrap().1.symbol_id;
        assert_eq!(owner.as_str(), "isles/depot.miz#local:0:CrateBox");
        assert_eq!(keep.name, at("Keep"));
        assert_eq!(keep.private, Some(at("private")));
        assert_eq!(keep.symbol.as_ref().unwrap().0, at("hideBox(b)"));
        assert_eq!(
            keep.range,
            at("func Keep: hideBox(b) -> CrateBox equals b;")
        );
        let parameter = at("be CrateBox");
        let result = at("-> CrateBox");
        let arg = (
            SourceRange {
                start: parameter.start + 3,
                ..parameter
            },
            Some(owner.clone()),
        );
        assert_eq!(
            keep.domains,
            [
                arg.clone(),
                (
                    SourceRange {
                        start: result.start + 3,
                        ..result
                    },
                    Some(owner.clone())
                )
            ]
        );
        assert_eq!(unpack.name, at("Unpack"));
        assert_eq!(unpack.private, None);
        assert_eq!(unpack.symbol.as_ref().unwrap().0, at("unpackBox(b)"));
        let value = at("set equals");
        assert_eq!(
            unpack.domains,
            [
                arg,
                (
                    SourceRange {
                        end: value.start + 3,
                        ..value
                    },
                    None
                )
            ]
        );
        assert_eq!(inside.name, at("Inside"));
        assert_eq!(
            inside.range,
            at("theorem Inside: for v being CrateBox holds v = v by Unchecked;")
        );
        assert!(inside.symbol.is_none() && inside.private.is_some());
        assert_eq!(inside.formula, Some(at("for v being CrateBox holds v = v")));
    }

    #[test]
    fn nullary_functor_retains_head_and_structure_result() {
        let text = ":: 原点\ndefinition struct Point where field coord -> set; end; end;
            definition func Origin: origin -> Point means it.coord = {}; end;";
        let files = originals(&[(BASE, text)]);
        let (ast, locals) = comparison_syntax(BASE, files[BASE], Some(&[]), false).unwrap();
        let rows = comparison_declarations(BASE, text, &ast, locals, &[], None).unwrap();
        let [point, origin] = rows.as_slice() else {
            panic!("expected Point and Origin");
        };
        let (head, shape) = origin.symbol.as_ref().unwrap();
        assert_eq!(&text[head.start..head.end], "origin");
        assert_eq!(shape.symbol_id.as_str(), "isles/depot.miz#local:1:origin");
        assert_eq!(shape.arity, mizar_lexer::UserSymbolArity::exact(0));
        let [(result, domain)] = origin.domains.as_slice() else {
            panic!("expected only the result");
        };
        assert_eq!(result.start, text.rfind("Point").unwrap());
        assert_eq!(
            domain.as_ref(),
            Some(&point.symbol.as_ref().unwrap().1.symbol_id)
        );
    }

    #[test]
    fn nullary_functor_does_not_hide_invalid_declarations() {
        let law = "definition let t be set; pred Blank: blank(t) means t = emptyMark; end;";
        let constant = "definition func EmptyMark: emptyMark -> set equals {}; end;";
        let check = |text: &str| {
            compare_original_predicate_owner(
                TREE,
                &originals(&[(BASE, text)]),
                &[module(BASE, text, &[])],
                (BASE, "Blank", span(text, "blank(t)")),
                &[],
            )
        };
        check(&format!("{constant} {law}")).unwrap();
        let omitted = "func Lost: lostMark -> set equals s;";
        let unknown = "attr Yellow: s is yellow means s = s;";
        for decl in [omitted, unknown] {
            let text = format!("{constant} definition let s be set; {decl} end; {law}");
            let r = span(&text, decl);
            assert_eq!(
                check(&text).unwrap_err(),
                format!("{BASE}[{}..{}]: unsupported declaration", r.start, r.end)
            );
        }
        let text = format!(
            "definition private struct Seal where field tag -> set; end; end;
            definition func Stamp: stamp -> Seal means it.tag = {{}}; end; {constant} {law}"
        );
        let start = text.rfind("Seal").unwrap();
        assert_eq!(
            check(&text).unwrap_err(),
            format!(
                "{BASE}[{start}..{}]: private Structure in public signature",
                start + 4
            )
        );
    }

    const STATION: &str = "isles/bay.miz";
    const BAY: &str = ":: 荷物\nimport .depot as Store;
        definition let c be CrateBox; let x be set;
          pred LoadLaw: loadedBox(c,x) means unpackBox(c) = x;
        end;";
    const TRIP: &str = "isles/arrival.miz";
    const ARRIVAL: &str = ":: 着港\nimport .bay as Port, .depot as Stock;
        definition let b be CrateBox; private func Keep: hideBox(b) -> CrateBox equals b; end;
        public theorem Inside: for w being CrateBox, y being set st loadedBox(w,y)
        holds w.cargo = y proof let t be CrateBox; let z be set;
        assume loadedBox(t,z); thus t.cargo = z by Unchecked; end;";

    mod elb {
        include!("../../../../tests/fixtures/elb_structure_results.rs");
    }

    // Declaration correspondence only (§5.5.1). Member slots belong to the
    // resolved result owner. Keep the name and value sites in written order.
    fn constructor_fields(
        sources: &OriginalSources<'_>,
        path: &str,
        text: &str,
        row: &OriginalDeclaration,
    ) -> Result<Vec<(SourceRange, usize, SourceRange, SourceRange)>, &'static str> {
        use mizar_syntax::SurfaceNodeKind as K;
        let (ast, rows) = &sources.syntax[path];
        let spelling = |r: SourceRange| &text[r.start..r.end];
        let Some((_, Some(owner))) = row.domains.last() else {
            return Err("result");
        };
        let decl = ast
            .node_views()
            .find(|v| v.range() == row.range && v.kind() == &K::FunctorDefinition)
            .ok_or("functor")?;
        let [_, _, _, _, _, _, equals, rhs, _] = decl.children() else {
            return Err("definition");
        };
        let node = |id: &SurfaceNodeId| ast.node(*id).unwrap();
        let [term] = node(rhs).children.as_slice() else {
            return Err("cases");
        };
        let [body] = node(term).children.as_slice() else {
            return Err("term");
        };
        let [head, _, args @ .., _] = node(body).children.as_slice() else {
            return Err("constructor");
        };
        if node(equals).token_text() != Some("equals") || node(body).kind != K::StructureConstructor
        {
            return Err("constructor");
        }
        let name = spelling(node(head).range);
        let visible = sources.edges[path]
            .iter()
            .flat_map(|p| &sources.syntax[p].1)
            .filter(|d| d.private.is_none())
            .chain(rows.iter().take_while(|d| d.range.start < row.range.start));
        let mut candidates = visible.filter_map(|d| d.symbol.as_ref()).filter(|(_, s)| {
            s.kind == mizar_lexer::UserSymbolKind::Structure && s.spelling == name
        });
        if candidates.next().map(|(_, s)| &s.symbol_id) != Some(owner)
            || candidates.next().is_some()
            || row.binders.iter().any(|&r| spelling(r) == name)
        {
            return Err("owner");
        }
        let mut remaining = sources.layouts[owner].clone();
        let mut written = Vec::new();
        for arg in args.iter().step_by(2) {
            let (K::FieldArgument, [field, _, value]) =
                (&node(arg).kind, node(arg).children.as_slice())
            else {
                return Err("field");
            };
            let site = node(field).range;
            let (slot, member, (_, domain)) = remaining
                .remove(spelling(site))
                .ok_or("unknown or repeated field")?;
            if domain.is_some() {
                return Err("non-set field");
            }
            written.push((site, slot, member, node(value).range));
        }
        if !remaining.is_empty() {
            return Err("missing field");
        }
        Ok(written)
    }

    #[test]
    fn elb_structure_result_declarations() {
        use elb::*;
        let path = "source/elaboration_examples.miz";
        let syntax = "fol/syntax.miz";
        let types = "source/types.miz";
        let templates = "source/template_instances.miz";
        let files = originals(&[
            (syntax, SYNTAX),
            (types, TYPES),
            (templates, TEMPLATES),
            (path, EXAMPLES),
        ]);
        let edges = [
            (span(EXAMPLES, "..fol.syntax"), "..fol.syntax", None, syntax),
            (span(EXAMPLES, ".types"), ".types", None, types),
            (
                span(EXAMPLES, ".template_instances"),
                ".template_instances",
                None,
                templates,
            ),
        ];
        let imports = [(span(TYPES, "..fol.syntax"), "..fol.syntax", None, syntax)];
        let modules = [
            module(syntax, SYNTAX, &[]),
            module(types, TYPES, &imports),
            module(templates, TEMPLATES, &[]),
            module(path, EXAMPLES, &edges),
        ];
        let sources =
            original_sources(TREE, &files, &modules, path, true, |_, _, _| Ok(())).unwrap();
        let at = |r: SourceRange| &EXAMPLES[r.start..r.end];
        for (label, pattern, origin, name, fields) in [
            (
                "ElbSignatureDef",
                "elb_signature",
                syntax,
                "FolSignature",
                &[
                    "functions",
                    "function_arities",
                    "predicates",
                    "predicate_arities",
                ][..],
            ),
            (
                "ElbVocabularyDef",
                "elb_vocabulary",
                types,
                "TypVocabulary",
                &[
                    "object_symbol",
                    "set_symbol",
                    "attribute_symbols",
                    "attribute_bases",
                    "identities",
                ],
            ),
            (
                "ElbSchemaDef",
                "elb_schema(n, T, c, p)",
                templates,
                "TplSchema",
                &[
                    "identity",
                    "parameter_count",
                    "parameter_types",
                    "constraint_formula",
                    "body_formula",
                ],
            ),
        ] {
            let row = sources.syntax[path]
                .1
                .iter()
                .find(|r| at(r.name) == label)
                .unwrap();
            let (head, symbol) = row.symbol.as_ref().unwrap();
            assert_eq!(at(*head), pattern);
            assert_eq!(symbol.source_module.as_str(), path);
            let owner = sources.syntax[origin]
                .1
                .iter()
                .filter_map(|r| r.symbol.as_ref())
                .find(|(_, s)| s.spelling == name)
                .unwrap();
            let ((result, domain), params) = row.domains.split_last().unwrap();
            assert_eq!(
                (at(*result), domain.as_ref()),
                (name, Some(&owner.1.symbol_id))
            );
            assert_eq!(params.len(), row.binders.len());
            assert!(params.iter().all(|(r, d)| at(*r) == "set" && d.is_none()));
            let binders = if origin == templates {
                &["n", "T", "c", "p"][..]
            } else {
                &[]
            };
            assert_eq!(
                row.binders.iter().copied().map(at).collect::<Vec<_>>(),
                binders
            );
            assert_eq!(row.written, (0..binders.len()).collect::<Vec<_>>());
            let written = constructor_fields(&sources, path, EXAMPLES, row).unwrap();
            if origin == syntax {
                assert_eq!(
                    written.iter().map(|f| f.1).collect::<Vec<_>>(),
                    [0, 2, 1, 3]
                );
            }
            assert_eq!(written.len(), fields.len());
            let (id, source) = files[origin];
            for ((site, slot, member, value), &field) in written.into_iter().zip(fields) {
                assert_eq!(at(site), field);
                assert_eq!(member.source_id, id);
                assert_eq!(
                    &source[member.start..member.end],
                    format!("field {field} -> set;")
                );
                assert_eq!(source[..member.start].matches("field ").count(), slot);
                assert_eq!(value.source_id, files[path].0);
                if origin == templates {
                    assert_eq!(at(value), ["fol_zero", "n", "T", "c", "p"][slot]);
                }
            }
        }
    }

    #[test]
    fn elb_structure_result_rejects_wrong_members_and_owner() {
        for (body, reason) in elb::BAD_BODIES {
            let text = format!("{}{body}; end;", elb::BOXES);
            let sources = original_sources(
                TREE,
                &originals(&[(BASE, &text)]),
                &[module(BASE, &text, &[])],
                BASE,
                true,
                |_, _, _| Ok(()),
            )
            .unwrap();
            let row = &sources.syntax[BASE].1[2];
            assert_eq!(
                constructor_fields(&sources, BASE, &text, row).unwrap_err(),
                reason
            );
        }
    }

    fn intake(depot: &str, bay: &str, call: &str) -> Result<(), String> {
        let files = originals(&[(TRIP, ARRIVAL), (STATION, bay), (BASE, depot)]);
        let imports = [
            (span(ARRIVAL, ".bay as Port"), ".bay", Some("Port"), STATION),
            (
                span(ARRIVAL, ".depot as Stock"),
                ".depot",
                Some("Stock"),
                BASE,
            ),
        ];
        let from = [(span(bay, ".depot as Store"), ".depot", Some("Store"), BASE)];
        compare_original_predicate_owner(
            TREE,
            &files,
            &[
                module(TRIP, ARRIVAL, &imports),
                module(STATION, bay, &from),
                module(BASE, depot, &[]),
            ],
            (STATION, "LoadLaw", span(bay, "loadedBox(c,x)")),
            &[(TRIP, span(ARRIVAL, call))],
        )
    }

    const CHANNELS: &str = ":: 流路
        definition struct Basin where field inlet -> set; field outlet -> set; end; end;
        definition let y,w be set;
          pred FlowLaw: flowTrace(w,y) means for k being set holds (k in w iff k in y); end;
        definition let x be set; let p be Basin;
          pred GateLaw: gateTrace(p,x) means ex w being set st flowTrace(w,x) &
            (for k being set st k in w holds k in p.outlet); end;";
    const ROUTE: &str = "import .depot;
        open theorem RouteLaw: for w being Basin st gateTrace(w,w.inlet) holds
          for k being set st k in w.inlet holds k in w.outlet;";

    fn route_obligation(
        channels: &str,
        route: &str,
        inspect: impl FnOnce(
            &[LocatedExpression],
            [&[OriginalBinding]; 3],
            [&LocatedExpression; 2],
            [&LocatedExpression; 2],
            &LocatedExpression,
        ),
    ) -> Result<(), String> {
        let files = originals(&[(BASE, channels), (STATION, route)]);
        let edge = [(span(route, ".depot"), ".depot", None, BASE)];
        let decl = |text: &str, prefix: &str| {
            let start = text.find(prefix).unwrap();
            TextRange::new(start, start + text[start..].find(';').unwrap() + 1)
        };
        compare_original_obligation(
            TREE,
            &files,
            &[module(BASE, channels, &[]), module(STATION, route, &edge)],
            [
                (STATION, "RouteLaw", decl(route, "open theorem")),
                (BASE, "GateLaw", decl(channels, "pred GateLaw")),
                (BASE, "FlowLaw", decl(channels, "pred FlowLaw")),
            ],
            inspect,
        )
    }

    #[test]
    fn dg_route_obligation() {
        use OriginalExpression as E;
        let mut inspected = false;
        route_obligation(
            CHANNELS,
            ROUTE,
            |roots, [outer, witnesses, locals], [guard, condition], [exists, support], goal| {
                inspected = true;
                assert_eq!(roots.len(), 3);
                assert_eq!((outer.len(), witnesses.len(), locals.len()), (1, 1, 1));
                assert_ne!(outer[0].0.source_id, witnesses[0].0.source_id);
                assert!(matches!(guard.1, E::Apply { .. }));
                assert!(matches!(condition.1, E::Member(..)));
                assert!(matches!(exists.1, E::Quantified { .. }));
                assert!(matches!(support.1, E::Quantified { .. }));
                assert!(matches!(goal.1, E::Member(..)));
            },
        )
        .unwrap();
        assert!(inspected);
    }

    #[test]
    fn dg_scoped_projections() {
        use OriginalExpression as E;
        use mizar_syntax::{SurfaceFormulaConnective as C, SurfaceQuantifierKind as Q};
        let channels = format!(
            "{CHANNELS}
            definition struct Canal where field pool -> Basin; end; end;"
        );
        let route = ROUTE
            .replace("being Basin", "being Canal")
            .replace("gateTrace(w,", "gateTrace(w.pool,")
            .replace("w.inlet", "w.pool.inlet")
            .replace("w.outlet", "w.pool.outlet");
        let mut inspected = false;
        route_obligation(
            &channels,
            &route,
            |roots, [outer, witnesses, locals], [guard, local], [exists, support], goal| {
                inspected = true;
                let E::Apply {
                    arguments,
                    declaration,
                    ..
                } = &guard.1
                else {
                    panic!()
                };
                assert_eq!(declaration, &roots[1].0);
                assert_eq!((arguments[0].0, arguments[1].0), (1, 0));
                let E::Quantified {
                    kind: Q::Existential,
                    bindings,
                    body,
                    ..
                } = &exists.1
                else {
                    panic!()
                };
                assert_eq!(bindings, witnesses);
                let E::Binary((_, C::And), call, rest) = &body.1 else {
                    panic!()
                };
                let E::Apply {
                    arguments: nested,
                    declaration,
                    ..
                } = &call.1
                else {
                    panic!()
                };
                assert_eq!(declaration, &roots[2].0);
                assert_eq!((nested[0].0, nested[1].0), (1, 0));
                assert!(matches!(&nested[0].2.1, E::Bound(b) if b == &witnesses[0]));
                assert_eq!(nested[1].2.0, arguments[1].2.0);

                let E::Group(all) = &rest.1 else { panic!() };
                let E::Quantified {
                    kind: Q::Universal,
                    bindings: keys,
                    condition: Some(test),
                    body: out,
                } = &all.1
                else {
                    panic!()
                };
                let E::Quantified {
                    kind: Q::Universal,
                    bindings: other,
                    condition: None,
                    body: group,
                } = &support.1
                else {
                    panic!()
                };
                let E::Group(iff) = &group.1 else { panic!() };
                let E::Binary((_, C::Iff), lhs, rhs) = &iff.1 else {
                    panic!()
                };
                assert_ne!(keys, other);
                assert_ne!(keys, locals);
                for (expr, binder) in [(test, keys), (lhs, other)] {
                    let E::Member(a, _, b) = &expr.1 else {
                        panic!()
                    };
                    assert!(matches!(&a.1, E::Bound(x) if x == &binder[0]));
                    assert!(matches!(&b.1, E::Bound(x) if x == &witnesses[0]));
                }
                for (expr, binder, ordinal, name) in [
                    (out.as_ref(), keys.as_slice(), 1, "outlet"),
                    (rhs, other, 0, "inlet"),
                    (local, locals, 0, "inlet"),
                    (goal, locals, 1, "outlet"),
                ] {
                    let E::Member(a, _, b) = &expr.1 else {
                        panic!()
                    };
                    assert!(matches!(&a.1, E::Bound(x) if x == &binder[0]));
                    let E::Field(receiver, field) = &b.1 else {
                        panic!()
                    };
                    let E::Field(base, pool) = &receiver.1 else {
                        panic!()
                    };
                    assert!(matches!(&base.1, E::Bound(x) if x == &outer[0]));
                    assert_eq!(Some(&pool.owner), outer[0].1.1.as_ref());
                    assert_eq!(pool.result.as_ref(), Some(&field.owner));
                    assert_eq!((field.ordinal, &field.result), (ordinal, &None));
                    assert_eq!(
                        &channels[field.declaration.start..field.declaration.end],
                        format!("field {name} -> set;")
                    );
                    assert_eq!(&channels[field.type_site.start..field.type_site.end], "set");
                    assert_eq!(field.declaration.source_id, roots[1].0.source_id);
                    let source = if field.selector.source_id == roots[0].0.source_id {
                        &route
                    } else {
                        &channels
                    };
                    assert_eq!(&source[field.selector.start..field.selector.end], name);
                }
            },
        )
        .unwrap();
        assert!(inspected);
    }

    #[test]
    fn dg_missing_scope() {
        let refuse = |path: &str, channels: &str, route: &str, reason: &str| {
            let err = route_obligation(channels, route, |_, _, _, _, _| panic!()).unwrap_err();
            assert!(err.starts_with(path) && err.ends_with(reason), "{err}");
        };
        for (missing, reason) in [
            (" st gateTrace(w,w.inlet)", "missing universal guard"),
            (" st k in w.inlet", "missing local guard"),
        ] {
            refuse(STATION, CHANNELS, &ROUTE.replace(missing, ""), reason);
        }
        for (from, to, reason) in [
            (
                "flowTrace(w,x) &",
                "flowTrace(w,x) or",
                "expected support conjunction",
            ),
            (
                "flowTrace(w,x)",
                "flowTrace(x,x)",
                "missing existential witness",
            ),
            (
                "k in p.outlet",
                "flowTrace(x,w)",
                "unselected predicate call",
            ),
        ] {
            refuse(BASE, &CHANNELS.replace(from, to), ROUTE, reason);
        }
        let other = "definition let a,b be set; pred OtherLaw: extraTrace(a,b) means a in b; end;";
        let channels = format!("{other} {CHANNELS}").replace("flowTrace(w,x)", "extraTrace(w,x)");
        refuse(BASE, &channels, ROUTE, "predicate definition mismatch");
    }

    #[test]
    fn dg_unverified_operands() {
        let channels = format!(
            "{CHANNELS}
            definition let b be Basin; func DrainLaw: drainValue(b) -> set equals b.inlet; end;"
        );
        for (term, reason) in [
            ("w", "operand type mismatch"),
            ("drainValue(w)", "unverified functor or named code"),
        ] {
            let route = ROUTE.replacen("w.inlet", term, 1);
            let start = route.find("gateTrace(w,").unwrap() + "gateTrace(w,".len();
            assert_eq!(
                route_obligation(&channels, &route, |_, _, _, _, _| panic!()).unwrap_err(),
                format!("{STATION}[{start}..{}]: {reason}", start + term.len())
            );
        }
    }

    const STORE: &str = ":: 棚
        definition struct Shelf where field top -> set; field bottom -> set; end; end;
        definition func EmptyBin: emptyBin -> set equals {}; end;
        definition let x,y be set; func Pack: pack(x,y) -> set equals {x,y}; end;
        definition let x be set; let s be Shelf;
          pred Kept: kept(s,x) means
            ex z being set st z in pack(x,emptyBin) &
              (for k being set holds (k in z iff k in x or k in s.top)); end;";
    const STOCK: &str = "import .depot;
        open theorem Stock: for s being Shelf, x being set st kept(s,x) holds
            (for k being set st k in x holds k in s.top) &
            (for k being set st k in x holds k in s.bottom);";

    fn inventory_formulas(store: &str, stock: &str) -> Result<Vec<LocatedExpression>, String> {
        let files = originals(&[(BASE, store), (STATION, stock)]);
        let edge = [(span(stock, ".depot"), ".depot", None, BASE)];
        let start = store.find("pred Kept").unwrap();
        let end = start + store[start..].find(';').unwrap() + 1;
        compare_original_formulas(
            TREE,
            &files,
            &[module(BASE, store, &[]), module(STATION, stock, &edge)],
            &[
                (
                    STATION,
                    "Stock",
                    span(stock, &stock[stock.find("open theorem").unwrap()..]),
                ),
                (BASE, "Kept", TextRange::new(start, end)),
            ],
        )
    }

    #[test]
    fn formula_collection_scoped_statement_and_body() {
        use OriginalExpression as E;
        let formulas = inventory_formulas(STORE, STOCK).unwrap();
        let [
            (_, E::OpenStatement { body, .. }),
            (
                _,
                E::PredicateBody {
                    written,
                    parameters,
                    symbol,
                    ..
                },
            ),
        ] = formulas.as_slice()
        else {
            panic!()
        };
        let E::Quantified {
            bindings,
            condition: Some(guard),
            ..
        } = &body.1
        else {
            panic!()
        };
        let E::Apply {
            symbol: called,
            arguments,
            ..
        } = &guard.1
        else {
            panic!()
        };
        assert_eq!(called, symbol);
        assert_eq!(written, &[1, 0]);
        assert_eq!(arguments.len(), 2);
        for (i, (slot, formal, actual)) in arguments.iter().enumerate() {
            assert_eq!(*slot, written[i]);
            assert_eq!(formal, &parameters[*slot]);
            assert!(matches!(&actual.1, E::Bound(b) if b == &bindings[i]));
        }
    }

    #[test]
    fn formula_collection_witness_and_whole_equivalence() {
        use OriginalExpression as E;
        use mizar_syntax::{SurfaceFormulaConnective as C, SurfaceQuantifierKind as Q};
        let formulas = inventory_formulas(STORE, STOCK).unwrap();
        let E::PredicateBody {
            body, parameters, ..
        } = &formulas[1].1
        else {
            panic!()
        };
        let E::Quantified {
            kind: Q::Existential,
            bindings,
            condition: None,
            body,
        } = &body.1
        else {
            panic!()
        };
        let E::Binary((_, C::And), first, rest) = &body.1 else {
            panic!()
        };
        let E::Member(witness, op, pack) = &first.1 else {
            panic!()
        };
        assert_eq!(&STORE[op.start..op.end], "in");
        assert!(matches!(&witness.1, E::Bound(b) if b == &bindings[0]));
        let E::Apply {
            arguments,
            result: Some((_, None)),
            ..
        } = &pack.1
        else {
            panic!()
        };
        assert!(matches!(&arguments[0].2.1, E::Bound(b) if b == &parameters[0]));
        assert!(
            matches!(&arguments[1].2.1, E::Apply {arguments, result:Some((_,None)), ..} if arguments.is_empty())
        );
        let E::Group(all) = &rest.1 else { panic!() };
        let E::Quantified {
            kind: Q::Universal,
            condition: None,
            body,
            ..
        } = &all.1
        else {
            panic!()
        };
        let E::Group(iff) = &body.1 else { panic!() };
        let E::Binary((_, C::Iff), lhs, rhs) = &iff.1 else {
            panic!()
        };
        let E::Member(_, _, z) = &lhs.1 else { panic!() };
        assert!(matches!(&z.1, E::Bound(b) if b == &bindings[0]));
        assert!(matches!(rhs.1, E::Binary((_, C::Or), ..)));
    }

    #[test]
    fn formula_collection_distinct_scopes_and_projection_identity() {
        use OriginalExpression as E;
        use mizar_syntax::{SurfaceFormulaConnective as C, SurfaceQuantifierKind as Q};
        let stock = STOCK.replace(
            "k being set st k in x holds k",
            "x being set st x in x holds x",
        );
        let formulas = inventory_formulas(STORE, &stock).unwrap();
        let E::OpenStatement { body, .. } = &formulas[0].1 else {
            panic!()
        };
        let E::Quantified {
            bindings: outer,
            body,
            ..
        } = &body.1
        else {
            panic!()
        };
        let E::Binary((_, C::And), a, b) = &body.1 else {
            panic!()
        };
        let mut starts = Vec::new();
        for (index, part) in [a, b].iter().enumerate() {
            let E::Group(all) = &part.1 else { panic!() };
            let E::Quantified {
                kind: Q::Universal,
                bindings,
                condition: Some(guard),
                body,
            } = &all.1
            else {
                panic!()
            };
            let E::Member(_, _, rhs) = &guard.1 else {
                panic!()
            };
            assert_ne!(outer[1].0, bindings[0].0);
            starts.push(bindings[0].0.start);
            assert!(matches!(&rhs.1, E::Bound(b) if b == &bindings[0]));
            let E::Member(x, _, field) = &body.1 else {
                panic!()
            };
            assert!(matches!(&x.1, E::Bound(b) if b == &bindings[0]));
            let E::Field(base, sel) = &field.1 else {
                panic!()
            };
            assert!(matches!(&base.1, E::Bound(b) if b == &outer[0]));
            assert_eq!(Some(&sel.owner), outer[0].1.1.as_ref());
            assert_eq!(sel.ordinal, index);
            assert_eq!(sel.declaration.source_id, formulas[1].0.source_id);
            assert_eq!(
                &stock[sel.selector.start..sel.selector.end],
                ["top", "bottom"][index]
            );
        }
        assert!(starts[0] < starts[1]);
    }

    #[test]
    fn formula_collection_rejects_capture_domains_and_incomplete_bodies() {
        for (from, to, reason) in [
            ("kept(s,x)", "kept(x,s)", "operand type mismatch"),
            ("kept(s,x)", "kept(s,s)", "operand type mismatch"),
            ("k in s.bottom", "k in s", "membership requires set"),
            ("k in s.bottom", "k in s.unknown", "unknown field"),
            ("k in s.bottom", "k in x.top", "selector on set"),
            ("k in s.bottom", "z in s.bottom", "unknown application"),
            (
                "x being set",
                "x being Other",
                "unknown or ambiguous Structure",
            ),
            ("x being set", "x,x being set", "duplicate binder"),
            ("x being set", "x", "untyped quantifier"),
        ] {
            let err = inventory_formulas(STORE, &STOCK.replace(from, to)).unwrap_err();
            assert!(
                err.starts_with(STATION) && err.ends_with(reason),
                "{to}: {err}"
            );
        }
        for (from, to, reason) in [
            (
                "k in x or k in s.top",
                "k in x or k in missing",
                "unknown application",
            ),
            (
                "k in x or k in s.top",
                "k in x or k = x",
                "unsupported expression",
            ),
            (
                "pack(x,emptyBin)",
                "pack(s,emptyBin)",
                "operand type mismatch",
            ),
            ("func Pack", "private func Pack", "inaccessible application"),
            (
                "ex z being set",
                "ex z being Shelf",
                "membership requires set",
            ),
        ] {
            let err = inventory_formulas(&STORE.replace(from, to), STOCK).unwrap_err();
            assert!(
                err.starts_with(BASE) && err.ends_with(reason),
                "{to}: {err}"
            );
        }
    }

    #[test]
    fn formula_collection_no_proof_or_private_leakage() {
        use OriginalExpression as E;
        let proof = "proof let secret be Shelf; thus secret.top in secret.bottom; end;";
        let stock = format!("{} {proof}", STOCK.trim_end_matches(';'));
        let formulas = inventory_formulas(STORE, &stock).unwrap();
        let E::OpenStatement { body, .. } = &formulas[0].1 else {
            panic!()
        };
        assert_eq!(body.0.end, stock.find(" proof").unwrap());
        assert!(
            inventory_formulas(STORE, &stock.replace("k in s.top", "k in secret.top")).is_err()
        );
        assert!(
            inventory_formulas(&STORE.replace("pred Kept", "private pred Kept"), STOCK).is_err()
        );
        let ordinary = "theorem Stock: for x being set holds x in x;";
        let private = "definition let x be set; private pred Kept: kept(x) means x in x; end;";
        for (text, label, site, reason) in [
            (
                ordinary,
                "Stock",
                span(ordinary, ordinary),
                "missing formula Stock",
            ),
            (
                private,
                "Kept",
                span(private, "pred Kept: kept(x) means x in x;"),
                "non-public",
            ),
            (
                stock.as_str(),
                "Stock",
                span(&stock, proof),
                "missing formula Stock",
            ),
        ] {
            let base = if text == stock { STORE } else { "" };
            let files = originals(&[(BASE, base), (STATION, text)]);
            let edge = [(span(&stock, ".depot"), ".depot", None, BASE)];
            let edges = if text == stock { &edge[..] } else { &[] };
            let err = compare_original_formulas(
                TREE,
                &files,
                &[module(BASE, base, &[]), module(STATION, text, edges)],
                &[(STATION, label, site)],
            )
            .unwrap_err();
            assert!(err.ends_with(reason), "{err}");
        }
    }

    const LEAF: &str = ":: 果実
        definition struct KernelBox where field seed -> set; end; end;";
    const BRANCH: &str = "import .depot;
        definition struct Fruit where field pit -> KernelBox; end; end;
        definition struct Basket where field pick -> Fruit; end; end;
        definition let x be set; let y be KernelBox;
          pred Harvest: harvest(y,x) means y.seed = x; end;";
    const ORCHARD: &str = ":: 枝
        import .bay;
        open theorem Autumn: for b being set holds
            ex b being Basket st harvest(b.pick.pit,b.pick.pit.seed);";
    const PICK: &str = "harvest(b.pick.pit,b.pick.pit.seed)";

    fn harvest(
        leaf: &str,
        branch: &str,
        client: &str,
        call: &str,
    ) -> Result<Vec<OriginalArgument>, String> {
        let files = originals(&[(BASE, leaf), (STATION, branch), (TRIP, client)]);
        let from = [(span(branch, ".depot"), ".depot", None, BASE)];
        let to = [(span(client, ".bay"), ".bay", None, STATION)];
        let mut calls = compare_original_predicate_arguments(
            TREE,
            &files,
            &[
                module(TRIP, client, &to),
                module(STATION, branch, &from),
                module(BASE, leaf, &[]),
            ],
            (STATION, "Harvest", span(branch, "harvest(y,x)")),
            &[(TRIP, span(client, call))],
        )?;
        assert_eq!(calls.len(), 1);
        Ok(calls.pop().unwrap())
    }

    #[test]
    fn named_path_retains_each_original_owner_and_nearest_binding() {
        let args = harvest(LEAF, BRANCH, ORCHARD, PICK).unwrap();
        let [fruit, seed] = args.as_slice() else {
            panic!("two written operands")
        };
        assert_eq!((fruit.slot, seed.slot), (1, 0));
        assert_eq!(fruit.formal.start, BRANCH.find("y be").unwrap());
        assert_eq!(seed.formal.start, BRANCH.find("x be").unwrap());
        assert_eq!(fruit.binding.start, ORCHARD.find("b being Basket").unwrap());
        assert_eq!(fruit.binding, seed.binding);
        assert_eq!(fruit.selections.len(), 2);
        assert_eq!(
            fruit.domain.as_ref().unwrap().as_str(),
            "isles/depot.miz#local:0:KernelBox"
        );
        assert_eq!(seed.domain, None);
        assert_eq!(seed.selections.len(), 3);
        let mut start = ORCHARD.find("b.pick.pit.seed").unwrap() + 2;
        for (step, (owner, name, source, ty)) in seed.selections.iter().zip([
            ("isles/bay.miz#local:1:Basket", "pick", BRANCH, "Fruit"),
            ("isles/bay.miz#local:0:Fruit", "pit", BRANCH, "KernelBox"),
            ("isles/depot.miz#local:0:KernelBox", "seed", LEAF, "set"),
        ]) {
            assert_eq!(step.owner.as_str(), owner);
            assert_eq!(step.ordinal, 0);
            assert_eq!(step.selector.start, start);
            assert_eq!(&ORCHARD[start..step.selector.end], name);
            assert_eq!(
                &source[step.declaration.start..step.declaration.end],
                format!("field {name} -> {ty};")
            );
            assert_eq!(&source[step.type_site.start..step.type_site.end], ty);
            assert_eq!(step.type_site.source_id, step.declaration.source_id);
            start = step.selector.end + 1;
        }
        assert_eq!(
            seed.selections[0].result.as_ref(),
            Some(&seed.selections[1].owner)
        );
        assert_eq!(seed.selections[1].result, fruit.domain);
        assert_eq!(seed.selections[2].result, None);
    }

    #[test]
    fn named_delta_direct_field_and_local_parameters() {
        let client = "import .bay;
            definition let p be Fruit; let z be set;
              pred Picking: picking(p,z) means harvest(p.pit,z); end;";
        let args = harvest(LEAF, BRANCH, client, "harvest(p.pit,z)").unwrap();
        let [pit, var] = args.as_slice() else {
            panic!("expected two arguments")
        };
        let [step] = pit.selections.as_slice() else {
            panic!("expected a single projection")
        };
        assert_eq!(step.owner.as_str(), "isles/bay.miz#local:0:Fruit");
        assert_eq!(
            step.result.as_ref().unwrap().as_str(),
            "isles/depot.miz#local:0:KernelBox"
        );
        assert_eq!(pit.domain, step.result);
        assert_eq!(pit.binding.start, client.find("p be").unwrap());
        assert_eq!(var.binding.start, client.find("z be").unwrap());
        assert!(var.selections.is_empty() && var.domain.is_none());
    }

    #[test]
    fn named_delta_unused_cycles_unknown_and_private_fields() {
        for (extra, ty, reason) in [
            (
                "definition struct Ring where field recur -> Ring; end; end;",
                "Ring",
                "cyclic Structure field",
            ),
            (
                "definition struct LeftBox where field nextBox -> RightBox; end; end;
              definition struct RightBox where field backBox -> LeftBox; end; end;",
                "RightBox",
                "unknown or ambiguous Structure",
            ),
            (
                "definition struct Cart where field item -> LostBox; end; end;",
                "LostBox",
                "unknown or ambiguous Structure",
            ),
            (
                "definition private struct HiddenBox where field inside -> set; end; end;
              definition public struct Exhibit where field item -> HiddenBox; end; end;",
                "HiddenBox",
                "private Structure in public field",
            ),
        ] {
            let branch = format!("{BRANCH}\n{extra}");
            let start = branch.find(&format!("-> {ty}")).unwrap() + 3;
            assert_eq!(
                harvest(LEAF, &branch, ORCHARD, PICK).unwrap_err(),
                format!("{STATION}[{start}..{}]: {reason}", start + ty.len())
            );
        }
    }

    #[test]
    fn named_delta_rejects_wrong_owner_set_and_missing_selectors() {
        for (call, at, reason) in [
            (
                "harvest(b.pick,b.pick.pit.seed)",
                "b.pick",
                "operand type mismatch",
            ),
            (
                "harvest(b.pick.pit,b.pick.pit)",
                "b.pick.pit",
                "operand type mismatch",
            ),
            (
                "harvest(b.pick.pit.seed,b.pick.pit.seed)",
                "b.pick.pit.seed",
                "operand type mismatch",
            ),
            (
                "harvest(b.pick.missing,b.pick.pit.seed)",
                "missing",
                "unknown field",
            ),
            (
                "harvest(b.pick.pit,b.pick.pit.seed.extra)",
                "extra",
                "selector on set",
            ),
            (
                "harvest(q.pick.pit,b.pick.pit.seed)",
                "q",
                "unknown binding",
            ),
        ] {
            let client = ORCHARD.replace(PICK, call);
            let start = client.find(call).unwrap()
                + if call == "harvest(b.pick.pit,b.pick.pit)" {
                    call.rfind(at).unwrap()
                } else {
                    call.find(at).unwrap()
                };
            assert_eq!(
                harvest(LEAF, BRANCH, &client, call).unwrap_err(),
                format!("{TRIP}[{start}..{}]: {reason}", start + at.len())
            );
        }
    }

    #[test]
    fn named_delta_distinct_same_spelling_is_not_a_match() {
        let client = "import .bay;
            definition struct KernelBox where field seed -> set; end; end;
            open theorem Wrong: for k being KernelBox holds harvest(k,k.seed);";
        let start = client.find("harvest(k").unwrap() + "harvest(".len();
        assert_eq!(
            harvest(LEAF, BRANCH, client, "harvest(k,k.seed)").unwrap_err(),
            format!("{TRIP}[{start}..{}]: operand type mismatch", start + 1)
        );
    }

    #[test]
    fn named_delta_proof_occurrence_is_not_a_statement() {
        let client = "import .bay;
            theorem Season: for t being Basket holds t = t
              proof let b be Basket; assume harvest(b.pick.pit,b.pick.pit.seed); thus b = b; end;";
        let r = span(client, PICK);
        assert_eq!(
            harvest(LEAF, BRANCH, client, PICK).unwrap_err(),
            format!("{TRIP}[{}..{}]: missing application", r.start, r.end)
        );
    }

    #[test]
    fn named_open_statement_excludes_proof_with_nested_fields() {
        let client = "import .bay;
            open theorem Season: for p being Basket holds harvest(p.pick.pit,p.pick.pit.seed)
            proof let b be Basket; thus harvest(b.pick.pit,b.pick.pit.seed); end;";
        let args = harvest(LEAF, BRANCH, client, "harvest(p.pick.pit,p.pick.pit.seed)").unwrap();
        assert_eq!(args[1].selections.len(), 3);
        assert_eq!(args[1].selections[1].result, args[0].domain);
        assert_eq!(
            args[1].selections[2].owner.as_str(),
            "isles/depot.miz#local:0:KernelBox"
        );
        assert_eq!(args[1].binding.start, client.find("p being").unwrap());
        let r = span(client, PICK);
        assert_eq!(
            harvest(LEAF, BRANCH, client, PICK).unwrap_err(),
            format!("{TRIP}[{}..{}]: missing application", r.start, r.end)
        );
    }

    #[test]
    fn named_open_three_calls_keep_fifteen_loci_and_field_order() {
        let law = "definition struct Page where field num -> set; end; end;
            definition struct Cover where field tint -> set; end; end;
            definition struct Spine where field code -> set; end; end;
            definition struct Book where field front -> Cover; field leaf -> Page; field back -> Spine; end; end;
            definition let a,d be set; let b be Page; let c be Cover; let e be Spine;
              let f,g,h,i,j,k,l,m,n,o be set;
              pred BindLaw: bindBook(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o) means b.num = a; end;
            definition let v,w be set; let p be Page; let t be Cover; let s be Spine;
              pred LocalUse: pairBook(v,w,p,t,s) means bindBook(v,p,t,w,s,v,w,v,w,v,w,v,w,v,w); end;
            definition let r be set;
              pred Shelf: shelfBook(r) means r = r &
                (for x being Book st x.leaf.num = r holds ex y,z being set st
                  bindBook(y,x.leaf,x.front,z,x.back,r,r,r,r,r,r,r,r,r,r)); end;";
        let client = "import .depot;
            open theorem Reading: for q being Book, u being set st
              bindBook(u,q.leaf,q.front,u,q.back,u,u,u,u,u,u,u,u,u,u) holds u = u;
            open theorem Aside: for v being set holds v = v proof let v be set; thus v = v; end;";
        let files = originals(&[(BASE, law), (STATION, client)]);
        let edge = [(span(client, ".depot"), ".depot", None, BASE)];
        let rows = compare_original_predicate_arguments(
            TREE,
            &files,
            &[module(BASE, law, &[]), module(STATION, client, &edge)],
            (
                BASE,
                "BindLaw",
                span(law, "bindBook(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o)"),
            ),
            &[
                (BASE, span(law, "bindBook(v,p,t,w,s,v,w,v,w,v,w,v,w,v,w)")),
                (
                    BASE,
                    span(
                        law,
                        "bindBook(y,x.leaf,x.front,z,x.back,r,r,r,r,r,r,r,r,r,r)",
                    ),
                ),
                (
                    STATION,
                    span(
                        client,
                        "bindBook(u,q.leaf,q.front,u,q.back,u,u,u,u,u,u,u,u,u,u)",
                    ),
                ),
            ],
        )
        .unwrap();
        assert_eq!(rows.len(), 3);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(
                row.iter().map(|a| a.slot).collect::<Vec<_>>(),
                [0, 2, 3, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
            );
            for (arg, first) in row.iter().zip(&rows[0]) {
                assert_eq!((arg.formal, &arg.domain), (first.formal, &first.domain));
            }
            let fields = row
                .iter()
                .flat_map(|a| &a.selections)
                .map(|s| s.ordinal)
                .collect::<Vec<_>>();
            if i == 0 {
                assert!(fields.is_empty());
            } else {
                assert_eq!(fields, [1, 0, 2]);
            }
        }
    }

    #[test]
    fn intake_direct_public_shapes_and_private_names_in_dependency_order() {
        intake(DEPOT, BAY, "loadedBox(w,y)").unwrap();
        let r = span(ARRIVAL, "loadedBox(t,z)");
        assert_eq!(
            intake(DEPOT, BAY, "loadedBox(t,z)").unwrap_err(),
            format!("{TRIP}[{}..{}]: missing application", r.start, r.end)
        );
    }

    #[test]
    fn intake_refuses_private_structure_outside_owner() {
        let depot =
            ":: 非公開\ndefinition private struct CrateBox where field cargo -> set; end; end;
            definition let b be CrateBox; private func Hold: holdBox(b) -> CrateBox equals b; end;";
        let r = span(BAY, "CrateBox");
        assert_eq!(
            intake(depot, BAY, "loadedBox(w,y)").unwrap_err(),
            format!(
                "{STATION}[{}..{}]: unknown or ambiguous Structure",
                r.start, r.end
            )
        );
    }

    #[test]
    fn intake_refuses_private_result_in_public_signature() {
        let depot = ":: 内部\ndefinition private struct Hidden where field slot -> set; end; end;
            definition let x be set; public func Pack: packBox(x) -> Hidden means it.slot = x; end;";
        let r = span(depot, "-> Hidden");
        assert_eq!(
            intake(depot, BAY, "loadedBox(w,y)").unwrap_err(),
            format!(
                "{BASE}[{}..{}]: private Structure in public signature",
                r.start + 3,
                r.end
            )
        );
    }

    #[test]
    fn intake_refuses_nested_field_at_type() {
        let depot = format!(
            "{DEPOT}\n:: 容器\ndefinition struct Pallet where field inner -> CrateBox; end; end;"
        );
        let start = depot.rfind("CrateBox").unwrap();
        assert_eq!(
            intake(&depot, BAY, "loadedBox(w,y)").unwrap_err(),
            format!("{BASE}[{start}..{}]: unsupported field type", start + 8)
        );
    }

    #[test]
    fn intake_refuses_unhandled_declarations_at_original_bytes() {
        for (extra, decl) in [
            (
                "lemma Other: for k being set holds k = k;",
                "lemma Other: for k being set holds k = k;",
            ),
            (
                "definition let z be set; attr Full: z is stocked means z = z; end;",
                "attr Full: z is stocked means z = z;",
            ),
        ] {
            let depot = format!("{DEPOT}\n:: 未対応\n{extra}");
            let r = span(&depot, decl);
            assert_eq!(
                intake(&depot, BAY, "loadedBox(w,y)").unwrap_err(),
                format!("{BASE}[{}..{}]: unsupported declaration", r.start, r.end)
            );
        }
    }

    #[test]
    fn collection_boundary_unknown_head_is_never_an_empty_module() {
        let law = "definition let k be set; pred Mark: marked(k) means k = k; end;";
        for text in [
            ":: 風\nmystery;",
            ":: 雨\nmystery; theorem Rain: for i being set holds i = i;",
        ] {
            let files = originals(&[(BASE, law), (TRIP, text)]);
            let r = span(text, "mystery");
            assert_eq!(
                compare_original_predicate_owner(
                    TREE,
                    &files,
                    &[module(BASE, law, &[]), module(TRIP, text, &[])],
                    (BASE, "Mark", span(law, "marked(k)")),
                    &[]
                )
                .unwrap_err(),
                format!("{TRIP}[{}..{}]: unsupported declaration", r.start, r.end)
            );
        }
    }

    #[test]
    fn collection_boundary_shadowed_header_preserves_source_refusal() {
        let law = ":: 標識\ndefinition let k be set; func Tag: tagOf(k) -> set equals k;
            pred Tagged: hasTag(k) means tagOf(k) = k; end;";
        let clause = ".depot as Signs";
        let check = |client: &str| {
            let files = originals(&[(BASE, law), (TRIP, client)]);
            let imports = [(span(client, clause), ".depot", Some("Signs"), BASE)];
            compare_original_predicate_owner(
                TREE,
                &files,
                &[module(TRIP, client, &imports), module(BASE, law, &[])],
                (BASE, "Tagged", span(law, "hasTag(k)")),
                &[(TRIP, span(client, "hasTag(v)"))],
            )
        };
        check("import .depot as Signs; private theorem CheckTag: for v being set holds hasTag(v);")
            .unwrap();
        let shadow = "import .depot as Signs; definition let hasTag,v be set;
            pred Marked: isMarked(v) means hasTag(v); end;";
        assert_eq!(
            check(shadow).unwrap_err(),
            format!("{TRIP}: invalid source")
        );
    }

    fn originals<'a>(files: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, (SourceId, &'a str)> {
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            hash_text(TREE).to_lower_hex()
        ))
        .unwrap();
        let ids = InMemorySessionIdAllocator::new();
        files
            .iter()
            .map(|&(path, text)| (path, (ids.next_source_id(snapshot).unwrap(), text)))
            .collect()
    }

    #[test]
    fn direct_public_owner() {
        let files = originals(&[(OWNER, LAW), (CLIENT, USE)]);
        let edges = [(
            span(USE, "..cape.beacons as Shore"),
            "..cape.beacons",
            Some("Shore"),
            OWNER,
        )];
        let modules = [module(OWNER, LAW, &[]), module(CLIENT, USE, &edges)];
        compare_original_predicate_owner(
            TREE,
            &files,
            &modules,
            (OWNER, "Glint", span(LAW, "glows(x,y)")),
            &[(CLIENT, span(USE, "glows(a,b)"))],
        )
        .unwrap();
    }

    fn module<'a>(
        path: &'a str,
        text: &str,
        imports: &'a [(TextRange, &'a str, Option<&'a str>, &'a str)],
    ) -> ComparisonModule<'a> {
        ComparisonModule {
            tree: TREE,
            path,
            text_hash: hash_text(text),
            imports,
        }
    }

    #[test]
    fn provenance_and_import_mismatches() {
        let user = ":: 海\nimport ..cape.beacons as Bay;";
        let clause = span(user, "..cape.beacons as Bay");
        let real = (clause, "..cape.beacons", Some("Bay"), OWNER);
        let files = originals(&[(OWNER, LAW), (CLIENT, user)]);
        let check = |modules: &[ComparisonModule<'_>]| {
            compare_original_predicate_owner(
                TREE,
                &files,
                modules,
                (OWNER, "Glint", span(LAW, "glows(x,y)")),
                &[],
            )
            .unwrap_err()
        };
        for change in [
            (TextRange::new(3, clause.end), real.1, real.2, OWNER),
            (clause, ".beacons", real.2, OWNER),
            (clause, real.1, Some("Sea"), OWNER),
            (clause, real.1, None, OWNER),
            (clause, real.1, real.2, "archive/bay/beacons.miz"),
        ] {
            let err = check(&[module(OWNER, LAW, &[]), module(CLIENT, user, &[change])]);
            assert_eq!(
                err,
                format!(
                    "{CLIENT}[{}..{}]: inconsistent import",
                    clause.start, clause.end
                )
            );
        }
        assert!(
            check(&[module(OWNER, LAW, &[]), module(CLIENT, user, &[])])
                .ends_with("missing metadata")
        );
        let edge = [real];
        for bad in [
            ComparisonModule {
                tree: "0123456789abcdef0123456789abcdef01234567",
                ..module(OWNER, LAW, &[])
            },
            module(OWNER, "stale", &[]),
            module(CLIENT, user, &edge),
        ] {
            assert!(check(&[bad, module(CLIENT, user, &edge)]).ends_with("inconsistent original"));
        }
    }

    #[test]
    fn both_collision_sites_before_declarations() {
        let other = "archive/bay/beacons.miz";
        let text = ":: 波\nimport ..cape.beacons, .beacons;\ndefinition";
        let a = span(text, "..cape.beacons");
        let b = span(text, ".beacons;");
        let b = TextRange::new(b.start, b.end - 1);
        let files = originals(&[(OWNER, LAW), (other, ""), (CLIENT, text)]);
        let edges = [
            (a, "..cape.beacons", None, OWNER),
            (b, ".beacons", None, other),
        ];
        let modules = [
            module(CLIENT, text, &edges),
            module(OWNER, LAW, &[]),
            module(other, "", &[]),
        ];
        let err = compare_original_predicate_owner(
            TREE,
            &files,
            &modules,
            (OWNER, "Glint", span(LAW, "glows(x,y)")),
            &[],
        )
        .unwrap_err();
        assert_eq!(
            err,
            format!(
                "{CLIENT}[{}..{}] -> {OWNER}, {CLIENT}[{}..{}] -> {other}: conflicting qualifier beacons",
                a.start, a.end, b.start, b.end
            )
        );
    }

    #[test]
    fn private_competing_and_unreachable() {
        let user = "import ..cape.beacons;";
        let edges = [(span(user, "..cape.beacons"), "..cape.beacons", None, OWNER)];
        for (law, reason) in [
            (LAW.replace("public", "private"), "non-public"),
            (
                format!("{LAW}\ntheorem Glint: for a being set holds a = a by Absent;"),
                "competing label",
            ),
            (
                format!(
                    "{LAW}\ndefinition let u,v be set; pred Flash: glows(v,u) means u = v; end;"
                ),
                "competing predicate",
            ),
        ] {
            let files = originals(&[(OWNER, &law), (CLIENT, user)]);
            let err = compare_original_predicate_owner(
                TREE,
                &files,
                &[module(OWNER, &law, &[]), module(CLIENT, user, &edges)],
                (OWNER, "Glint", span(&law, "glows(x,y)")),
                &[],
            )
            .unwrap_err();
            assert!(err.starts_with(OWNER) && err.ends_with(reason), "{err}");
        }
        let caller = "theorem Dim: for a,b being set st glows(b,a) holds a = b by Absent;";
        let files = originals(&[(OWNER, LAW), (CLIENT, caller)]);
        let err = compare_original_predicate_owner(
            TREE,
            &files,
            &[module(CLIENT, caller, &[]), module(OWNER, LAW, &[])],
            (OWNER, "Glint", span(LAW, "glows(x,y)")),
            &[(CLIENT, span(caller, "glows(b,a)"))],
        )
        .unwrap_err();
        assert!(err.ends_with("invisible owner"));
    }

    #[test]
    fn cycle_and_reserved_qualifier() {
        for (path, clause, target, alias, reason) in [
            (
                "archive/cape/looping.miz",
                ".looping",
                "archive/cape/looping.miz",
                None,
                "import cycle",
            ),
            (
                "archive/cape/sand.miz",
                ".beacons as core",
                OWNER,
                Some("core"),
                "reserved qualifier core",
            ),
        ] {
            let text = format!("import {clause};");
            let files = originals(&[(OWNER, LAW), (path, &text)]);
            let edges = [(
                span(&text, clause),
                clause.split_whitespace().next().unwrap(),
                alias,
                target,
            )];
            let err = compare_original_predicate_owner(
                TREE,
                &files,
                &[module(OWNER, LAW, &[]), module(path, &text, &edges)],
                (OWNER, "Glint", span(LAW, "glows(x,y)")),
                &[],
            )
            .unwrap_err();
            assert!(err.starts_with(path) && err.ends_with(reason), "{err}");
        }
    }

    #[test]
    fn shadowed_import_is_not_a_public_call() {
        let caller = "import ..cape.beacons; definition let glows,x,y be set;
            pred Other: other(x,y) means glows(x,y); end;";
        let files = originals(&[(OWNER, LAW), (CLIENT, caller)]);
        let edges = [(
            span(caller, "..cape.beacons"),
            "..cape.beacons",
            None,
            OWNER,
        )];
        let at = span(caller, "glows(x,y)");
        let err = compare_original_predicate_owner(
            TREE,
            &files,
            &[module(OWNER, LAW, &[]), module(CLIENT, caller, &edges)],
            (OWNER, "Glint", span(LAW, "glows(x,y)")),
            &[(CLIENT, at)],
        )
        .unwrap_err();
        // Either the binder is rejected during parsing or the shadowed head
        // cannot supply a resolved predicate application at the selected site.
        assert!(
            err == format!("{CLIENT}: invalid source")
                || err == format!("{CLIENT}[{}..{}]: missing application", at.start, at.end),
            "{err}"
        );
    }

    #[test]
    fn exact_local_and_imported_sites_only() {
        let law = format!(
            "{LAW}\ndefinition let p,q be set; pred Beam: beams(p,q) means glows(q,p); end;"
        );
        let other = "archive/bay/beacons.miz";
        let user = ":: 船\nimport .beacons as East, ..cape.beacons as West;\ntheorem Far: for a,b being set st glows(b,a) holds a = b proof let a,b be set; assume glows(a,b); thus a = b by Absent; end;";
        let files = originals(&[(OWNER, &law), (CLIENT, user), (other, "")]);
        let edges = [
            (
                span(user, ".beacons as East"),
                ".beacons",
                Some("East"),
                other,
            ),
            (
                span(user, "..cape.beacons as West"),
                "..cape.beacons",
                Some("West"),
                OWNER,
            ),
        ];
        let modules = [
            module(CLIENT, user, &edges),
            module(OWNER, &law, &[]),
            module(other, "", &[]),
        ];
        let check = |call| {
            compare_original_predicate_owner(
                TREE,
                &files,
                &modules,
                (OWNER, "Glint", span(&law, "glows(x,y)")),
                &[(OWNER, span(&law, "glows(q,p)")), (CLIENT, call)],
            )
        };
        check(span(user, "glows(b,a)")).unwrap();
        for bad in ["glows(a,b)", "glows(b,a"] {
            let r = span(user, bad);
            assert_eq!(
                check(r).unwrap_err(),
                format!("{CLIENT}[{}..{}]: missing application", r.start, r.end)
            );
        }
    }
}
