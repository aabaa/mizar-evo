use super::*;
use crate::env::{ContributionKind, SourceContributionIndex, SymbolEntry, SymbolEnvIndexes};
use crate::resolved_ast::{
    FullyQualifiedName, LocalSymbolId, ResolvedArenaBuilder, ResolvedNode, SemanticOrigin, SymbolId,
};
use mizar_session::{
    BuildSnapshotId, Hash, InMemorySessionIdAllocator, ModulePath, PackageId, SessionIdAllocator,
    SourceAnchor, SourceId,
};
use mizar_syntax::{
    SurfaceAst, SurfaceAstBuilder, SurfaceBuilderNodeId, SurfaceFormulaConstant, SurfaceNodeKind,
    SurfaceTokenKind, SyntaxRecoveryKind,
};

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

fn parsed_private_theorem_fixture(
    text: &str,
) -> (
    SurfaceAst,
    ModuleId,
    NamespacePath,
    SymbolEnv,
    SurfaceResolvedArena,
) {
    parsed_private_theorem_fixture_with_unresolved_imports(text, 0)
}

fn parsed_private_theorem_fixture_with_unresolved_imports(
    text: &str,
    unresolved_imports: usize,
) -> (
    SurfaceAst,
    ModuleId,
    NamespacePath,
    SymbolEnv,
    SurfaceResolvedArena,
) {
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, normalize_path,
    };

    let root = std::env::temp_dir().join(format!(
        "mizar-resolve-private-theorem-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut suffix = 0_u64;
    let root = loop {
        let candidate = root.with_extension(suffix.to_string());
        match std::fs::create_dir(&candidate) {
            Ok(()) => break candidate,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => suffix += 1,
            Err(error) => panic!("failed to reserve theorem fixture root: {error}"),
        }
    };
    let path = root.join("src/main.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    let output = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImportedSummaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "31".repeat(Hash::BYTE_LEN)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: PackageId::new("pkg"),
                module_path: ModulePath::new("main"),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2025"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert_eq!(
        output.diagnostics.len(),
        unresolved_imports,
        "{text}\n{:?}",
        output.diagnostics
    );
    assert!(output.diagnostics.iter().all(|diagnostic| {
        diagnostic.code
            == mizar_frontend::orchestration::DiagnosticCode::LexicalEnvironment(
                mizar_frontend::lexical_env::LexicalEnvironmentDiagnosticCode::UnresolvedImport,
            )
    }));
    let ast = output.ast.expect("private theorem source has a parser AST");
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let shells = crate::declarations::DeclarationShellCollector::new(&ast, &module).collect();
    let symbols =
        crate::symbols::SignatureProjectionExtractor::new(&ast, &shells, namespace.clone())
            .collect(&module);
    assert!(symbols.diagnostics().is_empty());
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    (ast, module, namespace, symbols.into_env(), resolved)
}

#[test]
fn private_theorem_owner_opt_in_collects_real_source_label_and_citation() {
    let (ast, module, namespace, env, resolved) = parsed_private_theorem_fixture(include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    ));
    let private = env
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "PrivT1")
        .unwrap();
    assert_eq!(private.visibility(), Visibility::Private);
    assert_eq!(private.export_status(), ExportStatus::LocalOnly);
    let collector = ProofLabelSourceCollector::new(
        &ast,
        &module,
        namespace.clone(),
        private.contribution(),
        &resolved,
    )
    .unwrap();
    let collection = collector.collect_with_theorem_owners(&env).unwrap();
    let projection = collection
        .projections()
        .iter()
        .find(|projection| projection.primary_spelling() == "PrivT1")
        .unwrap();
    assert_eq!(projection.visibility(), Visibility::Private);
    assert_eq!(projection.export_status(), ExportStatus::LocalOnly);
    assert_eq!(
        projection.origin_path().as_str(),
        private.symbol().fqn().as_str()
    );
    assert_eq!(projection.origin().source_id(), ast.source_id);
    assert_eq!(collection.references().len(), 1);
    assert_eq!(collection.references()[0].site().spelling(), "PrivT1");
    let result = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    assert_resolved_label(&result, 0, private.symbol().fqn().as_str());
}

#[test]
fn native_proof_organization_preserves_original_labels_and_four_legacy_profiles() {
    let text = concat!(
        "theorem Earlier: thesis;\ntheorem Use: thesis proof\n",
        "let x be set such that L1: x = x and L2: x = x;\n",
        "A: x = x;\nthen x = x;\nreconsider y = x as object by A;\n",
        "reconsider z = x as object proof D: x = x; thus Q: x = x by D, A; end;\n",
        "per cases;\ncase C: x = x; thus R: x = x by C, L1, L2, Earlier; end;\n",
        "case E: x = x; thus x = x by C, R, E; end;\n",
        "thus x = x by Q, R;\nend;\n",
    );
    let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(text);
    let owner = symbols
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "Use")
        .unwrap();
    let collector = ProofLabelSourceCollector::new(
        &ast,
        &module,
        namespace.clone(),
        owner.contribution(),
        &native,
    )
    .unwrap();
    for (legacy, names, ordinal) in [
        (collector.collect().unwrap(), vec!["A"], 2),
        (
            collector.collect_with_let_conditions().unwrap(),
            vec!["A"],
            2,
        ),
        (
            collector.collect_with_proof_organization().unwrap(),
            vec!["A"],
            6,
        ),
        (
            collector.collect_with_theorem_owners(&symbols).unwrap(),
            vec!["Use", "A"],
            2,
        ),
    ] {
        assert_eq!(
            legacy
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            names
        );
        assert_eq!(
            legacy
                .references()
                .iter()
                .map(|reference| (reference.site().spelling(), reference.ordinal()))
                .collect::<Vec<_>>(),
            [("Q", ordinal), ("R", ordinal)]
        );
    }
    let collection = collector
        .collect_with_native_proof_organization(&symbols)
        .unwrap();
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        ["Earlier", "Use", "L1", "L2", "A", "D", "Q", "C", "R", "E"]
    );
    assert_eq!(
        collection
            .references()
            .iter()
            .map(|reference| reference.site().spelling())
            .collect::<Vec<_>>(),
        [
            "A", "D", "A", "C", "L1", "L2", "Earlier", "C", "R", "E", "Q", "R"
        ]
    );
    let resolved = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    for (index, reference) in collection.references().iter().enumerate() {
        let original = ast
            .node_views()
            .find(|node| {
                node.range() == reference.site().range()
                    && node.kind() == &SurfaceNodeKind::Reference
            })
            .unwrap();
        assert_eq!(
            native.resolved_node_for(original.id()),
            Some(reference.site().node())
        );
        assert_eq!(
            reference.origin().anchor(),
            &SourceAnchor::Range(original.range())
        );
        let entry = resolved.table().get(resolved.ids()[index]).unwrap();
        assert_eq!(entry.site(), reference.site());
        assert_eq!(entry.origin(), reference.origin());
        if matches!(index, 7 | 8 | 10 | 11) {
            assert_unresolved_label(
                &resolved,
                index,
                reference.expectation(),
                reference.site().spelling(),
            );
        } else {
            let target = collection
                .projections()
                .iter()
                .find(|projection| projection.primary_spelling() == reference.site().spelling())
                .unwrap();
            assert_resolved_label(&resolved, index, target.origin_path().as_str());
        }
    }
    assert!(
        collection
            .references()
            .windows(2)
            .all(|pair| pair[0].ordinal() <= pair[1].ordinal())
    );
}

#[test]
fn native_proof_organization_keeps_proofless_owner_order_and_source_authentication() {
    let text = concat!(
        "theorem Early: thesis;\ntheorem Self: thesis by Early, Self, Late;\n",
        "theorem Late: thesis;\ntheorem Use: thesis proof thus thesis by Early, Self, Late; end;\n",
    );
    let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(text);
    let rebuilt = crate::symbols::validated_source_symbol_ast(&native, &symbols).unwrap();
    native.validate_against(&rebuilt, &module).unwrap();
    let owner = symbols
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "Use")
        .unwrap();
    let collector = ProofLabelSourceCollector::new(
        &rebuilt,
        &module,
        namespace.clone(),
        owner.contribution(),
        &native,
    )
    .unwrap();
    let old = collector.collect_with_theorem_owners(&symbols).unwrap();
    assert_eq!(
        old.projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        ["Use"]
    );
    let collection = collector
        .collect_with_native_proof_organization(&symbols)
        .unwrap();
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        ["Early", "Self", "Late", "Use"]
    );
    assert_eq!(
        collection
            .references()
            .iter()
            .map(|reference| (reference.site().spelling(), reference.ordinal()))
            .collect::<Vec<_>>(),
        [
            ("Early", 2),
            ("Self", 2),
            ("Late", 2),
            ("Early", 4),
            ("Self", 4),
            ("Late", 4)
        ]
    );
    let resolved = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    for (index, reference) in collection.references().iter().enumerate() {
        if matches!(index, 1 | 2) {
            assert_unresolved_label(
                &resolved,
                index,
                reference.expectation(),
                reference.site().spelling(),
            );
        } else {
            let target = collection
                .projections()
                .iter()
                .find(|projection| projection.primary_spelling() == reference.site().spelling())
                .unwrap();
            assert_resolved_label(&resolved, index, target.origin_path().as_str());
        }
    }
    let (other, _, _, other_symbols, other_native) =
        parsed_private_theorem_fixture("theorem Foreign: thesis;");
    assert!(crate::symbols::validated_source_symbol_ast(&native, &other_symbols).is_err());
    assert!(crate::symbols::validated_source_symbol_ast(&other_native, &symbols).is_err());
    assert!(
        ProofLabelSourceCollector::new(&other, &module, namespace, owner.contribution(), &native)
            .is_err()
    );
    native.validate_against(&ast, &module).unwrap();
}

#[test]
fn native_proof_organization_keeps_now_hereby_suppose_and_hence_scopes_distinct() {
    let text = concat!(
        "theorem T: thesis proof\nN: now I: thesis; thus thesis by I, N; end;\n",
        "hereby thus H: thesis by N; end;\nper cases;\n",
        "suppose S: thesis; thus thesis by S, N; end;\n",
        "suppose R: thesis; thus thesis by S, R; end;\nhence thesis by N, H; end;\n",
    );
    let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(text);
    let owner = symbols
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "T")
        .unwrap();
    let collection = ProofLabelSourceCollector::new(
        &ast,
        &module,
        namespace.clone(),
        owner.contribution(),
        &native,
    )
    .unwrap()
    .collect_with_native_proof_organization(&symbols)
    .unwrap();
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        ["T", "N", "I", "H", "S", "R"]
    );
    assert_eq!(
        collection
            .references()
            .iter()
            .map(|reference| reference.site().spelling())
            .collect::<Vec<_>>(),
        ["I", "N", "N", "S", "N", "S", "R", "N", "H"]
    );
    let resolved = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    for (index, reference) in collection.references().iter().enumerate() {
        if matches!(index, 1 | 5 | 8) {
            assert_unresolved_label(
                &resolved,
                index,
                reference.expectation(),
                reference.site().spelling(),
            );
        } else {
            let target = collection
                .projections()
                .iter()
                .find(|projection| projection.primary_spelling() == reference.site().spelling())
                .unwrap();
            assert_resolved_label(&resolved, index, target.origin_path().as_str());
        }
    }
}

#[test]
fn native_proof_organization_retains_whole_old_seed_without_registration_owner() {
    let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(include_str!(
        "../../../../tests/miz/fail/types/fail_types_reconsider_omitted_justification_001.miz"
    ));
    assert!(
        ast.node_views()
            .any(|node| node.kind() == &SurfaceNodeKind::RegistrationBlockItem)
    );
    let owner = symbols
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "ReconsiderOmittedJustification")
        .unwrap();
    let collection =
        ProofLabelSourceCollector::new(&ast, &module, namespace, owner.contribution(), &native)
            .unwrap()
            .collect_with_native_proof_organization(&symbols)
            .unwrap();
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        ["ReconsiderOmittedJustification"]
    );
    assert!(collection.references().is_empty());
    assert_eq!(
        collection.projections()[0].origin().source_id(),
        ast.source_id
    );
    assert!(
        collection.projections()[0].declaration_range().start
            > ast
                .node_views()
                .find(|node| node.kind() == &SurfaceNodeKind::RegistrationBlockItem)
                .unwrap()
                .range()
                .end
    );
}

#[test]
fn native_proof_organization_refuses_richer_citations_without_changing_old_profiles() {
    for reference in ["m.A", "m.{A}", "m.*", "A[set]", "computation(f(0))"] {
        let text = format!("theorem T: thesis proof A: thesis; thus thesis by {reference}; end;");
        let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(&text);
        let owner = symbols
            .symbols()
            .iter()
            .find(|entry| entry.primary_spelling() == "T")
            .unwrap();
        let collector =
            ProofLabelSourceCollector::new(&ast, &module, namespace, owner.contribution(), &native)
                .unwrap();
        assert!(
            collector
                .collect_with_native_proof_organization(&symbols)
                .is_err(),
            "{reference}"
        );
        for legacy in [
            collector.collect(),
            collector.collect_with_let_conditions(),
            collector.collect_with_proof_organization(),
            collector.collect_with_theorem_owners(&symbols),
        ] {
            assert!(legacy.unwrap().references().is_empty(), "{reference}");
        }
    }
}

#[test]
fn native_proof_organization_annotations_preserve_wrapped_scope_and_clocks() {
    let plain = "theorem T: thesis proof A: thesis; then thesis by A; thus Z: thesis by A; thus thesis by Z; end;";
    let annotated = concat!(
        "theorem T: thesis proof @[simp] @custom(flag) A: thesis;\n",
        "@proof_hint(timeout: 1) then thesis by A;\n",
        "@custom(note) thus Z: thesis by A; @custom(final) thus thesis by Z; end;",
    );
    for (index, text) in [plain, annotated].into_iter().enumerate() {
        let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(text);
        let owner = symbols.symbols().iter().next().unwrap();
        let collector = ProofLabelSourceCollector::new(
            &ast,
            &module,
            namespace.clone(),
            owner.contribution(),
            &native,
        )
        .unwrap();
        let collection = collector
            .collect_with_native_proof_organization(&symbols)
            .unwrap();
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            ["T", "A", "Z"]
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| (reference.site().spelling(), reference.ordinal()))
                .collect::<Vec<_>>(),
            [("A", 3), ("A", 4), ("Z", 5)]
        );
        let resolved = LabelResolver::new(collection.projections()).resolve(
            &module,
            &namespace,
            collection.references(),
        );
        assert!(!resolved.has_unresolved());
        if index == 1 {
            for old in [
                collector.collect(),
                collector.collect_with_let_conditions(),
                collector.collect_with_proof_organization(),
            ] {
                let old = old.unwrap();
                assert!(old.projections().is_empty() && old.references().is_empty());
            }
            let old = collector.collect_with_theorem_owners(&symbols).unwrap();
            assert_eq!(old.projections().len(), 1);
            assert!(old.references().is_empty());
            let wrapper = ast
                .node_views()
                .find(|row| row.kind() == &SurfaceNodeKind::AnnotatedStatement)
                .unwrap();
            for (target, wrong_kind) in [
                (wrapper.children()[0], SurfaceNodeKind::Proposition),
                (
                    *wrapper.children().last().unwrap(),
                    SurfaceNodeKind::TypeExpression,
                ),
            ] {
                let mut builder = SurfaceAstBuilder::new(ast.source_id);
                let mut ids = Vec::new();
                for (index, row) in ast.nodes().iter().enumerate() {
                    let kind = if index == target.index() {
                        &wrong_kind
                    } else {
                        &row.kind
                    };
                    ids.push(if let SurfaceNodeKind::Token(token) = kind {
                        builder.add_token(token.kind, token.text.clone(), row.range)
                    } else {
                        builder.add_node(
                            kind.clone(),
                            row.range,
                            row.children
                                .iter()
                                .map(|child| ids[child.index()])
                                .collect(),
                        )
                    });
                }
                let changed = builder.finish(Some(ids[ast.root().unwrap().index()]), None);
                assert!(native.validate_against(&changed, &module).is_err());
                let changed_native = SurfaceResolvedArena::lower(&changed, &module).unwrap();
                let shells = crate::declarations::DeclarationShellCollector::new(&changed, &module)
                    .collect();
                let collected = crate::symbols::SignatureProjectionExtractor::new(
                    &changed,
                    &shells,
                    namespace.clone(),
                )
                .collect(&module);
                assert!(collected.diagnostics().is_empty());
                assert!(
                    crate::symbols::validated_source_symbol_ast(&changed_native, collected.env())
                        .is_ok()
                );
                let changed_collector = ProofLabelSourceCollector::new(
                    &changed,
                    &module,
                    namespace.clone(),
                    owner.contribution(),
                    &changed_native,
                )
                .unwrap();
                assert!(
                    changed_collector
                        .collect_with_native_proof_organization(collected.env())
                        .is_err()
                );
            }
        }
    }
}

#[test]
fn theorem_owner_requires_marker_visibility_and_export_correspondence() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for public in [false, true] {
        let text = if public {
            fixture.replacen("private theorem", "public theorem", 1)
        } else {
            fixture.to_owned()
        };
        let (ast, module, namespace, env, resolved) = parsed_private_theorem_fixture(&text);
        let private = env
            .symbols()
            .iter()
            .find(|entry| entry.primary_spelling() == "PrivT1")
            .unwrap();
        for (visibility, export) in [
            (Visibility::Private, ExportStatus::LocalOnly),
            (Visibility::Public, ExportStatus::LocalOnly),
            (Visibility::Private, ExportStatus::Exported),
            (Visibility::Public, ExportStatus::Exported),
        ] {
            let mut indexes = SymbolEnvIndexes::default();
            indexes.symbols.insert(
                private
                    .clone()
                    .with_visibility(visibility)
                    .with_export_status(export),
            );
            let checked = SymbolEnv::new(module.clone(), indexes);
            let collection = ProofLabelSourceCollector::new(
                &ast,
                &module,
                namespace.clone(),
                private.contribution(),
                &resolved,
            )
            .unwrap()
            .collect_with_theorem_owners(&checked)
            .unwrap();
            assert_eq!(
                collection
                    .projections()
                    .iter()
                    .any(|projection| projection.primary_spelling() == "PrivT1"),
                if public {
                    visibility == Visibility::Public && export == ExportStatus::Exported
                } else {
                    visibility == Visibility::Private && export == ExportStatus::LocalOnly
                },
                "{visibility:?}/{export:?}"
            );
        }
    }
}

#[test]
fn theorem_visibility_wrappers_remain_opt_in_with_exact_owner_and_local_labels() {
    let source = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    ).replacen("thus X = X;", "Inner: X = X;\n  thus X = X by Inner;", 1);
    for public in [false, true] {
        let text = if public {
            source.replacen("private theorem", "public theorem", 1)
        } else {
            source.to_owned()
        };
        let (ast, module, namespace, env, resolved) = parsed_private_theorem_fixture(&text);
        let owner = env
            .symbols()
            .iter()
            .find(|entry| entry.primary_spelling() == "PrivT1")
            .unwrap();
        assert_eq!(
            owner.visibility(),
            if public {
                Visibility::Public
            } else {
                Visibility::Private
            }
        );
        assert_eq!(
            owner.export_status(),
            if public {
                ExportStatus::Exported
            } else {
                ExportStatus::LocalOnly
            }
        );
        assert_eq!(
            source_range_from_anchor(owner.origin().anchor()),
            Some(range(
                ast.source_id,
                if public { 7 } else { 8 },
                if public { 116 } else { 117 }
            ))
        );
        let collector = ProofLabelSourceCollector::new(
            &ast,
            &module,
            namespace,
            owner.contribution(),
            &resolved,
        )
        .unwrap();
        for collection in [
            collector.collect().unwrap(),
            collector.collect_with_let_conditions().unwrap(),
            collector.collect_with_proof_organization().unwrap(),
        ] {
            assert!(collection.projections().is_empty());
            assert_eq!(
                collection
                    .references()
                    .iter()
                    .map(|reference| reference.site().spelling())
                    .collect::<Vec<_>>(),
                ["PrivT1"],
            );
        }
        let collection = collector.collect_with_theorem_owners(&env).unwrap();
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(|projection| (
                    projection.primary_spelling(),
                    projection.visibility(),
                    projection.export_status()
                ))
                .collect::<Vec<_>>(),
            [
                (
                    "PrivT1",
                    if public {
                        Visibility::Public
                    } else {
                        Visibility::Private
                    },
                    if public {
                        ExportStatus::Exported
                    } else {
                        ExportStatus::LocalOnly
                    }
                ),
                ("Inner", Visibility::Private, ExportStatus::LocalOnly),
                ("UsePriv1", Visibility::Public, ExportStatus::Exported),
            ]
        );
        let projection = &collection.projections()[0];
        assert_eq!(
            projection.origin_path().as_str(),
            owner.symbol().fqn().as_str()
        );
        assert_eq!(projection.origin(), owner.origin());
        let start = if public { 15 } else { 16 };
        assert_eq!(
            projection.declaration_range(),
            range(ast.source_id, start, start + 6)
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| reference.site().spelling())
                .collect::<Vec<_>>(),
            ["Inner", "PrivT1"]
        );
        let result = LabelResolver::new(collection.projections()).resolve(
            &module,
            &NamespacePath::new("main"),
            collection.references(),
        );
        assert_resolved_label(
            &result,
            0,
            collection.projections()[1].origin_path().as_str(),
        );
        assert_resolved_label(&result, 1, owner.symbol().fqn().as_str());
    }
}

#[test]
fn private_theorem_owner_rejects_malformed_and_recovered_wrappers() {
    let source_id = source_id();
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    for shape in 0..9 {
        let mut builder = CollectorAstBuilder::new(source_id);
        let marker_token = if shape == 4 {
            builder.token(SurfaceTokenKind::ReservedWord, "public")
        } else if shape == 5 {
            builder.recovered_token(SurfaceTokenKind::ReservedWord, "private")
        } else {
            builder.token(SurfaceTokenKind::ReservedWord, "private")
        };
        let marker = if shape == 3 {
            builder.node(SurfaceNodeKind::Annotation, vec![marker_token])
        } else if shape == 7 {
            builder.builder.add_recovery(
                SyntaxRecoveryKind::MissingItem,
                range(source_id, 0, builder.cursor),
                vec![marker_token],
            )
        } else {
            builder.node(SurfaceNodeKind::VisibilityMarker, vec![marker_token])
        };
        let theorem = if shape == 8 {
            let role = builder.recovered_token(SurfaceTokenKind::ReservedWord, "theorem");
            let owner = builder.token(SurfaceTokenKind::Identifier, "PrivateOwner");
            let colon = builder.token(SurfaceTokenKind::ReservedSymbol, ":");
            let formula = builder.formula();
            let proof = builder.proof(vec![], ("proof", false), ("end", false));
            let semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
            builder.node(
                SurfaceNodeKind::TheoremItem,
                vec![role, owner, colon, formula, proof, semicolon],
            )
        } else {
            builder.valid_theorem("PrivateOwner", vec![])
        };
        let wrapper_children = match shape {
            1 => vec![theorem],
            2 => {
                let extra = builder.node(SurfaceNodeKind::Annotation, vec![]);
                vec![marker, theorem, extra]
            }
            _ => vec![marker, theorem],
        };
        let wrapper = if shape == 6 {
            builder.builder.add_recovery(
                SyntaxRecoveryKind::MissingItem,
                range(source_id, 0, builder.cursor),
                wrapper_children,
            )
        } else {
            builder.node(SurfaceNodeKind::VisibleItem, wrapper_children)
        };
        let ast = builder.finish_items(vec![wrapper]);
        let theorem = ast
            .node_views()
            .find(|node| matches!(node.kind(), SurfaceNodeKind::TheoremItem))
            .unwrap();
        let mut indexes = SymbolEnvIndexes::default();
        indexes.symbols.insert(
            SymbolEntry::new(
                SymbolId::new(
                    module.clone(),
                    LocalSymbolId::new("private-owner"),
                    FullyQualifiedName::new("pkg::main::private-owner"),
                ),
                SymbolKind::Theorem,
                namespace.clone(),
                "PrivateOwner",
                origin(
                    source_id,
                    module.clone(),
                    theorem.range(),
                    theorem.id().index(),
                ),
                contribution,
            )
            .with_visibility(Visibility::Private)
            .with_export_status(ExportStatus::LocalOnly),
        );
        let env = SymbolEnv::new(module.clone(), indexes);
        let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        let collection = ProofLabelSourceCollector::new(
            &ast,
            &module,
            namespace.clone(),
            contribution,
            &resolved,
        )
        .unwrap()
        .collect_with_theorem_owners(&env)
        .unwrap();
        assert_eq!(
            collection
                .projections()
                .iter()
                .any(|projection| projection.primary_spelling() == "PrivateOwner"),
            shape == 0,
            "wrapper shape {shape}"
        );
    }
}

#[test]
fn unqualified_citation_respects_proof_block_visibility_and_confinement() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let dep = module_id("dep", "logic");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let local_contribution = contribution(&mut contributions, current.clone(), source_id, 0);
    let imported_contribution = contribution(&mut contributions, dep.clone(), source_id, 100);
    let current_fixture = ProjectionFixture::new(
        source_id,
        current.clone(),
        namespace.clone(),
        local_contribution,
    );
    let dep_fixture = ProjectionFixture::new(
        source_id,
        dep.clone(),
        namespace.clone(),
        imported_contribution,
    );
    let outer_scope = LabelScopePath::new(vec![0]);
    let inner_scope = LabelScopePath::new(vec![0, 1]);

    let projections = vec![
        proof_step_projection(&current_fixture, "A", 10, 1, outer_scope.clone()),
        proof_step_projection(&current_fixture, "B", 20, 2, inner_scope.clone()),
        current_theorem_projection(&current_fixture, "T", 30, 3),
        imported_theorem_projection(&dep_fixture, "Lib", 40),
    ];
    let references = vec![
        unqualified_ref(
            source_id,
            current.clone(),
            2,
            80,
            "T",
            Some(inner_scope.clone()),
        ),
        unqualified_ref(
            source_id,
            current.clone(),
            4,
            60,
            "A",
            Some(inner_scope.clone()),
        ),
        unqualified_ref(source_id, current.clone(), 5, 70, "B", Some(outer_scope)),
        unqualified_ref(source_id, current.clone(), 6, 90, "Lib", Some(inner_scope)),
    ];

    let resolved = LabelResolver::new(&projections).resolve(&current, &namespace, &references);

    assert_unresolved_label(&resolved, 0, LabelExpectation::ProofOrTheorem, "T");
    assert_resolved_label(&resolved, 1, "app::main::proof::A");
    assert_unresolved_label(&resolved, 2, LabelExpectation::ProofOrTheorem, "B");
    assert_resolved_label(&resolved, 3, "dep::logic::theorem::Lib");
    assert!(resolved.has_unresolved());
}

#[test]
fn theorem_owner_opt_in_authenticates_theorem_and_lemma_labels() {
    let (source_id, foreign_source) = distinct_source_ids();
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let mut builder = CollectorAstBuilder::new(source_id);
    let lemma_statement = builder.valid_statement("L", None, false);
    let lemma_proof = builder.proof(vec![lemma_statement], ("proof", false), ("end", false));
    let lemma_children = vec![
        builder.token(SurfaceTokenKind::ReservedWord, "lemma"),
        builder.token(SurfaceTokenKind::Identifier, "LemmaOwner"),
        builder.token(SurfaceTokenKind::ReservedSymbol, ":"),
        builder.formula(),
        lemma_proof,
        builder.token(SurfaceTokenKind::ReservedSymbol, ";"),
    ];
    let lemma = builder.node(SurfaceNodeKind::LemmaItem, lemma_children);
    let theorem_statement = builder.valid_statement("T", Some("LemmaOwner"), false);
    let theorem = builder.valid_theorem("TheoremOwner", vec![theorem_statement]);
    let ast = builder.finish_items(vec![lemma, theorem]);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let item_list = exact_proof_label_item_list(&ast).unwrap();
    let items = item_list.child_views().collect::<Vec<_>>();
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let mut indexes = SymbolEnvIndexes::default();
    for (item, spelling, kind, local) in [
        (&items[0], "LemmaOwner", SymbolKind::Lemma, "lemma-owner"),
        (
            &items[1],
            "TheoremOwner",
            SymbolKind::Theorem,
            "theorem-owner",
        ),
    ] {
        let symbol = SymbolId::new(
            module.clone(),
            LocalSymbolId::new(local),
            FullyQualifiedName::new(format!("pkg::main::{local}")),
        );
        let origin = origin(source_id, module.clone(), item.range(), item.id().index());
        indexes.symbols.insert(SymbolEntry::new(
            symbol,
            kind,
            namespace.clone(),
            spelling,
            origin,
            contribution,
        ));
    }
    let symbols = SymbolEnv::new(module.clone(), indexes);
    let collection =
        ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contribution, &resolved)
            .unwrap()
            .collect_with_theorem_owners(&symbols)
            .unwrap();
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        vec!["LemmaOwner", "L", "TheoremOwner", "T"]
    );
    assert_eq!(collection.references()[0].ordinal(), 2);
    let result = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    assert_resolved_label(&result, 0, "pkg::main::lemma-owner");
    let collect_owner = |ast: &SurfaceAst, spelling, kind, origin_source| {
        let item = exact_proof_label_item_list(ast)
            .unwrap()
            .child_views()
            .next()
            .unwrap();
        let mut indexes = SymbolEnvIndexes::default();
        indexes.symbols.insert(SymbolEntry::new(
            SymbolId::new(
                module.clone(),
                LocalSymbolId::new("owner"),
                FullyQualifiedName::new("owner"),
            ),
            kind,
            namespace.clone(),
            spelling,
            origin(
                origin_source,
                module.clone(),
                range(origin_source, item.range().start, item.range().end),
                item.id().index(),
            ),
            contribution,
        ));
        let symbols = SymbolEnv::new(module.clone(), indexes);
        let resolved = SurfaceResolvedArena::lower(ast, &module).unwrap();
        ProofLabelSourceCollector::new(ast, &module, namespace.clone(), contribution, &resolved)
            .unwrap()
            .collect_with_theorem_owners(&symbols)
            .unwrap()
    };
    let malformed = malformed_theorem_owner_ast(source_id, TheoremShapeMutation::WrongRole);
    let mut wrong_kind_builder = CollectorAstBuilder::new(source_id);
    let wrong_kind_item = wrong_kind_builder.valid_theorem("Owner", Vec::new());
    let wrong_kind = wrong_kind_builder.finish_items(vec![wrong_kind_item]);
    let mut wrong_source_builder = CollectorAstBuilder::new(source_id);
    let wrong_source_item = wrong_source_builder.valid_theorem("Owner", Vec::new());
    let wrong_source = wrong_source_builder.finish_items(vec![wrong_source_item]);
    for (index, collection) in [
        collect_owner(&malformed, "BadOwner", SymbolKind::Theorem, source_id),
        collect_owner(&wrong_kind, "Owner", SymbolKind::Lemma, source_id),
        collect_owner(&wrong_source, "Owner", SymbolKind::Theorem, foreign_source),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(collection.projections().is_empty(), "case {index}");
        assert!(collection.references().is_empty(), "case {index}");
    }
}

#[test]
fn duplicate_and_visible_nested_labels_are_internal_diagnostics() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, current.clone(), source_id, 0);
    let fixture =
        ProjectionFixture::new(source_id, current.clone(), namespace.clone(), contribution);
    let outer_scope = LabelScopePath::new(vec![0]);
    let inner_scope = LabelScopePath::new(vec![0, 1]);
    let sibling_scope = LabelScopePath::new(vec![0, 2]);
    let outer = proof_step_projection(&fixture, "A", 10, 1, outer_scope.clone());
    let duplicate = proof_step_projection(&fixture, "A", 20, 2, outer_scope);
    let inner_conflict = proof_step_projection(&fixture, "A", 30, 3, inner_scope);
    let sibling_conflict = proof_step_projection(&fixture, "A", 40, 4, sibling_scope);
    let projections = vec![sibling_conflict, inner_conflict, duplicate, outer];

    let resolved = LabelResolver::new(&projections).resolve(&current, &namespace, &[]);

    let diagnostics = resolved.diagnostics();
    assert_eq!(diagnostics.len(), 3);
    assert_eq!(
        diagnostics
            .iter()
            .map(LabelDiagnostic::kind)
            .collect::<Vec<_>>(),
        vec![
            LabelDiagnosticKind::DuplicateLabel,
            LabelDiagnosticKind::ConflictingVisibleLabel,
            LabelDiagnosticKind::ConflictingVisibleLabel,
        ]
    );
    assert_eq!(
        diagnostics
            .iter()
            .map(LabelDiagnostic::primary_range)
            .collect::<Vec<_>>(),
        vec![
            range(source_id, 20, 21),
            range(source_id, 30, 31),
            range(source_id, 40, 41),
        ]
    );
    let related_ranges = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.related_ranges().to_vec())
        .collect::<Vec<_>>();
    assert_eq!(
        related_ranges,
        vec![
            vec![range(source_id, 10, 11)],
            vec![range(source_id, 10, 11), range(source_id, 20, 21)],
            vec![range(source_id, 10, 11), range(source_id, 20, 21)],
        ]
    );
}

#[test]
fn proof_organization_branch_labels_are_visible_only_in_their_branch() {
    let source_id = source_id();
    let mut builder = CollectorAstBuilder::new(source_id);

    let first_label = builder.proposition(Some("A"), Some(":"), true);
    let first_reference = builder.reference("A", false, false);
    let first_justification = builder.justification(
        ("by", SurfaceTokenKind::ReservedWord),
        vec![first_reference],
        false,
    );
    let first_body_proposition = builder.proposition(None, None, true);
    let first_body = builder.compact(first_body_proposition, Some(first_justification));
    let first_suppose = builder.token(SurfaceTokenKind::ReservedWord, "suppose");
    let first_semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
    let first_end = builder.token(SurfaceTokenKind::ReservedWord, "end");
    let first_trailing_semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
    let first_branch = builder.node(
        SurfaceNodeKind::SupposeItem,
        vec![
            first_suppose,
            first_label,
            first_semicolon,
            first_body,
            first_end,
            first_trailing_semicolon,
        ],
    );

    let second_reference = builder.reference("A", false, false);
    let second_justification = builder.justification(
        ("by", SurfaceTokenKind::ReservedWord),
        vec![second_reference],
        false,
    );
    let second_body_proposition = builder.proposition(None, None, true);
    let second_body = builder.compact(second_body_proposition, Some(second_justification));
    let second_suppose = builder.token(SurfaceTokenKind::ReservedWord, "suppose");
    let second_proposition = builder.proposition(None, None, true);
    let second_semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
    let second_end = builder.token(SurfaceTokenKind::ReservedWord, "end");
    let second_trailing_semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
    let second_branch = builder.node(
        SurfaceNodeKind::SupposeItem,
        vec![
            second_suppose,
            second_proposition,
            second_semicolon,
            second_body,
            second_end,
            second_trailing_semicolon,
        ],
    );
    let per = builder.token(SurfaceTokenKind::ReservedWord, "per");
    let cases = builder.token(SurfaceTokenKind::ReservedWord, "cases");
    let reasoning_semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
    let reasoning = builder.node(
        SurfaceNodeKind::CaseReasoningStatement,
        vec![per, cases, reasoning_semicolon, first_branch, second_branch],
    );
    let theorem = builder.valid_theorem("Owner", vec![reasoning]);
    let ast = builder.finish_items(vec![theorem]);
    let collection = collect_proof_fixture(&ast);
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        vec!["A"]
    );

    let module = module_id("pkg", "main");
    let projection = &collection.projections()[0];
    assert_eq!(projection.module(), &module);
    assert_eq!(projection.declaration_range().source_id, source_id);
    assert!(
        matches!(projection.source(), LabelProjectionSource::CurrentModule {
        proof_scope: Some(scope), ..
    } if matches!(collection.references()[0].scope(), LabelReferenceScope::Unqualified {
        proof_scope: Some(reference_scope)
    } if reference_scope == scope))
    );
    assert!(collection.references()[0].ordinal() < collection.references()[1].ordinal());
    let resolved = LabelResolver::new(collection.projections()).resolve(
        &module,
        &NamespacePath::new("main"),
        collection.references(),
    );
    for (id, reference) in resolved.ids().iter().zip(collection.references()) {
        let entry = resolved.table().get(*id).unwrap();
        assert_eq!(entry.site(), reference.site());
        assert_eq!(entry.origin(), reference.origin());
        assert_eq!(reference.site().range().source_id, source_id);
    }
    assert!(matches!(
        resolved
            .table()
            .get(resolved.ids()[0])
            .unwrap()
            .resolution(),
        LabelResolution::Resolved(_)
    ));
    assert!(matches!(
        resolved
            .table()
            .get(resolved.ids()[1])
            .unwrap()
            .resolution(),
        LabelResolution::Unresolved(_)
    ));
}

#[test]
fn forward_references_to_later_theorem_labels_are_unresolved() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, current.clone(), source_id, 0);
    let fixture =
        ProjectionFixture::new(source_id, current.clone(), namespace.clone(), contribution);
    let projections = vec![current_theorem_projection(&fixture, "Later", 20, 5)];
    let references = vec![
        unqualified_ref(source_id, current.clone(), 4, 10, "Later", None),
        unqualified_ref(source_id, current.clone(), 6, 30, "Later", None),
    ];

    let resolved = LabelResolver::new(&projections).resolve(&current, &namespace, &references);

    assert_unresolved_label(&resolved, 0, LabelExpectation::ProofOrTheorem, "Later");
    assert_resolved_label(&resolved, 1, "app::main::theorem::Later");
}

#[test]
fn forward_references_to_later_proof_step_labels_are_unresolved() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, current.clone(), source_id, 0);
    let fixture =
        ProjectionFixture::new(source_id, current.clone(), namespace.clone(), contribution);
    let scope = LabelScopePath::new(vec![0]);
    let projections = vec![proof_step_projection(
        &fixture,
        "LaterStep",
        20,
        5,
        scope.clone(),
    )];
    let references = vec![
        unqualified_ref(
            source_id,
            current.clone(),
            4,
            10,
            "LaterStep",
            Some(scope.clone()),
        ),
        unqualified_ref(source_id, current.clone(), 6, 40, "LaterStep", Some(scope)),
    ];

    let resolved = LabelResolver::new(&projections).resolve(&current, &namespace, &references);

    assert_unresolved_label(&resolved, 0, LabelExpectation::ProofOrTheorem, "LaterStep");
    assert_resolved_label(&resolved, 1, "app::main::proof::LaterStep");
}

#[test]
fn qualified_and_lowered_grouped_item_citations_use_module_label_projections() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let dep = module_id("dep", "logic");
    let namespace = NamespacePath::new("logic");
    let current_namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let imported_contribution = contribution(&mut contributions, dep.clone(), source_id, 0);
    let dep_fixture = ProjectionFixture::new(
        source_id,
        dep.clone(),
        namespace.clone(),
        imported_contribution,
    );
    let projections = vec![
        imported_theorem_projection(&dep_fixture, "Th1", 10),
        imported_theorem_projection(&dep_fixture, "G1", 20),
        imported_theorem_projection(&dep_fixture, "G2", 30),
    ];
    let references = vec![
        qualified_ref(
            source_id,
            current.clone(),
            dep.clone(),
            namespace.clone(),
            2,
            50,
            "Th1",
        ),
        qualified_ref(
            source_id,
            current.clone(),
            dep.clone(),
            namespace.clone(),
            3,
            60,
            "G1",
        ),
        qualified_ref(
            source_id,
            current.clone(),
            dep.clone(),
            namespace,
            4,
            70,
            "G2",
        ),
    ];

    let resolved =
        LabelResolver::new(&projections).resolve(&current, &current_namespace, &references);

    assert_resolved_label(&resolved, 0, "dep::logic::theorem::Th1");
    assert_resolved_label(&resolved, 1, "dep::logic::theorem::G1");
    assert_resolved_label(&resolved, 2, "dep::logic::theorem::G2");
}

#[test]
fn imported_local_only_labels_are_not_visible_to_citations() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let dep = module_id("dep", "logic");
    let namespace = NamespacePath::new("logic");
    let current_namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let imported_contribution = contribution(&mut contributions, dep.clone(), source_id, 0);
    let dep_fixture = ProjectionFixture::new(
        source_id,
        dep.clone(),
        namespace.clone(),
        imported_contribution,
    );
    let projections = vec![
        imported_theorem_projection(&dep_fixture, "Hidden", 10)
            .with_export_status(ExportStatus::LocalOnly),
    ];
    let references = vec![
        unqualified_ref(source_id, current.clone(), 2, 30, "Hidden", None),
        qualified_ref(
            source_id,
            current.clone(),
            dep,
            namespace.clone(),
            3,
            40,
            "Hidden",
        ),
    ];

    let resolved =
        LabelResolver::new(&projections).resolve(&current, &current_namespace, &references);

    assert_unresolved_label(&resolved, 0, LabelExpectation::ProofOrTheorem, "Hidden");
    assert_unresolved_label(&resolved, 1, LabelExpectation::Theorem, "Hidden");
    assert!(
        resolved
            .index()
            .visible_candidates(&namespace, "Hidden")
            .is_empty()
    );
}

#[test]
fn recovered_empty_and_failed_namespace_references_are_unresolved() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let scope = LabelScopePath::new(vec![0]);
    let (recovered_site, recovered_origin) = reference_site(source_id, current.clone(), 10, "A", 1);
    let (empty_site, empty_origin) = reference_site(source_id, current.clone(), 20, "", 2);
    let (failed_site, failed_origin) = reference_site(source_id, current.clone(), 30, "B", 3);
    let references = vec![
        LabelReferenceCandidate::unqualified_citation(
            recovered_site,
            recovered_origin.recovered(),
            1,
            Some(scope),
        ),
        LabelReferenceCandidate::unqualified_citation(empty_site, empty_origin, 2, None),
        LabelReferenceCandidate::failed_namespace(
            failed_site,
            failed_origin,
            3,
            LabelExpectation::Theorem,
        ),
    ];

    let resolved = LabelResolver::new(&[]).resolve(&current, &namespace, &references);

    assert_unresolved_label(&resolved, 0, LabelExpectation::ProofOrTheorem, "A");
    assert_unresolved_label(&resolved, 1, LabelExpectation::ProofOrTheorem, "");
    assert_unresolved_label(&resolved, 2, LabelExpectation::Theorem, "B");
}

#[test]
fn recovered_label_projections_do_not_emit_conflict_diagnostics() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, current.clone(), source_id, 0);
    let fixture =
        ProjectionFixture::new(source_id, current.clone(), namespace.clone(), contribution);
    let clean = current_theorem_projection(&fixture, "A", 10, 1);
    let mut recovered_data = fixture.data("A", LabelKind::Theorem, "theorem", 20, 2);
    recovered_data.origin = recovered_data.origin.recovered();
    let recovered = LabelProjection::current_module(recovered_data, 2)
        .with_visibility(Visibility::Public)
        .with_export_status(ExportStatus::Exported);
    let projections = vec![clean, recovered];
    let references = vec![unqualified_ref(
        source_id,
        current.clone(),
        3,
        30,
        "A",
        None,
    )];

    let resolved = LabelResolver::new(&projections).resolve(&current, &namespace, &references);

    assert!(resolved.diagnostics().is_empty());
    assert_resolved_label(&resolved, 0, "app::main::theorem::A");
}

#[test]
fn ambiguous_cross_family_citations_keep_sorted_candidates() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, current.clone(), source_id, 0);
    let fixture =
        ProjectionFixture::new(source_id, current.clone(), namespace.clone(), contribution);
    let scope = LabelScopePath::new(vec![0]);
    let projections = vec![
        current_theorem_projection(&fixture, "A", 20, 1),
        proof_step_projection(&fixture, "A", 10, 2, scope.clone()),
    ];
    let references = vec![unqualified_ref(
        source_id,
        current.clone(),
        3,
        30,
        "A",
        Some(scope),
    )];

    let resolved = LabelResolver::new(&projections).resolve(&current, &namespace, &references);

    let entry = resolved.table().get(resolved.ids()[0]).unwrap();
    let LabelResolution::Ambiguous(ambiguous) = entry.resolution() else {
        panic!("expected ambiguous label reference");
    };
    assert_eq!(
        ambiguous
            .candidates()
            .iter()
            .map(|candidate| candidate.origin().as_str())
            .collect::<Vec<_>>(),
        vec!["app::main::proof::A", "app::main::theorem::A"]
    );
}

#[test]
fn label_index_and_reference_table_order_are_deterministic() {
    let source_id = source_id();
    let current = module_id("app", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, current.clone(), source_id, 0);
    let fixture =
        ProjectionFixture::new(source_id, current.clone(), namespace.clone(), contribution);
    let projections = vec![
        current_theorem_projection(&fixture, "Z", 30, 3),
        current_theorem_projection(&fixture, "A", 10, 1),
        current_theorem_projection(&fixture, "M", 20, 2),
    ];
    let references = vec![
        unqualified_ref(source_id, current.clone(), 6, 60, "Z", None),
        unqualified_ref(source_id, current.clone(), 4, 40, "A", None),
        unqualified_ref(source_id, current.clone(), 5, 50, "M", None),
    ];

    let resolved = LabelResolver::new(&projections).resolve(&current, &namespace, &references);

    assert_eq!(
        resolved
            .index()
            .iter()
            .map(|entry| entry.origin_path().as_str())
            .collect::<Vec<_>>(),
        vec![
            "app::main::theorem::A",
            "app::main::theorem::M",
            "app::main::theorem::Z",
        ]
    );
    assert_eq!(
        resolved
            .ids()
            .iter()
            .map(|id| resolved.table().get(*id).unwrap().site().spelling())
            .collect::<Vec<_>>(),
        vec!["A", "M", "Z"]
    );
}

#[test]
fn source_collector_reproduces_exact_inner_to_outer_b5c_profile() {
    let source_id = source_id();
    let ast = b5c_inner_ast(source_id);
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection =
        ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contribution, &resolved)
            .unwrap()
            .collect()
            .unwrap();

    assert_eq!(collection.projections().len(), 1);
    assert_eq!(collection.references().len(), 1);
    let projection = &collection.projections()[0];
    assert_eq!(projection.primary_spelling(), "A");
    assert_eq!(projection.kind(), LabelKind::ProofStep);
    assert_eq!(projection.declaration_range(), range(source_id, 80, 81));
    assert_eq!(
        projection.origin_path().as_str(),
        "proof-step-v1|package=3:pkg|module=4:main|contribution=0|owner-kind=theorem|owner=33:ProofLabelInnerToOuterConfinement|owner-occurrence=0|proof-path=1:0|label=1:A|label-occurrence=0"
    );
    assert_eq!(projection.origin().source_id(), source_id);
    assert_eq!(projection.origin().module_id(), &module);
    assert_eq!(
        projection.origin().anchor(),
        &SourceAnchor::Range(range(source_id, 80, 81))
    );
    assert_eq!(projection.origin().structural_path(), &[57, 42, 8]);
    match projection.source() {
        LabelProjectionSource::CurrentModule {
            visible_after_ordinal,
            proof_scope: Some(scope),
        } => {
            assert_eq!(*visible_after_ordinal, 3);
            assert_eq!(scope.path(), &[0, 0]);
        }
        other => panic!("unexpected projection source: {other:?}"),
    }

    let reference = &collection.references()[0];
    assert_eq!(reference.site().node().index(), 52);
    assert_eq!(reference.site().range(), range(source_id, 165, 166));
    assert_eq!(reference.site().spelling(), "A");
    assert_eq!(reference.ordinal(), 5);
    assert_eq!(reference.origin().source_id(), source_id);
    assert_eq!(reference.origin().module_id(), &module);
    assert_eq!(
        reference.origin().anchor(),
        &SourceAnchor::Range(range(source_id, 165, 166))
    );
    assert_eq!(reference.origin().structural_path(), &[57, 55, 52]);
    match reference.scope() {
        LabelReferenceScope::Unqualified {
            proof_scope: Some(scope),
        } => assert_eq!(scope.path(), &[0]),
        other => panic!("unexpected reference scope: {other:?}"),
    }

    let result = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    assert_eq!(result.index().len(), 1);
    assert_eq!(result.table().len(), 1);
    assert!(result.diagnostics().is_empty());
    assert!(result.has_unresolved());
    assert_unresolved_label(&result, 0, LabelExpectation::ProofOrTheorem, "A");
}

#[test]
fn source_collector_reproduces_exact_sibling_b5c_profile() {
    let source_id = source_id();
    let ast = b5c_sibling_ast(source_id);
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection =
        ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contribution, &resolved)
            .unwrap()
            .collect()
            .unwrap();

    let [projection] = collection.projections() else {
        panic!("expected one projection");
    };
    assert_eq!(projection.declaration_range(), range(source_id, 75, 76));
    assert_eq!(projection.origin().source_id(), source_id);
    assert_eq!(projection.origin().module_id(), &module);
    assert_eq!(
        projection.origin().anchor(),
        &SourceAnchor::Range(range(source_id, 75, 76))
    );
    assert_eq!(projection.origin().structural_path(), &[67, 47, 8]);
    assert_eq!(
        projection.origin_path().as_str(),
        "proof-step-v1|package=3:pkg|module=4:main|contribution=0|owner-kind=theorem|owner=28:ProofLabelSiblingConfinement|owner-occurrence=0|proof-path=1:0|label=1:A|label-occurrence=0"
    );
    match projection.source() {
        LabelProjectionSource::CurrentModule {
            visible_after_ordinal,
            proof_scope: Some(scope),
        } => {
            assert_eq!(*visible_after_ordinal, 3);
            assert_eq!(scope.path(), &[0, 0]);
        }
        other => panic!("unexpected projection source: {other:?}"),
    }

    let [reference] = collection.references() else {
        panic!("expected one reference");
    };
    assert_eq!(reference.site().node().index(), 60);
    assert_eq!(reference.site().range(), range(source_id, 182, 183));
    assert_eq!(reference.site().spelling(), "A");
    assert_eq!(reference.ordinal(), 6);
    assert_eq!(reference.origin().source_id(), source_id);
    assert_eq!(reference.origin().module_id(), &module);
    assert_eq!(
        reference.origin().anchor(),
        &SourceAnchor::Range(range(source_id, 182, 183))
    );
    assert_eq!(reference.origin().structural_path(), &[67, 63, 60]);
    match reference.scope() {
        LabelReferenceScope::Unqualified {
            proof_scope: Some(scope),
        } => assert_eq!(scope.path(), &[0, 1]),
        other => panic!("unexpected reference scope: {other:?}"),
    }

    let result = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    assert!(result.diagnostics().is_empty());
    assert_unresolved_label(&result, 0, LabelExpectation::ProofOrTheorem, "A");

    let inner = b5c_inner_ast(source_id);
    let inner_resolved = SurfaceResolvedArena::lower(&inner, &module).unwrap();
    let inner_collection =
        ProofLabelSourceCollector::new(&inner, &module, namespace, contribution, &inner_resolved)
            .unwrap()
            .collect()
            .unwrap();
    assert_ne!(
        inner_collection.projections()[0].origin_path(),
        projection.origin_path(),
        "the two B5C owners must retain distinct canonical label identities"
    );
}

#[test]
fn source_collector_defers_own_proof_visibility_and_allows_post_completion_use() {
    let source_id = source_id();
    let ast = own_proof_and_post_completion_ast(source_id);
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection =
        ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contribution, &resolved)
            .unwrap()
            .collect()
            .unwrap();

    let [projection] = collection.projections() else {
        panic!("expected one projection");
    };
    assert_eq!(projection.visible_after_ordinal(), Some(2));
    assert_eq!(
        collection
            .references()
            .iter()
            .map(LabelReferenceCandidate::ordinal)
            .collect::<Vec<_>>(),
        vec![2, 3]
    );
    let result = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    assert_unresolved_label(&result, 0, LabelExpectation::ProofOrTheorem, "A");
    assert_resolved_label(&result, 1, projection.origin_path().as_str());
}

#[test]
fn source_collector_allows_enclosing_label_in_child_and_skips_unlisted_proof_children() {
    let source_id = source_id();
    let ast = enclosing_to_child_ast(source_id);
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection =
        ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contribution, &resolved)
            .unwrap()
            .collect()
            .unwrap();

    assert_eq!(collection.projections().len(), 1);
    assert_eq!(collection.references().len(), 1);
    assert_eq!(
        collection.projections()[0].proof_scope().unwrap().path(),
        &[0]
    );
    assert_eq!(collection.references()[0].ordinal(), 3);
    match collection.references()[0].scope() {
        LabelReferenceScope::Unqualified {
            proof_scope: Some(scope),
        } => assert_eq!(scope.path(), &[0, 0]),
        other => panic!("unexpected reference scope: {other:?}"),
    }
    let result = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    assert_resolved_label(
        &result,
        0,
        collection.projections()[0].origin_path().as_str(),
    );
}

#[test]
fn source_collector_mixed_reference_list_is_default_deny_and_ordered() {
    let source_id = source_id();
    let ast = mixed_reference_ast(source_id);
    let module = module_id("pkg", "main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection = ProofLabelSourceCollector::new(
        &ast,
        &module,
        NamespacePath::new("main"),
        contribution,
        &resolved,
    )
    .unwrap()
    .collect()
    .unwrap();

    assert!(collection.projections().is_empty());
    assert_eq!(
        collection
            .references()
            .iter()
            .map(|reference| (reference.site().spelling(), reference.ordinal()))
            .collect::<Vec<_>>(),
        vec![("A", 1), ("B", 1)]
    );
}

#[test]
fn source_collector_keeps_global_ordinals_and_theorem_roots_isolated() {
    let source_id = source_id();
    let ast = cross_theorem_ast(source_id);
    let module = module_id("pkg", "main");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collection =
        ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contribution, &resolved)
            .unwrap()
            .collect()
            .unwrap();

    assert_eq!(collection.projections().len(), 2);
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(|projection| projection.proof_scope().unwrap().path())
            .collect::<Vec<_>>(),
        vec![&[0][..], &[1][..]]
    );
    assert!(
        collection.projections()[0]
            .origin_path()
            .as_str()
            .contains("|owner-occurrence=0|")
    );
    assert!(
        collection.projections()[1]
            .origin_path()
            .as_str()
            .contains("|owner-occurrence=1|")
    );
    assert_eq!(collection.projections()[0].visible_after_ordinal(), Some(1));
    assert!(
        collection.projections()[0]
            .origin_path()
            .as_str()
            .ends_with("|label=1:A|label-occurrence=0")
    );
    assert!(
        collection.projections()[1]
            .origin_path()
            .as_str()
            .ends_with("|label=1:A|label-occurrence=0"),
        "same-spelling label occurrence resets in the later theorem proof scope"
    );
    assert_eq!(collection.references()[0].ordinal(), 2);
    assert!(
        collection.projections()[0].visible_after_ordinal().unwrap()
            < collection.references()[0].ordinal(),
        "the earlier theorem projection must be ordinal-eligible and fail only confinement"
    );
    let result = LabelResolver::new(collection.projections()).resolve(
        &module,
        &namespace,
        collection.references(),
    );
    assert!(result.diagnostics().is_empty());
    assert_unresolved_label(&result, 0, LabelExpectation::ProofOrTheorem, "A");
}

#[test]
fn source_collector_rejects_malformed_upper_chains_and_recovered_boundary() {
    let source_id = source_id();
    let module = module_id("pkg", "main");
    for ast in [
        malformed_upper_ast(source_id, UpperShape::MissingCompilation),
        malformed_upper_ast(source_id, UpperShape::AdditionalCompilation),
        malformed_upper_ast(source_id, UpperShape::WrongCompilationChild),
        malformed_upper_ast(source_id, UpperShape::RootWrongStructuralChild),
        malformed_upper_ast(source_id, UpperShape::TheoremDirectlyUnderRoot),
        malformed_upper_ast(source_id, UpperShape::MissingItemList),
        malformed_upper_ast(source_id, UpperShape::AdditionalItemList),
        relocated_theorem_ast(source_id, true),
        relocated_theorem_ast(source_id, false),
        recovered_proof_boundary_ast(source_id),
    ] {
        let mut contributions = SourceContributionIndex::new();
        let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
        let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        let collection = ProofLabelSourceCollector::new(
            &ast,
            &module,
            NamespacePath::new("main"),
            contribution,
            &resolved,
        )
        .unwrap()
        .collect()
        .unwrap();
        assert!(collection.projections().is_empty());
        assert!(collection.references().is_empty());
    }
}

#[test]
fn source_collector_rejects_wrong_module_and_reports_checked_overflow() {
    let source_id = source_id();
    let ast = b5c_inner_ast(source_id);
    let module = module_id("pkg", "main");
    let wrong_module = module_id("pkg", "other");
    let namespace = NamespacePath::new("main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();

    assert!(matches!(
        ProofLabelSourceCollector::new(&ast, &wrong_module, namespace, contribution, &resolved),
        Err(ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::ModuleMismatch
        ))
    ));
    let stale_ast = b5c_sibling_ast(source_id);
    assert!(matches!(
        ProofLabelSourceCollector::new(
            &stale_ast,
            &module,
            NamespacePath::new("main"),
            contribution,
            &resolved
        ),
        Err(ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::NodeCountMismatch
        ))
    ));
    #[cfg(target_pointer_width = "64")]
    {
        let node = ast.root().unwrap();
        let overflowing = usize::try_from(u64::from(u32::MAX) + 1).unwrap();
        assert!(matches!(
            checked_scope_component(node, overflowing),
            Err(ProofLabelSourceCollectionError::ScopeComponentOverflow {
                node: error_node
            }) if error_node == node
        ));
        assert!(matches!(
            checked_structural_component_value(node, overflowing),
            Err(
                ProofLabelSourceCollectionError::StructuralPathComponentOverflow {
                    node: error_node
                }
            ) if error_node == node
        ));
    }
}

#[test]
fn source_collector_is_deterministic_and_identity_is_length_framed() {
    let source_id = source_id();
    let ast = b5c_inner_ast(source_id);
    let module = module_id("på", "mód");
    let namespace = NamespacePath::new("mód");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);
    let resolved = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let collector =
        ProofLabelSourceCollector::new(&ast, &module, namespace, contribution, &resolved).unwrap();

    let first = collector.collect().unwrap();
    let second = collector.collect().unwrap();
    assert_eq!(first, second);
    assert_eq!(first.clone(), first);
    assert!(
        first.projections()[0]
            .origin_path()
            .as_str()
            .starts_with("proof-step-v1|package=3:på|module=4:mód|contribution=0|")
    );

    let empty_path = proof_label_origin_path(&module, contribution, "Ow|ner", 2, &[], "Å:|", 3);
    assert_eq!(
        empty_path.as_str(),
        "proof-step-v1|package=3:på|module=4:mód|contribution=0|owner-kind=theorem|owner=6:Ow|ner|owner-occurrence=2|proof-path=0:|label=4:Å:||label-occurrence=3"
    );
}

#[test]
fn proof_step_identity_mutates_each_framed_component_independently() {
    let source_id = source_id();
    let base_module = module_id("pkg", "main");
    let mut contributions = SourceContributionIndex::new();
    let base_contribution = contribution(&mut contributions, base_module.clone(), source_id, 0);
    let other_contribution = contribution(&mut contributions, base_module.clone(), source_id, 10);
    let base = proof_label_origin_path(
        &base_module,
        base_contribution,
        "Owner",
        0,
        &[0, 2],
        "Label",
        0,
    );
    assert_eq!(
        base.as_str(),
        "proof-step-v1|package=3:pkg|module=4:main|contribution=0|owner-kind=theorem|owner=5:Owner|owner-occurrence=0|proof-path=2:0,2|label=5:Label|label-occurrence=0"
    );

    let mutations = [
        proof_label_origin_path(
            &module_id("other", "main"),
            base_contribution,
            "Owner",
            0,
            &[0, 2],
            "Label",
            0,
        ),
        proof_label_origin_path(
            &module_id("pkg", "other"),
            base_contribution,
            "Owner",
            0,
            &[0, 2],
            "Label",
            0,
        ),
        proof_label_origin_path(
            &base_module,
            other_contribution,
            "Owner",
            0,
            &[0, 2],
            "Label",
            0,
        ),
        proof_label_origin_path(
            &base_module,
            base_contribution,
            "Other",
            0,
            &[0, 2],
            "Label",
            0,
        ),
        proof_label_origin_path(
            &base_module,
            base_contribution,
            "Owner",
            1,
            &[0, 2],
            "Label",
            0,
        ),
        proof_label_origin_path(
            &base_module,
            base_contribution,
            "Owner",
            0,
            &[0, 3],
            "Label",
            0,
        ),
        proof_label_origin_path(
            &base_module,
            base_contribution,
            "Owner",
            0,
            &[0, 2],
            "Other",
            0,
        ),
        proof_label_origin_path(
            &base_module,
            base_contribution,
            "Owner",
            0,
            &[0, 2],
            "Label",
            1,
        ),
    ];
    for mutation in mutations {
        assert_ne!(mutation, base);
    }

    let exact_bytes = proof_label_origin_path(
        &module_id("på", "mód"),
        base_contribution,
        "Öw|ner",
        2,
        &[],
        "Å:|",
        3,
    );
    assert_eq!(
        exact_bytes.as_str(),
        "proof-step-v1|package=3:på|module=4:mód|contribution=0|owner-kind=theorem|owner=7:Öw|ner|owner-occurrence=2|proof-path=0:|label=4:Å:||label-occurrence=3"
    );

    let composed =
        proof_label_origin_path(&base_module, base_contribution, "Owner", 0, &[], "Å", 0);
    let decomposed = proof_label_origin_path(
        &base_module,
        base_contribution,
        "Owner",
        0,
        &[],
        "A\u{030a}",
        0,
    );
    assert_eq!(
        composed.as_str(),
        "proof-step-v1|package=3:pkg|module=4:main|contribution=0|owner-kind=theorem|owner=5:Owner|owner-occurrence=0|proof-path=0:|label=2:Å|label-occurrence=0"
    );
    assert_eq!(
        decomposed.as_str(),
        "proof-step-v1|package=3:pkg|module=4:main|contribution=0|owner-kind=theorem|owner=5:Owner|owner-occurrence=0|proof-path=0:|label=3:A\u{030a}|label-occurrence=0"
    );
    assert_ne!(
        composed, decomposed,
        "identity must preserve exact parser bytes without Unicode normalization"
    );
}

#[test]
fn source_collector_accepts_root_to_compilation_with_direct_token_siblings() {
    let source_id = source_id();
    let mut builder = CollectorAstBuilder::new(source_id);
    let statement = builder.valid_statement("A", Some("A"), false);
    let theorem = builder.valid_theorem("Owner", vec![statement]);
    let ast = builder.finish_items(vec![theorem]);

    let root = ast.root_view().unwrap();
    assert!(
        root.child_views()
            .filter(|child| matches!(child.kind(), SurfaceNodeKind::Token(_)))
            .count()
            > 1
    );
    assert_eq!(
        root.child_views()
            .filter(|child| matches!(child.kind(), SurfaceNodeKind::CompilationUnit))
            .count(),
        1
    );
    let collection = collect_fixture(&ast);
    assert_eq!(collection.projections().len(), 1);
    assert_eq!(collection.references().len(), 1);
}

#[test]
fn source_collector_accepts_compilation_to_exact_item_list() {
    let source_id = source_id();
    let mut builder = CollectorAstBuilder::new(source_id);
    let statement = builder.valid_statement("A", None, false);
    let theorem = builder.valid_theorem("Owner", vec![statement]);
    let ast = builder.finish_items(vec![theorem]);

    let item_list = exact_proof_label_item_list(&ast).expect("exact upper chain");
    assert!(matches!(item_list.kind(), SurfaceNodeKind::ItemList));
    assert_eq!(collect_fixture(&ast).projections().len(), 1);
}

#[test]
fn source_collector_scans_only_direct_item_list_theorems() {
    let source_id = source_id();
    let mut builder = CollectorAstBuilder::new(source_id);
    let hidden_statement = builder.valid_statement("Hidden", Some("Hidden"), false);
    let hidden_theorem = builder.valid_theorem("HiddenOwner", vec![hidden_statement]);
    let wrapper = builder.node(SurfaceNodeKind::VisibleItem, vec![hidden_theorem]);
    let direct_statement = builder.valid_statement("Direct", Some("Direct"), false);
    let direct_theorem = builder.valid_theorem("DirectOwner", vec![direct_statement]);
    let ast = builder.finish_items(vec![wrapper, direct_theorem]);

    let collection = collect_fixture(&ast);
    assert_eq!(
        collection
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        vec!["Direct"]
    );
    assert_eq!(
        collection
            .references()
            .iter()
            .map(|reference| (reference.site().spelling(), reference.ordinal()))
            .collect::<Vec<_>>(),
        vec![("Direct", 1)]
    );
}

#[test]
fn source_collector_default_denies_every_representative_unsupported_item_owner() {
    let source_id = source_id();
    for kind in [
        SurfaceNodeKind::LemmaItem,
        SurfaceNodeKind::VisibleItem,
        SurfaceNodeKind::StatementItem,
        SurfaceNodeKind::DefinitionBlockItem,
        SurfaceNodeKind::RegistrationBlockItem,
        SurfaceNodeKind::ClaimBlockItem,
        SurfaceNodeKind::Annotation,
        SurfaceNodeKind::PlaceholderItem,
    ] {
        let collection = collect_fixture(&unsupported_item_wrapper_ast(source_id, kind.clone()));
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            vec!["Sentinel"],
            "unsupported item kind {kind:?} must not be descended"
        );
        assert_eq!(
            collection.projections()[0].proof_scope().unwrap().path(),
            &[0],
            "unsupported item kind {kind:?} must not allocate a theorem root"
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| (reference.site().spelling(), reference.ordinal()))
                .collect::<Vec<_>>(),
            vec![("Sentinel", 1)],
            "unsupported item kind {kind:?} must consume no ordinal"
        );
    }

    let recovered = collect_fixture(&recovered_item_wrapper_ast(source_id));
    assert_eq!(
        recovered
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        vec!["Sentinel"]
    );
    assert_eq!(recovered.references()[0].ordinal(), 1);
}

#[test]
fn source_collector_default_denies_every_representative_unlisted_proof_child() {
    let source_id = source_id();
    for kind in [
        SurfaceNodeKind::LetStatement,
        SurfaceNodeKind::AssumptionStatement,
        SurfaceNodeKind::GivenStatement,
        SurfaceNodeKind::TakeStatement,
        SurfaceNodeKind::SetStatement,
        SurfaceNodeKind::ConsiderStatement,
        SurfaceNodeKind::ReconsiderStatement,
        SurfaceNodeKind::CaseReasoningStatement,
        SurfaceNodeKind::CaseItem,
        SurfaceNodeKind::SupposeItem,
        SurfaceNodeKind::NowStatement,
        SurfaceNodeKind::HerebyStatement,
        SurfaceNodeKind::IterativeEqualityStatement,
    ] {
        let collection = collect_fixture(&unsupported_proof_child_ast(source_id, kind.clone()));
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            vec!["Sentinel"],
            "unlisted proof child {kind:?} must not be descended"
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| (reference.site().spelling(), reference.ordinal()))
                .collect::<Vec<_>>(),
            vec![("Sentinel", 1)],
            "unlisted proof child {kind:?} must consume no ordinal"
        );
    }
}

#[test]
fn source_collector_rejects_every_required_theorem_owner_shape_mutation() {
    let source_id = source_id();
    for mutation in [
        TheoremShapeMutation::WrongRole,
        TheoremShapeMutation::WrongOwnerKind,
        TheoremShapeMutation::WrongColon,
        TheoremShapeMutation::MissingProof,
        TheoremShapeMutation::AdditionalProof,
        TheoremShapeMutation::WrappedProof,
        TheoremShapeMutation::RecoveredRole,
        TheoremShapeMutation::RecoveredOwner,
        TheoremShapeMutation::RecoveredColon,
    ] {
        let collection = collect_fixture(&malformed_theorem_owner_ast(source_id, mutation));
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            vec!["Sentinel"],
            "malformed theorem mutation {mutation:?} must not be descended"
        );
        assert_eq!(
            collection.projections()[0].proof_scope().unwrap().path(),
            &[0],
            "malformed theorem mutation {mutation:?} must not allocate a root"
        );
        assert_eq!(
            collection.references()[0].ordinal(),
            1,
            "malformed theorem mutation {mutation:?} must consume no ordinal"
        );
    }
}

#[test]
fn source_collector_rejects_every_malformed_or_recovered_proof_boundary() {
    let source_id = source_id();
    for mutation in [
        ProofBoundaryMutation::MissingEnd,
        ProofBoundaryMutation::WrongStart,
        ProofBoundaryMutation::WrongEnd,
        ProofBoundaryMutation::RecoveredStart,
        ProofBoundaryMutation::RecoveredEnd,
        ProofBoundaryMutation::RecoveredInterior,
    ] {
        let collection = collect_fixture(&malformed_proof_boundary_ast(source_id, mutation));
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            vec!["Sentinel"],
            "malformed proof mutation {mutation:?} must not be descended"
        );
        assert_eq!(
            collection.projections()[0].proof_scope().unwrap().path(),
            &[0],
            "malformed proof mutation {mutation:?} must not allocate a root"
        );
        assert_eq!(
            collection.references()[0].ordinal(),
            1,
            "malformed proof mutation {mutation:?} must consume no ordinal"
        );
    }
}

#[test]
fn source_collector_rejects_every_malformed_compact_label_edge_but_keeps_statement_ordinal() {
    let source_id = source_id();
    for mutation in [
        CompactLabelMutation::MissingIdentifier,
        CompactLabelMutation::WrongIdentifierKind,
        CompactLabelMutation::MissingColon,
        CompactLabelMutation::WrongColon,
        CompactLabelMutation::RecoveredIdentifier,
        CompactLabelMutation::RecoveredColon,
        CompactLabelMutation::AdditionalProposition,
    ] {
        let collection = collect_fixture(&malformed_compact_label_ast(source_id, mutation));
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            vec!["Sentinel"],
            "malformed compact label {mutation:?} must emit no projection"
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| (reference.site().spelling(), reference.ordinal()))
                .collect::<Vec<_>>(),
            vec![("MutRef", 1), ("Sentinel", 2)],
            "malformed label {mutation:?} must not reject its supported statement"
        );
    }
}

#[test]
fn source_collector_rejects_every_malformed_simple_reference_edge() {
    let source_id = source_id();
    for mutation in [
        ReferenceMutation::MissingIdentifier,
        ReferenceMutation::WrongIdentifierKind,
        ReferenceMutation::AdditionalChild,
        ReferenceMutation::RecoveredIdentifier,
    ] {
        let collection = collect_fixture(&malformed_reference_ast(source_id, mutation));
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            vec!["MutLabel", "Sentinel"]
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| (reference.site().spelling(), reference.ordinal()))
                .collect::<Vec<_>>(),
            vec![("Sentinel", 2)],
            "malformed reference {mutation:?} must emit no row"
        );
    }
}

#[test]
fn source_collector_default_denies_relocated_wrapped_and_computation_edges() {
    let source_id = source_id();
    for mutation in [
        JustificationMutation::WrongFirstToken,
        JustificationMutation::RecoveredFirstToken,
        JustificationMutation::AdditionalReferenceList,
        JustificationMutation::ComputationInstead,
        JustificationMutation::WrappedJustification,
        JustificationMutation::WrappedReferenceList,
        JustificationMutation::RelocatedIntoProposition,
    ] {
        let collection = collect_fixture(&malformed_justification_edge_ast(source_id, mutation));
        assert_eq!(
            collection
                .projections()
                .iter()
                .map(LabelProjection::primary_spelling)
                .collect::<Vec<_>>(),
            vec!["MutLabel", "Sentinel"]
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| (reference.site().spelling(), reference.ordinal()))
                .collect::<Vec<_>>(),
            vec![("Sentinel", 2)],
            "rejected edge {mutation:?} must emit no reference and consume no extra ordinal"
        );
    }

    let relocated_proof = collect_fixture(&malformed_justification_edge_ast(
        source_id,
        JustificationMutation::ProofRelocatedIntoProposition,
    ));
    assert_eq!(
        relocated_proof
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        vec!["MutLabel", "Sentinel"]
    );
    assert_eq!(
        relocated_proof.projections()[0].visible_after_ordinal(),
        Some(1),
        "a proof below Proposition must not be descended or delay visibility"
    );
    assert_eq!(
        relocated_proof
            .references()
            .iter()
            .map(|reference| (reference.site().spelling(), reference.ordinal()))
            .collect::<Vec<_>>(),
        vec![("MutRef", 1), ("Sentinel", 2)]
    );

    let conclusion = collect_fixture(&malformed_justification_edge_ast(
        source_id,
        JustificationMutation::ConclusionLabel,
    ));
    assert_eq!(
        conclusion
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        vec!["Sentinel"],
        "ConclusionStatement proposition labels are excluded"
    );
    assert_eq!(
        conclusion
            .references()
            .iter()
            .map(|reference| (reference.site().spelling(), reference.ordinal()))
            .collect::<Vec<_>>(),
        vec![("MutRef", 1), ("Sentinel", 2)]
    );
}

#[test]
fn source_collector_consumes_supported_unlabelled_statement_ordinals_only() {
    let source_id = source_id();
    let mut builder = CollectorAstBuilder::new(source_id);
    let compact_proposition = builder.proposition(None, None, true);
    let compact = builder.compact(compact_proposition, None);
    let conclusion_proposition = builder.proposition(None, None, true);
    let conclusion = builder.conclusion(conclusion_proposition, None, None);
    let sentinel = builder.valid_statement("Sentinel", Some("Sentinel"), false);
    let theorem = builder.valid_theorem("Owner", vec![compact, conclusion, sentinel]);
    let collection = collect_fixture(&builder.finish_items(vec![theorem]));

    assert_eq!(collection.projections().len(), 1);
    assert_eq!(collection.projections()[0].visible_after_ordinal(), Some(3));
    assert_eq!(
        collection
            .references()
            .iter()
            .map(|reference| (reference.site().spelling(), reference.ordinal()))
            .collect::<Vec<_>>(),
        vec![("Sentinel", 3)]
    );
}

#[test]
fn source_collector_accepts_two_child_label_and_never_descends_semantic_children() {
    let source_id = source_id();
    let mut builder = CollectorAstBuilder::new(source_id);
    let two_child = builder.proposition(Some("TwoChild"), Some(":"), false);
    let statement = builder.compact(two_child, None);
    let theorem = builder.valid_theorem("Owner", vec![statement]);
    let ast = builder.finish_items(vec![theorem]);
    let collection = collect_fixture(&ast);
    assert_eq!(collection.projections()[0].primary_spelling(), "TwoChild");
    assert!(collection.references().is_empty());

    let mut builder = CollectorAstBuilder::new(source_id);
    let hidden_reference = builder.reference("Hidden", false, false);
    let semantic = builder.node(SurfaceNodeKind::FormulaExpression, vec![hidden_reference]);
    let label = builder.token(SurfaceTokenKind::Identifier, "Visible");
    let colon = builder.token(SurfaceTokenKind::ReservedSymbol, ":");
    let proposition = builder.node(SurfaceNodeKind::Proposition, vec![label, colon, semantic]);
    let statement = builder.compact(proposition, None);
    let theorem = builder.valid_theorem("Owner", vec![statement]);
    let ast = builder.finish_items(vec![theorem]);
    let collection = collect_fixture(&ast);
    assert_eq!(collection.projections()[0].primary_spelling(), "Visible");
    assert!(collection.references().is_empty());
}

#[test]
fn source_collector_identity_is_stable_under_formatting_owner_and_order_mutations() {
    let source_id = source_id();
    let base = collect_fixture(&two_theorem_identity_ast(
        source_id,
        0,
        "FirstOwner",
        "StableOwner",
        false,
    ));
    let formatted = collect_fixture(&two_theorem_identity_ast(
        source_id,
        500,
        "FirstOwner",
        "StableOwner",
        false,
    ));
    assert_eq!(
        base.projections()
            .iter()
            .map(|projection| projection.origin_path().as_str())
            .collect::<Vec<_>>(),
        formatted
            .projections()
            .iter()
            .map(|projection| projection.origin_path().as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        base.references()
            .iter()
            .map(|reference| reference.site().spelling())
            .collect::<Vec<_>>(),
        vec!["FirstRef", "SecondRef"]
    );

    let renamed = collect_fixture(&two_theorem_identity_ast(
        source_id,
        0,
        "RenamedFirstOwner",
        "StableOwner",
        false,
    ));
    let base_stable = base
        .projections()
        .iter()
        .find(|projection| projection.primary_spelling() == "SecondLabel")
        .unwrap();
    let renamed_stable = renamed
        .projections()
        .iter()
        .find(|projection| projection.primary_spelling() == "SecondLabel")
        .unwrap();
    assert_eq!(base_stable.origin_path(), renamed_stable.origin_path());

    let reordered = collect_fixture(&two_theorem_identity_ast(
        source_id,
        0,
        "FirstOwner",
        "StableOwner",
        true,
    ));
    assert_eq!(
        reordered
            .projections()
            .iter()
            .map(LabelProjection::primary_spelling)
            .collect::<Vec<_>>(),
        vec!["SecondLabel", "FirstLabel"]
    );
    assert_eq!(
        reordered
            .references()
            .iter()
            .map(|reference| reference.site().spelling())
            .collect::<Vec<_>>(),
        vec!["SecondRef", "FirstRef"]
    );
    for spelling in ["FirstLabel", "SecondLabel"] {
        let before = base
            .projections()
            .iter()
            .find(|projection| projection.primary_spelling() == spelling)
            .unwrap();
        let after = reordered
            .projections()
            .iter()
            .find(|projection| projection.primary_spelling() == spelling)
            .unwrap();
        assert_eq!(before.origin_path(), after.origin_path());
    }
}

#[test]
fn source_collector_identity_tracks_proof_topology_and_occurrence_only() {
    let source_id = source_id();
    let root = collect_fixture(&label_topology_ast(source_id, false));
    let nested = collect_fixture(&label_topology_ast(source_id, true));
    assert!(
        root.projections()[0]
            .origin_path()
            .as_str()
            .contains("|proof-path=0:|")
    );
    assert!(
        nested.projections()[0]
            .origin_path()
            .as_str()
            .contains("|proof-path=1:0|")
    );
    assert_ne!(
        root.projections()[0].origin_path(),
        nested.projections()[0].origin_path()
    );

    let repeated = collect_fixture(&same_scope_labels_ast(source_id));
    assert_eq!(repeated.projections().len(), 2);
    assert!(
        repeated.projections()[0]
            .origin_path()
            .as_str()
            .ends_with("|label-occurrence=0")
    );
    assert!(
        repeated.projections()[1]
            .origin_path()
            .as_str()
            .ends_with("|label-occurrence=1")
    );
    assert_ne!(
        repeated.projections()[0].origin_path(),
        repeated.projections()[1].origin_path()
    );
}

#[derive(Clone, Copy)]
enum ValidationAstMutation {
    None,
    Kind,
    Children,
    Range,
    Recovery,
    Root,
}

fn validation_ast(source_id: SourceId, mutation: ValidationAstMutation) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let token = if matches!(mutation, ValidationAstMutation::Recovery) {
        builder.add_recovered_token(
            SurfaceTokenKind::ReservedWord,
            "token",
            range(source_id, 0, 5),
        )
    } else {
        builder.add_token(
            SurfaceTokenKind::ReservedWord,
            "token",
            range(source_id, 0, 5),
        )
    };
    let item_kind = if matches!(mutation, ValidationAstMutation::Kind) {
        SurfaceNodeKind::PlaceholderItem
    } else {
        SurfaceNodeKind::ItemList
    };
    let item_children = if matches!(mutation, ValidationAstMutation::Children) {
        vec![token]
    } else {
        Vec::new()
    };
    let item_range = if matches!(mutation, ValidationAstMutation::Range) {
        range(source_id, 10, 11)
    } else {
        range(source_id, 0, 5)
    };
    let item_list = builder.add_node(item_kind, item_range, item_children);
    let compilation = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, 5),
        vec![item_list],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 5),
        vec![token, compilation],
    );
    let root = if matches!(mutation, ValidationAstMutation::Root) {
        compilation
    } else {
        root
    };
    builder.finish(Some(root), None)
}

fn proof_label_surface_error_class(error: ProofLabelSourceCollectionError) -> &'static str {
    match error {
        ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::SourceMismatch,
        ) => "source",
        ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::ModuleMismatch,
        ) => "module",
        ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::NodeCountMismatch,
        ) => "count",
        ProofLabelSourceCollectionError::SurfaceArena(SurfaceResolvedArenaError::RootMismatch) => {
            "root"
        }
        ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::NodeKindMismatch { .. },
        ) => "kind",
        ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::ChildListMismatch { .. },
        ) => "children",
        ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::RangeMismatch { .. },
        ) => "range",
        ProofLabelSourceCollectionError::SurfaceArena(
            SurfaceResolvedArenaError::RecoveryMismatch { .. },
        ) => "recovery",
        _ => "other",
    }
}

fn assert_collector_rejects_stale_arena(
    ast: &SurfaceAst,
    module: &ModuleId,
    contribution: SourceContributionId,
    resolved: &SurfaceResolvedArena,
    expected: &str,
) {
    let constructor_error = ProofLabelSourceCollector::new(
        ast,
        module,
        NamespacePath::new("main"),
        contribution,
        resolved,
    )
    .err()
    .expect("constructor must reject stale arena");
    assert_eq!(proof_label_surface_error_class(constructor_error), expected);

    let collector = ProofLabelSourceCollector {
        ast,
        namespace: NamespacePath::new("main"),
        contribution,
        resolved,
    };
    let collect_error = collector
        .collect()
        .expect_err("collect must revalidate stale arena");
    assert_eq!(proof_label_surface_error_class(collect_error), expected);
}

#[test]
fn source_collector_forwards_r032a_source_node_shape_range_and_recovery_errors() {
    let (source_id, other_source_id) = distinct_source_ids();
    let module = module_id("pkg", "main");
    let base = validation_ast(source_id, ValidationAstMutation::None);
    let resolved = SurfaceResolvedArena::lower(&base, &module).unwrap();
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), source_id, 0);

    let cases = [
        (
            validation_ast(other_source_id, ValidationAstMutation::None),
            "source",
        ),
        (
            validation_ast(source_id, ValidationAstMutation::Kind),
            "kind",
        ),
        (
            validation_ast(source_id, ValidationAstMutation::Children),
            "children",
        ),
        (
            validation_ast(source_id, ValidationAstMutation::Range),
            "range",
        ),
        (
            validation_ast(source_id, ValidationAstMutation::Recovery),
            "recovery",
        ),
        (
            validation_ast(source_id, ValidationAstMutation::Root),
            "root",
        ),
    ];
    for (ast, expected) in &cases {
        assert_collector_rejects_stale_arena(ast, &module, contribution, &resolved, expected);
    }

    let wrong_module = module_id("pkg", "other");
    let error = ProofLabelSourceCollector::new(
        &base,
        &wrong_module,
        NamespacePath::new("main"),
        contribution,
        &resolved,
    )
    .err()
    .expect("wrong module must be rejected");
    assert!(
        error
            .to_string()
            .contains("invalid proof-label surface arena")
    );
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(proof_label_surface_error_class(error), "module");

    let larger = b5c_inner_ast(source_id);
    assert_collector_rejects_stale_arena(&larger, &module, contribution, &resolved, "count");
}

fn b5c_inner_ast(source_id: SourceId) -> SurfaceAst {
    let tokens = vec![
        (SurfaceTokenKind::ReservedWord, "theorem", 0, 7),
        (
            SurfaceTokenKind::Identifier,
            "ProofLabelInnerToOuterConfinement",
            8,
            41,
        ),
        (SurfaceTokenKind::ReservedSymbol, ":", 41, 42),
        (SurfaceTokenKind::ReservedWord, "thesis", 43, 49),
        (SurfaceTokenKind::ReservedWord, "proof", 50, 55),
        (SurfaceTokenKind::ReservedWord, "thus", 58, 62),
        (SurfaceTokenKind::ReservedWord, "thesis", 63, 69),
        (SurfaceTokenKind::ReservedWord, "proof", 70, 75),
        (SurfaceTokenKind::Identifier, "A", 80, 81),
        (SurfaceTokenKind::ReservedSymbol, ":", 81, 82),
        (SurfaceTokenKind::ReservedWord, "thesis", 83, 89),
        (SurfaceTokenKind::ReservedWord, "proof", 90, 95),
        (SurfaceTokenKind::ReservedWord, "thus", 102, 106),
        (SurfaceTokenKind::ReservedWord, "thesis", 107, 113),
        (SurfaceTokenKind::ReservedSymbol, ";", 113, 114),
        (SurfaceTokenKind::ReservedWord, "end", 119, 122),
        (SurfaceTokenKind::ReservedSymbol, ";", 122, 123),
        (SurfaceTokenKind::ReservedWord, "thus", 128, 132),
        (SurfaceTokenKind::ReservedWord, "thesis", 133, 139),
        (SurfaceTokenKind::ReservedSymbol, ";", 139, 140),
        (SurfaceTokenKind::ReservedWord, "end", 143, 146),
        (SurfaceTokenKind::ReservedSymbol, ";", 146, 147),
        (SurfaceTokenKind::ReservedWord, "thus", 150, 154),
        (SurfaceTokenKind::ReservedWord, "thesis", 155, 161),
        (SurfaceTokenKind::ReservedWord, "by", 162, 164),
        (SurfaceTokenKind::Identifier, "A", 165, 166),
        (SurfaceTokenKind::ReservedSymbol, ";", 166, 167),
        (SurfaceTokenKind::ReservedWord, "end", 168, 171),
        (SurfaceTokenKind::ReservedSymbol, ";", 171, 172),
    ];
    let nodes = vec![
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            43,
            49,
            &[3],
        ),
        node(SurfaceNodeKind::FormulaExpression, 43, 49, &[29]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            63,
            69,
            &[6],
        ),
        node(SurfaceNodeKind::FormulaExpression, 63, 69, &[31]),
        node(SurfaceNodeKind::Proposition, 63, 69, &[32]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            83,
            89,
            &[10],
        ),
        node(SurfaceNodeKind::FormulaExpression, 83, 89, &[34]),
        node(SurfaceNodeKind::Proposition, 80, 89, &[8, 9, 35]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            107,
            113,
            &[13],
        ),
        node(SurfaceNodeKind::FormulaExpression, 107, 113, &[37]),
        node(SurfaceNodeKind::Proposition, 107, 113, &[38]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            102,
            114,
            &[12, 39, 14],
        ),
        node(SurfaceNodeKind::ProofBlock, 90, 122, &[11, 40, 15]),
        node(SurfaceNodeKind::CompactStatement, 80, 123, &[36, 41, 16]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            133,
            139,
            &[18],
        ),
        node(SurfaceNodeKind::FormulaExpression, 133, 139, &[43]),
        node(SurfaceNodeKind::Proposition, 133, 139, &[44]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            128,
            140,
            &[17, 45, 19],
        ),
        node(SurfaceNodeKind::ProofBlock, 70, 146, &[7, 42, 46, 20]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            58,
            147,
            &[5, 33, 47, 21],
        ),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            155,
            161,
            &[23],
        ),
        node(SurfaceNodeKind::FormulaExpression, 155, 161, &[49]),
        node(SurfaceNodeKind::Proposition, 155, 161, &[50]),
        node(SurfaceNodeKind::Reference, 165, 166, &[25]),
        node(SurfaceNodeKind::ReferenceList, 165, 166, &[52]),
        node(SurfaceNodeKind::JustificationClause, 162, 166, &[24, 53]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            150,
            167,
            &[22, 51, 54, 26],
        ),
        node(SurfaceNodeKind::ProofBlock, 50, 171, &[4, 48, 55, 27]),
        node(SurfaceNodeKind::TheoremItem, 0, 172, &[0, 1, 2, 30, 56, 28]),
        node(SurfaceNodeKind::ItemList, 0, 172, &[57]),
        node(SurfaceNodeKind::CompilationUnit, 0, 172, &[58]),
        node(
            SurfaceNodeKind::Root,
            0,
            172,
            &(0..=28).chain(std::iter::once(59)).collect::<Vec<_>>(),
        ),
    ];
    build_surface_ast(source_id, tokens, nodes)
}

fn b5c_sibling_ast(source_id: SourceId) -> SurfaceAst {
    let tokens = vec![
        (SurfaceTokenKind::ReservedWord, "theorem", 0, 7),
        (
            SurfaceTokenKind::Identifier,
            "ProofLabelSiblingConfinement",
            8,
            36,
        ),
        (SurfaceTokenKind::ReservedSymbol, ":", 36, 37),
        (SurfaceTokenKind::ReservedWord, "thesis", 38, 44),
        (SurfaceTokenKind::ReservedWord, "proof", 45, 50),
        (SurfaceTokenKind::ReservedWord, "thus", 53, 57),
        (SurfaceTokenKind::ReservedWord, "thesis", 58, 64),
        (SurfaceTokenKind::ReservedWord, "proof", 65, 70),
        (SurfaceTokenKind::Identifier, "A", 75, 76),
        (SurfaceTokenKind::ReservedSymbol, ":", 76, 77),
        (SurfaceTokenKind::ReservedWord, "thesis", 78, 84),
        (SurfaceTokenKind::ReservedWord, "proof", 85, 90),
        (SurfaceTokenKind::ReservedWord, "thus", 97, 101),
        (SurfaceTokenKind::ReservedWord, "thesis", 102, 108),
        (SurfaceTokenKind::ReservedSymbol, ";", 108, 109),
        (SurfaceTokenKind::ReservedWord, "end", 114, 117),
        (SurfaceTokenKind::ReservedSymbol, ";", 117, 118),
        (SurfaceTokenKind::ReservedWord, "thus", 123, 127),
        (SurfaceTokenKind::ReservedWord, "thesis", 128, 134),
        (SurfaceTokenKind::ReservedSymbol, ";", 134, 135),
        (SurfaceTokenKind::ReservedWord, "end", 138, 141),
        (SurfaceTokenKind::ReservedSymbol, ";", 141, 142),
        (SurfaceTokenKind::ReservedWord, "thus", 145, 149),
        (SurfaceTokenKind::ReservedWord, "thesis", 150, 156),
        (SurfaceTokenKind::ReservedWord, "proof", 157, 162),
        (SurfaceTokenKind::ReservedWord, "thus", 167, 171),
        (SurfaceTokenKind::ReservedWord, "thesis", 172, 178),
        (SurfaceTokenKind::ReservedWord, "by", 179, 181),
        (SurfaceTokenKind::Identifier, "A", 182, 183),
        (SurfaceTokenKind::ReservedSymbol, ";", 183, 184),
        (SurfaceTokenKind::ReservedWord, "end", 187, 190),
        (SurfaceTokenKind::ReservedSymbol, ";", 190, 191),
        (SurfaceTokenKind::ReservedWord, "end", 192, 195),
        (SurfaceTokenKind::ReservedSymbol, ";", 195, 196),
    ];
    let nodes = vec![
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            38,
            44,
            &[3],
        ),
        node(SurfaceNodeKind::FormulaExpression, 38, 44, &[34]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            58,
            64,
            &[6],
        ),
        node(SurfaceNodeKind::FormulaExpression, 58, 64, &[36]),
        node(SurfaceNodeKind::Proposition, 58, 64, &[37]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            78,
            84,
            &[10],
        ),
        node(SurfaceNodeKind::FormulaExpression, 78, 84, &[39]),
        node(SurfaceNodeKind::Proposition, 75, 84, &[8, 9, 40]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            102,
            108,
            &[13],
        ),
        node(SurfaceNodeKind::FormulaExpression, 102, 108, &[42]),
        node(SurfaceNodeKind::Proposition, 102, 108, &[43]),
        node(SurfaceNodeKind::ConclusionStatement, 97, 109, &[12, 44, 14]),
        node(SurfaceNodeKind::ProofBlock, 85, 117, &[11, 45, 15]),
        node(SurfaceNodeKind::CompactStatement, 75, 118, &[41, 46, 16]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            128,
            134,
            &[18],
        ),
        node(SurfaceNodeKind::FormulaExpression, 128, 134, &[48]),
        node(SurfaceNodeKind::Proposition, 128, 134, &[49]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            123,
            135,
            &[17, 50, 19],
        ),
        node(SurfaceNodeKind::ProofBlock, 65, 141, &[7, 47, 51, 20]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            53,
            142,
            &[5, 38, 52, 21],
        ),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            150,
            156,
            &[23],
        ),
        node(SurfaceNodeKind::FormulaExpression, 150, 156, &[54]),
        node(SurfaceNodeKind::Proposition, 150, 156, &[55]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            172,
            178,
            &[26],
        ),
        node(SurfaceNodeKind::FormulaExpression, 172, 178, &[57]),
        node(SurfaceNodeKind::Proposition, 172, 178, &[58]),
        node(SurfaceNodeKind::Reference, 182, 183, &[28]),
        node(SurfaceNodeKind::ReferenceList, 182, 183, &[60]),
        node(SurfaceNodeKind::JustificationClause, 179, 183, &[27, 61]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            167,
            184,
            &[25, 59, 62, 29],
        ),
        node(SurfaceNodeKind::ProofBlock, 157, 190, &[24, 63, 30]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            145,
            191,
            &[22, 56, 64, 31],
        ),
        node(SurfaceNodeKind::ProofBlock, 45, 195, &[4, 53, 65, 32]),
        node(SurfaceNodeKind::TheoremItem, 0, 196, &[0, 1, 2, 35, 66, 33]),
        node(SurfaceNodeKind::ItemList, 0, 196, &[67]),
        node(SurfaceNodeKind::CompilationUnit, 0, 196, &[68]),
        node(
            SurfaceNodeKind::Root,
            0,
            196,
            &(0..=33).chain(std::iter::once(69)).collect::<Vec<_>>(),
        ),
    ];
    build_surface_ast(source_id, tokens, nodes)
}

fn own_proof_and_post_completion_ast(source_id: SourceId) -> SurfaceAst {
    let tokens = vec![
        (SurfaceTokenKind::ReservedWord, "theorem", 0, 7),
        (SurfaceTokenKind::Identifier, "Owner", 8, 13),
        (SurfaceTokenKind::ReservedSymbol, ":", 13, 14),
        (SurfaceTokenKind::ReservedWord, "thesis", 15, 21),
        (SurfaceTokenKind::ReservedWord, "proof", 22, 27),
        (SurfaceTokenKind::Identifier, "A", 28, 29),
        (SurfaceTokenKind::ReservedSymbol, ":", 29, 30),
        (SurfaceTokenKind::ReservedWord, "thesis", 31, 37),
        (SurfaceTokenKind::ReservedWord, "proof", 38, 43),
        (SurfaceTokenKind::ReservedWord, "thus", 44, 48),
        (SurfaceTokenKind::ReservedWord, "thesis", 49, 55),
        (SurfaceTokenKind::ReservedWord, "by", 56, 58),
        (SurfaceTokenKind::Identifier, "A", 59, 60),
        (SurfaceTokenKind::ReservedSymbol, ";", 60, 61),
        (SurfaceTokenKind::ReservedWord, "end", 62, 65),
        (SurfaceTokenKind::ReservedSymbol, ";", 65, 66),
        (SurfaceTokenKind::ReservedWord, "thus", 67, 71),
        (SurfaceTokenKind::ReservedWord, "thesis", 72, 78),
        (SurfaceTokenKind::ReservedWord, "by", 79, 81),
        (SurfaceTokenKind::Identifier, "A", 82, 83),
        (SurfaceTokenKind::ReservedSymbol, ";", 83, 84),
        (SurfaceTokenKind::ReservedWord, "end", 85, 88),
        (SurfaceTokenKind::ReservedSymbol, ";", 88, 89),
    ];
    let nodes = vec![
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            15,
            21,
            &[3],
        ),
        node(SurfaceNodeKind::FormulaExpression, 15, 21, &[23]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            31,
            37,
            &[7],
        ),
        node(SurfaceNodeKind::FormulaExpression, 31, 37, &[25]),
        node(SurfaceNodeKind::Proposition, 28, 37, &[5, 6, 26]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            49,
            55,
            &[10],
        ),
        node(SurfaceNodeKind::FormulaExpression, 49, 55, &[28]),
        node(SurfaceNodeKind::Proposition, 49, 55, &[29]),
        node(SurfaceNodeKind::Reference, 59, 60, &[12]),
        node(SurfaceNodeKind::ReferenceList, 59, 60, &[31]),
        node(SurfaceNodeKind::JustificationClause, 56, 60, &[11, 32]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            44,
            61,
            &[9, 30, 33, 13],
        ),
        node(SurfaceNodeKind::ProofBlock, 38, 65, &[8, 34, 14]),
        node(SurfaceNodeKind::CompactStatement, 28, 66, &[27, 35, 15]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            72,
            78,
            &[17],
        ),
        node(SurfaceNodeKind::FormulaExpression, 72, 78, &[37]),
        node(SurfaceNodeKind::Proposition, 72, 78, &[38]),
        node(SurfaceNodeKind::Reference, 82, 83, &[19]),
        node(SurfaceNodeKind::ReferenceList, 82, 83, &[40]),
        node(SurfaceNodeKind::JustificationClause, 79, 83, &[18, 41]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            67,
            84,
            &[16, 39, 42, 20],
        ),
        node(SurfaceNodeKind::ProofBlock, 22, 88, &[4, 36, 43, 21]),
        node(SurfaceNodeKind::TheoremItem, 0, 89, &[0, 1, 2, 24, 44, 22]),
        node(SurfaceNodeKind::ItemList, 0, 89, &[45]),
        node(SurfaceNodeKind::CompilationUnit, 0, 89, &[46]),
        node(
            SurfaceNodeKind::Root,
            0,
            89,
            &(0..=22).chain(std::iter::once(47)).collect::<Vec<_>>(),
        ),
    ];
    build_surface_ast(source_id, tokens, nodes)
}

fn enclosing_to_child_ast(source_id: SourceId) -> SurfaceAst {
    let tokens = vec![
        (SurfaceTokenKind::ReservedWord, "theorem", 0, 7),
        (SurfaceTokenKind::Identifier, "Owner", 8, 13),
        (SurfaceTokenKind::ReservedSymbol, ":", 13, 14),
        (SurfaceTokenKind::ReservedWord, "thesis", 15, 21),
        (SurfaceTokenKind::ReservedWord, "proof", 22, 27),
        (SurfaceTokenKind::Identifier, "A", 28, 29),
        (SurfaceTokenKind::ReservedSymbol, ":", 29, 30),
        (SurfaceTokenKind::ReservedWord, "thesis", 31, 37),
        (SurfaceTokenKind::ReservedSymbol, ";", 37, 38),
        (SurfaceTokenKind::ReservedWord, "thus", 39, 43),
        (SurfaceTokenKind::ReservedWord, "thesis", 44, 50),
        (SurfaceTokenKind::ReservedWord, "proof", 51, 56),
        (SurfaceTokenKind::ReservedWord, "thus", 57, 61),
        (SurfaceTokenKind::ReservedWord, "thesis", 62, 68),
        (SurfaceTokenKind::ReservedWord, "by", 69, 71),
        (SurfaceTokenKind::Identifier, "A", 72, 73),
        (SurfaceTokenKind::ReservedSymbol, ";", 73, 74),
        (SurfaceTokenKind::ReservedWord, "end", 75, 78),
        (SurfaceTokenKind::ReservedSymbol, ";", 78, 79),
        (SurfaceTokenKind::ReservedWord, "noise", 80, 85),
        (SurfaceTokenKind::ReservedWord, "end", 86, 89),
        (SurfaceTokenKind::ReservedSymbol, ";", 89, 90),
    ];
    let nodes = vec![
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            15,
            21,
            &[3],
        ),
        node(SurfaceNodeKind::FormulaExpression, 15, 21, &[22]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            31,
            37,
            &[7],
        ),
        node(SurfaceNodeKind::FormulaExpression, 31, 37, &[24]),
        node(SurfaceNodeKind::Proposition, 28, 37, &[5, 6, 25]),
        node(SurfaceNodeKind::CompactStatement, 28, 38, &[26, 8]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            44,
            50,
            &[10],
        ),
        node(SurfaceNodeKind::FormulaExpression, 44, 50, &[28]),
        node(SurfaceNodeKind::Proposition, 44, 50, &[29]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            62,
            68,
            &[13],
        ),
        node(SurfaceNodeKind::FormulaExpression, 62, 68, &[31]),
        node(SurfaceNodeKind::Proposition, 62, 68, &[32]),
        node(SurfaceNodeKind::Reference, 72, 73, &[15]),
        node(SurfaceNodeKind::ReferenceList, 72, 73, &[34]),
        node(SurfaceNodeKind::JustificationClause, 69, 73, &[14, 35]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            57,
            74,
            &[12, 33, 36, 16],
        ),
        node(SurfaceNodeKind::ProofBlock, 51, 78, &[11, 37, 17]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            39,
            79,
            &[9, 30, 38, 18],
        ),
        node(SurfaceNodeKind::ProofBlock, 22, 89, &[4, 27, 19, 39, 20]),
        node(SurfaceNodeKind::TheoremItem, 0, 90, &[0, 1, 2, 23, 40, 21]),
        node(SurfaceNodeKind::ItemList, 0, 90, &[41]),
        node(SurfaceNodeKind::CompilationUnit, 0, 90, &[42]),
        node(
            SurfaceNodeKind::Root,
            0,
            90,
            &(0..=21).chain(std::iter::once(43)).collect::<Vec<_>>(),
        ),
    ];
    build_surface_ast(source_id, tokens, nodes)
}

fn mixed_reference_ast(source_id: SourceId) -> SurfaceAst {
    let tokens = vec![
        (SurfaceTokenKind::ReservedWord, "theorem", 0, 7),
        (SurfaceTokenKind::Identifier, "Owner", 8, 13),
        (SurfaceTokenKind::ReservedSymbol, ":", 13, 14),
        (SurfaceTokenKind::ReservedWord, "thesis", 15, 21),
        (SurfaceTokenKind::ReservedWord, "proof", 22, 27),
        (SurfaceTokenKind::ReservedWord, "thus", 28, 32),
        (SurfaceTokenKind::ReservedWord, "thesis", 33, 39),
        (SurfaceTokenKind::ReservedWord, "by", 40, 42),
        (SurfaceTokenKind::Identifier, "A", 43, 44),
        (SurfaceTokenKind::ReservedSymbol, ",", 44, 45),
        (SurfaceTokenKind::Identifier, "Q", 46, 47),
        (SurfaceTokenKind::ReservedSymbol, ",", 47, 48),
        (SurfaceTokenKind::Identifier, "G", 49, 50),
        (SurfaceTokenKind::ReservedSymbol, ",", 50, 51),
        (SurfaceTokenKind::Identifier, "Bulk", 52, 56),
        (SurfaceTokenKind::ReservedSymbol, ",", 56, 57),
        (SurfaceTokenKind::Identifier, "Templated", 58, 67),
        (SurfaceTokenKind::Identifier, "Arg", 68, 71),
        (SurfaceTokenKind::ReservedSymbol, ",", 71, 72),
        (SurfaceTokenKind::Identifier, "B", 73, 74),
        (SurfaceTokenKind::ReservedSymbol, ";", 74, 75),
        (SurfaceTokenKind::ReservedWord, "noise", 76, 81),
        (SurfaceTokenKind::ReservedWord, "end", 82, 85),
        (SurfaceTokenKind::ReservedSymbol, ";", 85, 86),
    ];
    let nodes = vec![
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            15,
            21,
            &[3],
        ),
        node(SurfaceNodeKind::FormulaExpression, 15, 21, &[24]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            33,
            39,
            &[6],
        ),
        node(SurfaceNodeKind::FormulaExpression, 33, 39, &[26]),
        node(SurfaceNodeKind::Proposition, 33, 39, &[27]),
        node(SurfaceNodeKind::Reference, 43, 44, &[8]),
        node(SurfaceNodeKind::QualifiedReference, 46, 47, &[10]),
        node(SurfaceNodeKind::GroupedReference, 49, 50, &[12]),
        node(SurfaceNodeKind::BulkReference, 52, 56, &[14]),
        node(SurfaceNodeKind::TemplateArgument, 68, 71, &[17]),
        node(SurfaceNodeKind::TemplateArguments, 68, 71, &[33]),
        node(SurfaceNodeKind::Reference, 58, 71, &[16, 34]),
        node(SurfaceNodeKind::Reference, 73, 74, &[19]),
        node(
            SurfaceNodeKind::ReferenceList,
            43,
            74,
            &[29, 9, 30, 11, 31, 13, 32, 15, 35, 18, 36],
        ),
        node(SurfaceNodeKind::JustificationClause, 40, 74, &[7, 37]),
        node(SurfaceNodeKind::CompactStatement, 28, 75, &[5, 28, 38, 20]),
        node(SurfaceNodeKind::NowStatement, 76, 81, &[]),
        node(SurfaceNodeKind::ProofBlock, 22, 85, &[4, 39, 21, 40, 22]),
        node(SurfaceNodeKind::TheoremItem, 0, 86, &[0, 1, 2, 25, 41, 23]),
        node(SurfaceNodeKind::ItemList, 0, 86, &[42]),
        node(SurfaceNodeKind::CompilationUnit, 0, 86, &[43]),
        node(
            SurfaceNodeKind::Root,
            0,
            86,
            &(0..=23).chain(std::iter::once(44)).collect::<Vec<_>>(),
        ),
    ];
    build_surface_ast(source_id, tokens, nodes)
}

fn cross_theorem_ast(source_id: SourceId) -> SurfaceAst {
    let tokens = vec![
        (SurfaceTokenKind::ReservedWord, "theorem", 0, 7),
        (SurfaceTokenKind::Identifier, "Same", 8, 12),
        (SurfaceTokenKind::ReservedSymbol, ":", 12, 13),
        (SurfaceTokenKind::ReservedWord, "thesis", 14, 20),
        (SurfaceTokenKind::ReservedWord, "proof", 21, 26),
        (SurfaceTokenKind::Identifier, "A", 27, 28),
        (SurfaceTokenKind::ReservedSymbol, ":", 28, 29),
        (SurfaceTokenKind::ReservedWord, "thesis", 30, 36),
        (SurfaceTokenKind::ReservedSymbol, ";", 36, 37),
        (SurfaceTokenKind::ReservedWord, "end", 38, 41),
        (SurfaceTokenKind::ReservedSymbol, ";", 41, 42),
        (SurfaceTokenKind::ReservedWord, "theorem", 43, 50),
        (SurfaceTokenKind::Identifier, "Same", 51, 55),
        (SurfaceTokenKind::ReservedSymbol, ":", 55, 56),
        (SurfaceTokenKind::ReservedWord, "thesis", 57, 63),
        (SurfaceTokenKind::ReservedWord, "proof", 64, 69),
        (SurfaceTokenKind::ReservedWord, "thus", 70, 74),
        (SurfaceTokenKind::ReservedWord, "thesis", 75, 81),
        (SurfaceTokenKind::ReservedWord, "by", 82, 84),
        (SurfaceTokenKind::Identifier, "A", 85, 86),
        (SurfaceTokenKind::ReservedSymbol, ";", 86, 87),
        (SurfaceTokenKind::Identifier, "A", 88, 89),
        (SurfaceTokenKind::ReservedSymbol, ":", 89, 90),
        (SurfaceTokenKind::ReservedWord, "thesis", 91, 97),
        (SurfaceTokenKind::ReservedSymbol, ";", 97, 98),
        (SurfaceTokenKind::ReservedWord, "end", 99, 102),
        (SurfaceTokenKind::ReservedSymbol, ";", 102, 103),
    ];
    let nodes = vec![
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            14,
            20,
            &[3],
        ),
        node(SurfaceNodeKind::FormulaExpression, 14, 20, &[27]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            30,
            36,
            &[7],
        ),
        node(SurfaceNodeKind::FormulaExpression, 30, 36, &[29]),
        node(SurfaceNodeKind::Proposition, 27, 36, &[5, 6, 30]),
        node(SurfaceNodeKind::CompactStatement, 27, 37, &[31, 8]),
        node(SurfaceNodeKind::ProofBlock, 21, 41, &[4, 32, 9]),
        node(SurfaceNodeKind::TheoremItem, 0, 42, &[0, 1, 2, 28, 33, 10]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            57,
            63,
            &[14],
        ),
        node(SurfaceNodeKind::FormulaExpression, 57, 63, &[35]),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            75,
            81,
            &[17],
        ),
        node(SurfaceNodeKind::FormulaExpression, 75, 81, &[37]),
        node(SurfaceNodeKind::Proposition, 75, 81, &[38]),
        node(SurfaceNodeKind::Reference, 85, 86, &[19]),
        node(SurfaceNodeKind::ReferenceList, 85, 86, &[40]),
        node(SurfaceNodeKind::JustificationClause, 82, 86, &[18, 41]),
        node(
            SurfaceNodeKind::ConclusionStatement,
            70,
            87,
            &[16, 39, 42, 20],
        ),
        node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            91,
            97,
            &[23],
        ),
        node(SurfaceNodeKind::FormulaExpression, 91, 97, &[44]),
        node(SurfaceNodeKind::Proposition, 88, 97, &[21, 22, 45]),
        node(SurfaceNodeKind::CompactStatement, 88, 98, &[46, 24]),
        node(SurfaceNodeKind::ProofBlock, 64, 102, &[15, 43, 47, 25]),
        node(
            SurfaceNodeKind::TheoremItem,
            43,
            103,
            &[11, 12, 13, 36, 48, 26],
        ),
        node(SurfaceNodeKind::ItemList, 0, 103, &[34, 49]),
        node(SurfaceNodeKind::CompilationUnit, 0, 103, &[50]),
        node(
            SurfaceNodeKind::Root,
            0,
            103,
            &(0..=26).chain(std::iter::once(51)).collect::<Vec<_>>(),
        ),
    ];
    build_surface_ast(source_id, tokens, nodes)
}

#[derive(Clone, Copy)]
enum UpperShape {
    MissingCompilation,
    AdditionalCompilation,
    WrongCompilationChild,
    RootWrongStructuralChild,
    TheoremDirectlyUnderRoot,
    MissingItemList,
    AdditionalItemList,
}

fn malformed_upper_ast(source_id: SourceId, shape: UpperShape) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let token = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "theorem",
        range(source_id, 0, 7),
    );
    let root = match shape {
        UpperShape::MissingCompilation => {
            builder.add_node(SurfaceNodeKind::Root, range(source_id, 0, 7), vec![token])
        }
        UpperShape::AdditionalCompilation => {
            let first_list =
                builder.add_node(SurfaceNodeKind::ItemList, range(source_id, 0, 7), vec![]);
            let first = builder.add_node(
                SurfaceNodeKind::CompilationUnit,
                range(source_id, 0, 7),
                vec![first_list],
            );
            let second_list =
                builder.add_node(SurfaceNodeKind::ItemList, range(source_id, 0, 7), vec![]);
            let second = builder.add_node(
                SurfaceNodeKind::CompilationUnit,
                range(source_id, 0, 7),
                vec![second_list],
            );
            builder.add_node(
                SurfaceNodeKind::Root,
                range(source_id, 0, 7),
                vec![token, first, second],
            )
        }
        UpperShape::WrongCompilationChild => {
            let theorem =
                builder.add_node(SurfaceNodeKind::TheoremItem, range(source_id, 0, 7), vec![]);
            let compilation = builder.add_node(
                SurfaceNodeKind::CompilationUnit,
                range(source_id, 0, 7),
                vec![theorem],
            );
            builder.add_node(
                SurfaceNodeKind::Root,
                range(source_id, 0, 7),
                vec![token, compilation],
            )
        }
        UpperShape::RootWrongStructuralChild => {
            let item_list =
                builder.add_node(SurfaceNodeKind::ItemList, range(source_id, 0, 7), vec![]);
            let compilation = builder.add_node(
                SurfaceNodeKind::CompilationUnit,
                range(source_id, 0, 7),
                vec![item_list],
            );
            let wrong = builder.add_node(
                SurfaceNodeKind::PlaceholderItem,
                range(source_id, 0, 7),
                vec![],
            );
            builder.add_node(
                SurfaceNodeKind::Root,
                range(source_id, 0, 7),
                vec![token, compilation, wrong],
            )
        }
        UpperShape::TheoremDirectlyUnderRoot => {
            let theorem =
                builder.add_node(SurfaceNodeKind::TheoremItem, range(source_id, 0, 7), vec![]);
            builder.add_node(
                SurfaceNodeKind::Root,
                range(source_id, 0, 7),
                vec![token, theorem],
            )
        }
        UpperShape::MissingItemList => {
            let compilation = builder.add_node(
                SurfaceNodeKind::CompilationUnit,
                range(source_id, 0, 7),
                vec![],
            );
            builder.add_node(
                SurfaceNodeKind::Root,
                range(source_id, 0, 7),
                vec![token, compilation],
            )
        }
        UpperShape::AdditionalItemList => {
            let first = builder.add_node(SurfaceNodeKind::ItemList, range(source_id, 0, 7), vec![]);
            let second =
                builder.add_node(SurfaceNodeKind::ItemList, range(source_id, 0, 7), vec![]);
            let compilation = builder.add_node(
                SurfaceNodeKind::CompilationUnit,
                range(source_id, 0, 7),
                vec![first, second],
            );
            builder.add_node(
                SurfaceNodeKind::Root,
                range(source_id, 0, 7),
                vec![token, compilation],
            )
        }
    };
    builder.finish(Some(root), None)
}

fn recovered_proof_boundary_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let theorem = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "theorem",
        range(source_id, 0, 7),
    );
    let owner = builder.add_token(
        SurfaceTokenKind::Identifier,
        "Owner",
        range(source_id, 8, 13),
    );
    let colon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ":",
        range(source_id, 13, 14),
    );
    let thesis = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "thesis",
        range(source_id, 15, 21),
    );
    let proof = builder.add_recovered_token(
        SurfaceTokenKind::ReservedWord,
        "proof",
        range(source_id, 22, 27),
    );
    let label = builder.add_token(SurfaceTokenKind::Identifier, "A", range(source_id, 28, 29));
    let label_colon = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ":",
        range(source_id, 29, 30),
    );
    let statement_thesis = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "thesis",
        range(source_id, 31, 37),
    );
    let statement_end = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 37, 38),
    );
    let end = builder.add_token(
        SurfaceTokenKind::ReservedWord,
        "end",
        range(source_id, 39, 42),
    );
    let theorem_end = builder.add_token(
        SurfaceTokenKind::ReservedSymbol,
        ";",
        range(source_id, 42, 43),
    );
    let theorem_constant = builder.add_node(
        SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
        range(source_id, 15, 21),
        vec![thesis],
    );
    let theorem_formula = builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, 15, 21),
        vec![theorem_constant],
    );
    let statement_constant = builder.add_node(
        SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
        range(source_id, 31, 37),
        vec![statement_thesis],
    );
    let statement_formula = builder.add_node(
        SurfaceNodeKind::FormulaExpression,
        range(source_id, 31, 37),
        vec![statement_constant],
    );
    let proposition = builder.add_node(
        SurfaceNodeKind::Proposition,
        range(source_id, 28, 37),
        vec![label, label_colon, statement_formula],
    );
    let statement = builder.add_node(
        SurfaceNodeKind::CompactStatement,
        range(source_id, 28, 38),
        vec![proposition, statement_end],
    );
    let proof_block = builder.add_node(
        SurfaceNodeKind::ProofBlock,
        range(source_id, 22, 42),
        vec![proof, statement, end],
    );
    let theorem_item = builder.add_node(
        SurfaceNodeKind::TheoremItem,
        range(source_id, 0, 43),
        vec![
            theorem,
            owner,
            colon,
            theorem_formula,
            proof_block,
            theorem_end,
        ],
    );
    let item_list = builder.add_node(
        SurfaceNodeKind::ItemList,
        range(source_id, 0, 43),
        vec![theorem_item],
    );
    let compilation = builder.add_node(
        SurfaceNodeKind::CompilationUnit,
        range(source_id, 0, 43),
        vec![item_list],
    );
    let root = builder.add_node(
        SurfaceNodeKind::Root,
        range(source_id, 0, 43),
        vec![
            theorem,
            owner,
            colon,
            thesis,
            proof,
            label,
            label_colon,
            statement_thesis,
            statement_end,
            end,
            theorem_end,
            compilation,
        ],
    );
    builder.finish(Some(root), None)
}

struct TestNode {
    kind: SurfaceNodeKind,
    start: usize,
    end: usize,
    children: Vec<usize>,
}

fn node(kind: SurfaceNodeKind, start: usize, end: usize, children: &[usize]) -> TestNode {
    TestNode {
        kind,
        start,
        end,
        children: children.to_vec(),
    }
}

fn build_surface_ast(
    source_id: SourceId,
    tokens: Vec<(SurfaceTokenKind, &'static str, usize, usize)>,
    nodes: Vec<TestNode>,
) -> SurfaceAst {
    let mut builder = SurfaceAstBuilder::new(source_id);
    let mut ids = Vec::new();
    for (kind, text, start, end) in tokens {
        ids.push(builder.add_token(kind, text, range(source_id, start, end)));
    }
    for node in nodes {
        let children = node.children.iter().map(|index| ids[*index]).collect();
        ids.push(builder.add_node(node.kind, range(source_id, node.start, node.end), children));
    }
    builder.finish(ids.last().copied(), None)
}

struct CollectorAstBuilder {
    source_id: SourceId,
    builder: SurfaceAstBuilder,
    base: usize,
    cursor: usize,
}

impl CollectorAstBuilder {
    fn new(source_id: SourceId) -> Self {
        Self::with_offset(source_id, 0)
    }

    fn with_offset(source_id: SourceId, offset: usize) -> Self {
        Self {
            source_id,
            builder: SurfaceAstBuilder::new(source_id),
            base: offset,
            cursor: offset,
        }
    }

    fn token(&mut self, kind: SurfaceTokenKind, text: &str) -> SurfaceBuilderNodeId {
        let start = self.cursor;
        let width = text.len().max(1);
        self.cursor += width + 1;
        self.builder
            .add_token(kind, text, range(self.source_id, start, start + width))
    }

    fn recovered_token(&mut self, kind: SurfaceTokenKind, text: &str) -> SurfaceBuilderNodeId {
        let start = self.cursor;
        let width = text.len().max(1);
        self.cursor += width + 1;
        self.builder
            .add_recovered_token(kind, text, range(self.source_id, start, start + width))
    }

    fn node(
        &mut self,
        kind: SurfaceNodeKind,
        children: Vec<SurfaceBuilderNodeId>,
    ) -> SurfaceBuilderNodeId {
        self.builder.add_node(
            kind,
            range(self.source_id, self.base, self.cursor.max(self.base + 1)),
            children,
        )
    }

    fn formula(&mut self) -> SurfaceBuilderNodeId {
        let thesis = self.token(SurfaceTokenKind::ReservedWord, "thesis");
        let constant = self.node(
            SurfaceNodeKind::FormulaConstant(SurfaceFormulaConstant::Thesis),
            vec![thesis],
        );
        self.node(SurfaceNodeKind::FormulaExpression, vec![constant])
    }

    fn proposition(
        &mut self,
        label: Option<&str>,
        colon: Option<&str>,
        include_semantic_child: bool,
    ) -> SurfaceBuilderNodeId {
        let mut children = Vec::new();
        if let Some(label) = label {
            children.push(self.token(SurfaceTokenKind::Identifier, label));
        }
        if let Some(colon) = colon {
            children.push(self.token(SurfaceTokenKind::ReservedSymbol, colon));
        }
        if include_semantic_child {
            let formula = self.formula();
            children.push(formula);
        }
        self.node(SurfaceNodeKind::Proposition, children)
    }

    fn reference(
        &mut self,
        spelling: &str,
        additional_child: bool,
        recovered_identifier: bool,
    ) -> SurfaceBuilderNodeId {
        let identifier = if recovered_identifier {
            self.recovered_token(SurfaceTokenKind::Identifier, spelling)
        } else {
            self.token(SurfaceTokenKind::Identifier, spelling)
        };
        let mut children = vec![identifier];
        if additional_child {
            let arguments = self.node(SurfaceNodeKind::TemplateArguments, Vec::new());
            children.push(arguments);
        }
        self.node(SurfaceNodeKind::Reference, children)
    }

    fn justification(
        &mut self,
        first: (&str, SurfaceTokenKind),
        reference_children: Vec<SurfaceBuilderNodeId>,
        additional_list: bool,
    ) -> SurfaceBuilderNodeId {
        let first = self.token(first.1, first.0);
        let list = self.node(SurfaceNodeKind::ReferenceList, reference_children);
        let mut children = vec![first, list];
        if additional_list {
            let second = self.node(SurfaceNodeKind::ReferenceList, Vec::new());
            children.push(second);
        }
        self.node(SurfaceNodeKind::JustificationClause, children)
    }

    fn compact(
        &mut self,
        proposition: SurfaceBuilderNodeId,
        justification: Option<SurfaceBuilderNodeId>,
    ) -> SurfaceBuilderNodeId {
        let mut children = vec![proposition];
        if let Some(justification) = justification {
            children.push(justification);
        }
        let semicolon = self.token(SurfaceTokenKind::ReservedSymbol, ";");
        children.push(semicolon);
        self.node(SurfaceNodeKind::CompactStatement, children)
    }

    fn conclusion(
        &mut self,
        proposition: SurfaceBuilderNodeId,
        justification: Option<SurfaceBuilderNodeId>,
        proof: Option<SurfaceBuilderNodeId>,
    ) -> SurfaceBuilderNodeId {
        let thus = self.token(SurfaceTokenKind::ReservedWord, "thus");
        let mut children = vec![thus, proposition];
        if let Some(justification) = justification {
            children.push(justification);
        }
        if let Some(proof) = proof {
            children.push(proof);
        }
        let semicolon = self.token(SurfaceTokenKind::ReservedSymbol, ";");
        children.push(semicolon);
        self.node(SurfaceNodeKind::ConclusionStatement, children)
    }

    fn proof(
        &mut self,
        statements: Vec<SurfaceBuilderNodeId>,
        first: (&str, bool),
        last: (&str, bool),
    ) -> SurfaceBuilderNodeId {
        let first = if first.1 {
            self.recovered_token(SurfaceTokenKind::ReservedWord, first.0)
        } else {
            self.token(SurfaceTokenKind::ReservedWord, first.0)
        };
        let last = if last.1 {
            self.recovered_token(SurfaceTokenKind::ReservedWord, last.0)
        } else {
            self.token(SurfaceTokenKind::ReservedWord, last.0)
        };
        let mut children = vec![first];
        children.extend(statements);
        children.push(last);
        self.node(SurfaceNodeKind::ProofBlock, children)
    }

    fn theorem(
        &mut self,
        owner: &str,
        proof: Option<SurfaceBuilderNodeId>,
        role: &str,
        colon: &str,
        additional_proof: Option<SurfaceBuilderNodeId>,
    ) -> SurfaceBuilderNodeId {
        let role = self.token(SurfaceTokenKind::ReservedWord, role);
        let owner = self.token(SurfaceTokenKind::Identifier, owner);
        let colon = self.token(SurfaceTokenKind::ReservedSymbol, colon);
        let formula = self.formula();
        let mut children = vec![role, owner, colon, formula];
        if let Some(proof) = proof {
            children.push(proof);
        }
        if let Some(proof) = additional_proof {
            children.push(proof);
        }
        let semicolon = self.token(SurfaceTokenKind::ReservedSymbol, ";");
        children.push(semicolon);
        self.node(SurfaceNodeKind::TheoremItem, children)
    }

    fn valid_statement(
        &mut self,
        label: &str,
        reference: Option<&str>,
        include_semantic_child: bool,
    ) -> SurfaceBuilderNodeId {
        let proposition = self.proposition(Some(label), Some(":"), include_semantic_child);
        let justification = reference.map(|reference| {
            let reference = self.reference(reference, false, false);
            self.justification(
                ("by", SurfaceTokenKind::ReservedWord),
                vec![reference],
                false,
            )
        });
        self.compact(proposition, justification)
    }

    fn valid_theorem(
        &mut self,
        owner: &str,
        statements: Vec<SurfaceBuilderNodeId>,
    ) -> SurfaceBuilderNodeId {
        let proof = self.proof(statements, ("proof", false), ("end", false));
        self.theorem(owner, Some(proof), "theorem", ":", None)
    }

    fn finish_items(mut self, items: Vec<SurfaceBuilderNodeId>) -> SurfaceAst {
        let item_list = self.node(SurfaceNodeKind::ItemList, items);
        let compilation = self.node(SurfaceNodeKind::CompilationUnit, vec![item_list]);
        let mut root_children = self.builder.token_node_ids().to_vec();
        root_children.push(compilation);
        let root = self.node(SurfaceNodeKind::Root, root_children);
        self.builder.finish(Some(root), None)
    }
}

fn collect_fixture(ast: &SurfaceAst) -> ProofLabelSourceCollection {
    let module = module_id("pkg", "main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), ast.source_id, 0);
    let resolved = SurfaceResolvedArena::lower(ast, &module).unwrap();
    ProofLabelSourceCollector::new(
        ast,
        &module,
        NamespacePath::new("main"),
        contribution,
        &resolved,
    )
    .unwrap()
    .collect()
    .unwrap()
}

fn collect_proof_fixture(ast: &SurfaceAst) -> ProofLabelSourceCollection {
    let module = module_id("pkg", "main");
    let mut contributions = SourceContributionIndex::new();
    let contribution = contribution(&mut contributions, module.clone(), ast.source_id, 0);
    let resolved = SurfaceResolvedArena::lower(ast, &module).unwrap();
    ProofLabelSourceCollector::new(
        ast,
        &module,
        NamespacePath::new("main"),
        contribution,
        &resolved,
    )
    .unwrap()
    .collect_with_proof_organization()
    .unwrap()
}

fn two_theorem_identity_ast(
    source_id: SourceId,
    offset: usize,
    first_owner: &str,
    second_owner: &str,
    reverse_items: bool,
) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::with_offset(source_id, offset);
    let first_statement = builder.valid_statement("FirstLabel", Some("FirstRef"), false);
    let first = builder.valid_theorem(first_owner, vec![first_statement]);
    let second_statement = builder.valid_statement("SecondLabel", Some("SecondRef"), false);
    let second = builder.valid_theorem(second_owner, vec![second_statement]);
    let items = if reverse_items {
        vec![second, first]
    } else {
        vec![first, second]
    };
    builder.finish_items(items)
}

fn label_topology_ast(source_id: SourceId, nested: bool) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let labelled = builder.valid_statement("Topology", None, false);
    let statements = if nested {
        let child_proof = builder.proof(vec![labelled], ("proof", false), ("end", false));
        let proposition = builder.proposition(None, None, true);
        let owner = builder.conclusion(proposition, None, Some(child_proof));
        vec![owner]
    } else {
        vec![labelled]
    };
    let theorem = builder.valid_theorem("Owner", statements);
    builder.finish_items(vec![theorem])
}

fn same_scope_labels_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let first = builder.valid_statement("Repeated", None, false);
    let second = builder.valid_statement("Repeated", None, false);
    let theorem = builder.valid_theorem("Owner", vec![first, second]);
    builder.finish_items(vec![theorem])
}

fn relocated_theorem_ast(source_id: SourceId, directly_under_root: bool) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let statement = builder.valid_statement("Hidden", Some("Hidden"), false);
    let theorem = builder.valid_theorem("HiddenOwner", vec![statement]);
    let mut root_children = builder.builder.token_node_ids().to_vec();
    if directly_under_root {
        root_children.push(theorem);
    } else {
        let compilation = builder.node(SurfaceNodeKind::CompilationUnit, vec![theorem]);
        root_children.push(compilation);
    }
    let root = builder.node(SurfaceNodeKind::Root, root_children);
    builder.builder.finish(Some(root), None)
}

fn unsupported_item_wrapper_ast(source_id: SourceId, kind: SurfaceNodeKind) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let hidden_statement = builder.valid_statement("Hidden", Some("Hidden"), false);
    let hidden_theorem = builder.valid_theorem("HiddenOwner", vec![hidden_statement]);
    let unsupported = builder.node(kind, vec![hidden_theorem]);
    let sentinel_statement = builder.valid_statement("Sentinel", Some("Sentinel"), false);
    let sentinel_theorem = builder.valid_theorem("SentinelOwner", vec![sentinel_statement]);
    builder.finish_items(vec![unsupported, sentinel_theorem])
}

fn recovered_item_wrapper_ast(source_id: SourceId) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let hidden_statement = builder.valid_statement("Hidden", Some("Hidden"), false);
    let hidden_theorem = builder.valid_theorem("HiddenOwner", vec![hidden_statement]);
    let recovered = builder.builder.add_recovery(
        SyntaxRecoveryKind::MissingItem,
        range(source_id, 0, 1),
        vec![hidden_theorem],
    );
    let sentinel_statement = builder.valid_statement("Sentinel", Some("Sentinel"), false);
    let sentinel_theorem = builder.valid_theorem("SentinelOwner", vec![sentinel_statement]);
    builder.finish_items(vec![recovered, sentinel_theorem])
}

fn unsupported_proof_child_ast(source_id: SourceId, kind: SurfaceNodeKind) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let hidden_statement = builder.valid_statement("Hidden", Some("Hidden"), false);
    let hidden_proof = builder.proof(vec![hidden_statement], ("proof", false), ("end", false));
    let unsupported = builder.node(kind, vec![hidden_proof]);
    let sentinel = builder.valid_statement("Sentinel", Some("Sentinel"), false);
    let theorem = builder.valid_theorem("Owner", vec![unsupported, sentinel]);
    builder.finish_items(vec![theorem])
}

#[derive(Clone, Copy, Debug)]
enum TheoremShapeMutation {
    WrongRole,
    WrongOwnerKind,
    WrongColon,
    MissingProof,
    AdditionalProof,
    WrappedProof,
    RecoveredRole,
    RecoveredOwner,
    RecoveredColon,
}

fn malformed_theorem_owner_ast(source_id: SourceId, mutation: TheoremShapeMutation) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let role = if matches!(mutation, TheoremShapeMutation::RecoveredRole) {
        builder.recovered_token(SurfaceTokenKind::ReservedWord, "theorem")
    } else {
        builder.token(
            SurfaceTokenKind::ReservedWord,
            if matches!(mutation, TheoremShapeMutation::WrongRole) {
                "lemma"
            } else {
                "theorem"
            },
        )
    };
    let owner = if matches!(mutation, TheoremShapeMutation::RecoveredOwner) {
        builder.recovered_token(SurfaceTokenKind::Identifier, "BadOwner")
    } else {
        builder.token(
            if matches!(mutation, TheoremShapeMutation::WrongOwnerKind) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::Identifier
            },
            "BadOwner",
        )
    };
    let colon = if matches!(mutation, TheoremShapeMutation::RecoveredColon) {
        builder.recovered_token(SurfaceTokenKind::ReservedSymbol, ":")
    } else {
        builder.token(
            SurfaceTokenKind::ReservedSymbol,
            if matches!(mutation, TheoremShapeMutation::WrongColon) {
                ";"
            } else {
                ":"
            },
        )
    };
    let formula = builder.formula();
    let hidden = builder.valid_statement("Hidden", Some("Hidden"), false);
    let proof = builder.proof(vec![hidden], ("proof", false), ("end", false));
    let mut children = vec![role, owner, colon, formula];
    match mutation {
        TheoremShapeMutation::MissingProof => {}
        TheoremShapeMutation::AdditionalProof => {
            children.push(proof);
            let second = builder.proof(Vec::new(), ("proof", false), ("end", false));
            children.push(second);
        }
        TheoremShapeMutation::WrappedProof => {
            let wrapper = builder.node(SurfaceNodeKind::VisibleItem, vec![proof]);
            children.push(wrapper);
        }
        _ => children.push(proof),
    }
    let end = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
    children.push(end);
    let malformed = builder.node(SurfaceNodeKind::TheoremItem, children);

    let sentinel_statement = builder.valid_statement("Sentinel", Some("Sentinel"), false);
    let sentinel = builder.valid_theorem("SentinelOwner", vec![sentinel_statement]);
    builder.finish_items(vec![malformed, sentinel])
}

#[derive(Clone, Copy, Debug)]
enum ProofBoundaryMutation {
    MissingEnd,
    WrongStart,
    WrongEnd,
    RecoveredStart,
    RecoveredEnd,
    RecoveredInterior,
}

fn malformed_proof_boundary_ast(
    source_id: SourceId,
    mutation: ProofBoundaryMutation,
) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let hidden = builder.valid_statement("Hidden", Some("Hidden"), false);
    let proof = match mutation {
        ProofBoundaryMutation::MissingEnd => {
            let start = builder.token(SurfaceTokenKind::ReservedWord, "proof");
            builder.node(SurfaceNodeKind::ProofBlock, vec![start, hidden])
        }
        ProofBoundaryMutation::WrongStart => {
            builder.proof(vec![hidden], ("begin", false), ("end", false))
        }
        ProofBoundaryMutation::WrongEnd => {
            builder.proof(vec![hidden], ("proof", false), ("stop", false))
        }
        ProofBoundaryMutation::RecoveredStart => {
            builder.proof(vec![hidden], ("proof", true), ("end", false))
        }
        ProofBoundaryMutation::RecoveredEnd => {
            builder.proof(vec![hidden], ("proof", false), ("end", true))
        }
        ProofBoundaryMutation::RecoveredInterior => {
            let start = builder.token(SurfaceTokenKind::ReservedWord, "proof");
            let recovery = builder.recovered_token(SurfaceTokenKind::ErrorRecovery, "?");
            let end = builder.token(SurfaceTokenKind::ReservedWord, "end");
            builder.node(
                SurfaceNodeKind::ProofBlock,
                vec![start, hidden, recovery, end],
            )
        }
    };
    let malformed = builder.theorem("BadOwner", Some(proof), "theorem", ":", None);
    let sentinel_statement = builder.valid_statement("Sentinel", Some("Sentinel"), false);
    let sentinel = builder.valid_theorem("SentinelOwner", vec![sentinel_statement]);
    builder.finish_items(vec![malformed, sentinel])
}

fn finish_statement_mutation(
    mut builder: CollectorAstBuilder,
    mutated: SurfaceBuilderNodeId,
) -> SurfaceAst {
    let sentinel = builder.valid_statement("Sentinel", Some("Sentinel"), false);
    let theorem = builder.valid_theorem("Owner", vec![mutated, sentinel]);
    builder.finish_items(vec![theorem])
}

#[derive(Clone, Copy, Debug)]
enum CompactLabelMutation {
    MissingIdentifier,
    WrongIdentifierKind,
    MissingColon,
    WrongColon,
    RecoveredIdentifier,
    RecoveredColon,
    AdditionalProposition,
}

fn malformed_compact_label_ast(source_id: SourceId, mutation: CompactLabelMutation) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let identifier = match mutation {
        CompactLabelMutation::MissingIdentifier => None,
        CompactLabelMutation::WrongIdentifierKind => {
            Some(builder.token(SurfaceTokenKind::ReservedWord, "MutLabel"))
        }
        CompactLabelMutation::RecoveredIdentifier => {
            Some(builder.recovered_token(SurfaceTokenKind::Identifier, "MutLabel"))
        }
        _ => Some(builder.token(SurfaceTokenKind::Identifier, "MutLabel")),
    };
    let colon = match mutation {
        CompactLabelMutation::MissingColon => None,
        CompactLabelMutation::WrongColon => {
            Some(builder.token(SurfaceTokenKind::ReservedSymbol, ";"))
        }
        CompactLabelMutation::RecoveredColon => {
            Some(builder.recovered_token(SurfaceTokenKind::ReservedSymbol, ":"))
        }
        _ => Some(builder.token(SurfaceTokenKind::ReservedSymbol, ":")),
    };
    let formula = builder.formula();
    let mut proposition_children = Vec::new();
    if let Some(identifier) = identifier {
        proposition_children.push(identifier);
    }
    if let Some(colon) = colon {
        proposition_children.push(colon);
    }
    proposition_children.push(formula);
    let proposition = builder.node(SurfaceNodeKind::Proposition, proposition_children);
    let reference = builder.reference("MutRef", false, false);
    let justification = builder.justification(
        ("by", SurfaceTokenKind::ReservedWord),
        vec![reference],
        false,
    );
    let mutated = if matches!(mutation, CompactLabelMutation::AdditionalProposition) {
        let additional = builder.proposition(Some("Other"), Some(":"), false);
        let semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
        builder.node(
            SurfaceNodeKind::CompactStatement,
            vec![proposition, additional, justification, semicolon],
        )
    } else {
        builder.compact(proposition, Some(justification))
    };
    finish_statement_mutation(builder, mutated)
}

#[derive(Clone, Copy, Debug)]
enum ReferenceMutation {
    MissingIdentifier,
    WrongIdentifierKind,
    AdditionalChild,
    RecoveredIdentifier,
}

fn malformed_reference_ast(source_id: SourceId, mutation: ReferenceMutation) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let proposition = builder.proposition(Some("MutLabel"), Some(":"), false);
    let reference = match mutation {
        ReferenceMutation::MissingIdentifier => {
            builder.node(SurfaceNodeKind::Reference, Vec::new())
        }
        ReferenceMutation::WrongIdentifierKind => {
            let child = builder.token(SurfaceTokenKind::ReservedWord, "MutRef");
            builder.node(SurfaceNodeKind::Reference, vec![child])
        }
        ReferenceMutation::AdditionalChild => builder.reference("MutRef", true, false),
        ReferenceMutation::RecoveredIdentifier => builder.reference("MutRef", false, true),
    };
    let justification = builder.justification(
        ("by", SurfaceTokenKind::ReservedWord),
        vec![reference],
        false,
    );
    let mutated = builder.compact(proposition, Some(justification));
    finish_statement_mutation(builder, mutated)
}

#[derive(Clone, Copy, Debug)]
enum JustificationMutation {
    WrongFirstToken,
    RecoveredFirstToken,
    AdditionalReferenceList,
    ComputationInstead,
    WrappedJustification,
    WrappedReferenceList,
    RelocatedIntoProposition,
    ProofRelocatedIntoProposition,
    ConclusionLabel,
}

fn malformed_justification_edge_ast(
    source_id: SourceId,
    mutation: JustificationMutation,
) -> SurfaceAst {
    let mut builder = CollectorAstBuilder::new(source_id);
    let reference = builder.reference("MutRef", false, false);
    let justification = match mutation {
        JustificationMutation::WrongFirstToken => builder.justification(
            ("from", SurfaceTokenKind::ReservedWord),
            vec![reference],
            false,
        ),
        JustificationMutation::RecoveredFirstToken => {
            let by = builder.recovered_token(SurfaceTokenKind::ReservedWord, "by");
            let list = builder.node(SurfaceNodeKind::ReferenceList, vec![reference]);
            builder.node(SurfaceNodeKind::JustificationClause, vec![by, list])
        }
        JustificationMutation::AdditionalReferenceList => builder.justification(
            ("by", SurfaceTokenKind::ReservedWord),
            vec![reference],
            true,
        ),
        JustificationMutation::ComputationInstead => {
            let by = builder.token(SurfaceTokenKind::ReservedWord, "by");
            let list = builder.node(SurfaceNodeKind::ReferenceList, vec![reference]);
            builder.node(SurfaceNodeKind::ComputationJustification, vec![by, list])
        }
        JustificationMutation::WrappedReferenceList => {
            let by = builder.token(SurfaceTokenKind::ReservedWord, "by");
            let list = builder.node(SurfaceNodeKind::ReferenceList, vec![reference]);
            let wrapper = builder.node(SurfaceNodeKind::VisibleItem, vec![list]);
            builder.node(SurfaceNodeKind::JustificationClause, vec![by, wrapper])
        }
        _ => builder.justification(
            ("by", SurfaceTokenKind::ReservedWord),
            vec![reference],
            false,
        ),
    };

    let mutated = match mutation {
        JustificationMutation::WrappedJustification => {
            let proposition = builder.proposition(Some("MutLabel"), Some(":"), false);
            let wrapper = builder.node(SurfaceNodeKind::VisibleItem, vec![justification]);
            let semicolon = builder.token(SurfaceTokenKind::ReservedSymbol, ";");
            builder.node(
                SurfaceNodeKind::CompactStatement,
                vec![proposition, wrapper, semicolon],
            )
        }
        JustificationMutation::RelocatedIntoProposition => {
            let label = builder.token(SurfaceTokenKind::Identifier, "MutLabel");
            let colon = builder.token(SurfaceTokenKind::ReservedSymbol, ":");
            let proposition = builder.node(
                SurfaceNodeKind::Proposition,
                vec![label, colon, justification],
            );
            builder.compact(proposition, None)
        }
        JustificationMutation::ProofRelocatedIntoProposition => {
            let hidden = builder.valid_statement("Hidden", Some("Hidden"), false);
            let hidden_proof = builder.proof(vec![hidden], ("proof", false), ("end", false));
            let label = builder.token(SurfaceTokenKind::Identifier, "MutLabel");
            let colon = builder.token(SurfaceTokenKind::ReservedSymbol, ":");
            let proposition = builder.node(
                SurfaceNodeKind::Proposition,
                vec![label, colon, hidden_proof],
            );
            builder.compact(proposition, Some(justification))
        }
        JustificationMutation::ConclusionLabel => {
            let proposition = builder.proposition(Some("MutLabel"), Some(":"), false);
            builder.conclusion(proposition, Some(justification), None)
        }
        _ => {
            let proposition = builder.proposition(Some("MutLabel"), Some(":"), false);
            builder.compact(proposition, Some(justification))
        }
    };
    finish_statement_mutation(builder, mutated)
}

fn current_theorem_projection(
    fixture: &ProjectionFixture,
    spelling: &str,
    start: usize,
    visible_after: usize,
) -> LabelProjection {
    LabelProjection::current_module(
        fixture.data(
            spelling,
            LabelKind::Theorem,
            "theorem",
            start,
            visible_after,
        ),
        visible_after,
    )
    .with_visibility(Visibility::Public)
    .with_export_status(ExportStatus::Exported)
}

fn imported_theorem_projection(
    fixture: &ProjectionFixture,
    spelling: &str,
    start: usize,
) -> LabelProjection {
    LabelProjection::imported(fixture.data(spelling, LabelKind::Theorem, "theorem", start, start))
}

fn proof_step_projection(
    fixture: &ProjectionFixture,
    spelling: &str,
    start: usize,
    visible_after: usize,
    scope: LabelScopePath,
) -> LabelProjection {
    LabelProjection::proof_step(
        fixture.data(
            spelling,
            LabelKind::ProofStep,
            "proof",
            start,
            visible_after,
        ),
        visible_after,
        scope,
    )
}

#[derive(Clone)]
struct ProjectionFixture {
    source_id: SourceId,
    module: ModuleId,
    namespace: NamespacePath,
    contribution: SourceContributionId,
}

impl ProjectionFixture {
    fn new(
        source_id: SourceId,
        module: ModuleId,
        namespace: NamespacePath,
        contribution: SourceContributionId,
    ) -> Self {
        Self {
            source_id,
            module,
            namespace,
            contribution,
        }
    }

    fn data(
        &self,
        spelling: &str,
        kind: LabelKind,
        origin_role: &str,
        start: usize,
        ordinal: usize,
    ) -> LabelProjectionData {
        let range = range(self.source_id, start, start + spelling.len());
        LabelProjectionData {
            origin_path: LabelOriginPath::new(format!(
                "{}::{}::{origin_role}::{spelling}",
                self.module.package().as_str(),
                self.module.path().as_str()
            )),
            module: self.module.clone(),
            namespace: self.namespace.clone(),
            primary_spelling: spelling.to_owned(),
            kind,
            declaration_range: range,
            origin: origin(self.source_id, self.module.clone(), range, ordinal),
            contribution: self.contribution,
        }
    }
}

fn unqualified_ref(
    source_id: SourceId,
    module: ModuleId,
    ordinal: usize,
    start: usize,
    spelling: &str,
    scope: Option<LabelScopePath>,
) -> LabelReferenceCandidate {
    let (site, origin) = reference_site(source_id, module, start, spelling, ordinal);
    LabelReferenceCandidate::unqualified_citation(site, origin, ordinal, scope)
}

fn qualified_ref(
    source_id: SourceId,
    current: ModuleId,
    target: ModuleId,
    namespace: NamespacePath,
    ordinal: usize,
    start: usize,
    spelling: &str,
) -> LabelReferenceCandidate {
    let (site, origin) = reference_site(source_id, current, start, spelling, ordinal);
    LabelReferenceCandidate::qualified_citation(site, origin, ordinal, target, namespace)
}

fn reference_site(
    source_id: SourceId,
    module: ModuleId,
    start: usize,
    spelling: &str,
    ordinal: usize,
) -> (ReferenceSite, SemanticOrigin) {
    let range = range(source_id, start, start + spelling.len());
    let origin = origin(source_id, module, range, ordinal);
    let mut arena = ResolvedArenaBuilder::new();
    let node = arena
        .push(ResolvedNode::new(
            SurfaceNodeKind::Reference,
            Vec::new(),
            origin.clone(),
        ))
        .unwrap();
    (ReferenceSite::new(node, range, spelling), origin)
}

fn origin(
    source_id: SourceId,
    module: ModuleId,
    range: SourceRange,
    ordinal: usize,
) -> SemanticOrigin {
    SemanticOrigin::new(
        source_id,
        module,
        SourceAnchor::Range(range),
        vec![ordinal as u32],
    )
}

fn contribution(
    index: &mut SourceContributionIndex,
    module: ModuleId,
    source_id: SourceId,
    start: usize,
) -> SourceContributionId {
    index.insert(
        module,
        ContributionKind::LocalSource { source_id },
        SourceAnchor::Range(range(source_id, start, start + 1)),
    )
}

fn assert_resolved_label(resolution: &LabelResolutionResult, index: usize, expected_origin: &str) {
    let entry = resolution.table().get(resolution.ids()[index]).unwrap();
    let LabelResolution::Resolved(label) = entry.resolution() else {
        panic!("expected resolved label at index {index}");
    };
    assert_eq!(label.origin().as_str(), expected_origin);
}

fn assert_unresolved_label(
    resolution: &LabelResolutionResult,
    index: usize,
    expected_expectation: LabelExpectation,
    expected_spelling: &str,
) {
    let entry = resolution.table().get(resolution.ids()[index]).unwrap();
    let LabelResolution::Unresolved(unresolved) = entry.resolution() else {
        panic!("expected unresolved label at index {index}");
    };
    assert_eq!(unresolved.expectation(), expected_expectation);
    assert_eq!(unresolved.spelling(), expected_spelling);
}

fn module_id(package: &str, path: &str) -> ModuleId {
    ModuleId::new(PackageId::new(package), ModulePath::new(path))
}

fn source_id() -> SourceId {
    let snapshot_id = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "34".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    let allocator = InMemorySessionIdAllocator::new();
    allocator.next_source_id(snapshot_id).unwrap()
}

fn distinct_source_ids() -> (SourceId, SourceId) {
    let snapshot_id = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "35".repeat(Hash::BYTE_LEN)
    ))
    .unwrap();
    let allocator = InMemorySessionIdAllocator::new();
    (
        allocator.next_source_id(snapshot_id).unwrap(),
        allocator.next_source_id(snapshot_id).unwrap(),
    )
}

const fn range(source_id: SourceId, start: usize, end: usize) -> SourceRange {
    SourceRange {
        source_id,
        start,
        end,
    }
}

#[test]
fn source_public_theorem_label_candidates_project_exact_source_rows() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let alpha = "theorem Alpha: for X being set holds X = X\nproof\n  thus thesis;\nend;\n";
    for (text, expected) in [
        (fixture.to_owned(), vec![("UsePriv1", 102, 110)]),
        (fixture.replacen("private theorem", "public theorem", 1), vec![("PrivT1", 15, 21), ("UsePriv1", 101, 109)]),
        (
            fixture.replace("UsePriv1", "Renamed1"),
            vec![("Renamed1", 102, 110)],
        ),
        (
            fixture.replacen("thus X = X;", "Inner: X = X;\n  thus X = X by Inner;", 1),
            vec![("UsePriv1", 127, 135)],
        ),
        (
            fixture.replace("theorem UsePriv1", "lemma UsePriv1"),
            vec![("UsePriv1", 100, 108)],
        ),
        (
            include_str!(
                "../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz"
            )
            .to_owned(),
            vec![("AxT1", 67, 71), ("OpenT1", 13, 19)],
        ),
        (
            format!("{fixture}\n{alpha}"),
            vec![("Alpha", 200, 205), ("UsePriv1", 102, 110)],
        ),
        (
            format!("{alpha}\n{fixture}"),
            vec![("Alpha", 8, 13), ("UsePriv1", 172, 180)],
        ),
    ] {
        let (ast, module, namespace, env, resolved) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), resolved.clone(), env.clone());
        let rows = source_public_theorem_label_candidates(&ast, &resolved, &env)
            .unwrap()
            .unwrap();
        let expected_rows = expected
            .iter()
            .map(|(label, start_byte, end_byte)| {
                let owner = env
                    .symbols()
                    .iter()
                    .find(|entry| entry.primary_spelling() == *label)
                    .unwrap();
                assert_eq!(owner.visibility(), Visibility::Public);
                assert_eq!(owner.export_status(), ExportStatus::Exported);
                assert_eq!(owner.symbol().module(), &module);
                assert_eq!(owner.namespace(), &namespace);
                assert_ne!(
                    source_range_from_anchor(owner.origin().anchor()).unwrap(),
                    SourceRange { source_id: ast.source_id, start: *start_byte as usize, end: *end_byte as usize }
                );
                mizar_artifact::module_summary::ExportedLabelSummary {
                    origin_id: owner.symbol().fqn().as_str().to_owned(),
                    label: (*label).to_owned(),
                    owner_fully_qualified_name: owner.symbol().fqn().as_str().to_owned(),
                    visibility: "public".to_owned(),
                    source_range: mizar_artifact::module_summary::SourceRangeSummary {
                        start_byte: *start_byte,
                        end_byte: *end_byte,
                    },
                    target_kind: "theorem".to_owned(),
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(rows, expected_rows, "{text}");
        assert_eq!(
            source_public_theorem_label_candidates(&ast, &resolved, &env).unwrap(),
            Some(rows)
        );
        assert_eq!((ast, resolved, env), before);
    }
    let all_private = fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1");
    let (ast, _, _, env, resolved) = parsed_private_theorem_fixture(&all_private);
    assert_eq!(
        source_public_theorem_label_candidates(&ast, &resolved, &env).unwrap(),
        Some(Vec::new())
    );
}

#[test]
fn source_public_theorem_label_candidates_refuse_profiles_after_correspondence_checks() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for text in [
        fixture.replacen("private theorem", "public lemma", 1),
        format!("{fixture}\nreserve Y for set;\n"),
        format!("{fixture}\ntheorem Plain: 0 = 0;\n"),
        format!("{fixture}\ntheorem Direct: 0 = 0 by UsePriv1;\n"),
        format!("{fixture}\nopen theorem OpenDirect: 0 = 0 by UsePriv1;\n"),
        format!("{fixture}\nopen theorem OpenComp: 0 = 0 by computation(steps: 1);\n"),
        format!(
            "{fixture}\n{}",
            include_str!(
                "../../../../tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.miz"
            )
        ),
    ] {
        let (ast, _, _, env, resolved) = parsed_private_theorem_fixture(&text);
        assert!(env.symbols().iter().any(|entry| {
            entry.primary_spelling() == "UsePriv1"
                && entry.visibility() == Visibility::Public
                && entry.export_status() == ExportStatus::Exported
        }));
        assert_eq!(
            source_public_theorem_label_candidates(&ast, &resolved, &env).unwrap(),
            None,
            "{text}"
        );
    }
    let text = format!("{fixture}\ntheorem Plain: 0 = 0;\n");
    let (ast, module, namespace, env, resolved) = parsed_private_theorem_fixture(&text);
    let (foreign_ast, _, _, foreign_env, foreign_arena) =
        parsed_private_theorem_fixture(&text.replace("UsePriv1", "Changed1"));
    assert_eq!(
        source_public_theorem_label_candidates(&foreign_ast, &resolved, &env).unwrap_err(),
        resolved
            .validate_against(&foreign_ast, &module)
            .unwrap_err()
            .to_string()
    );
    assert_eq!(
        source_public_theorem_label_candidates(&ast, &foreign_arena, &env).unwrap_err(),
        foreign_arena
            .validate_against(&ast, &module)
            .unwrap_err()
            .to_string()
    );
    assert_eq!(
        source_public_theorem_label_candidates(&ast, &resolved, &foreign_env).unwrap_err(),
        crate::symbols::validate_source_symbol_env(&resolved, &foreign_env).unwrap_err()
    );
    let mut mutated_ast = ast.clone();
    mutated_ast.source_id = distinct_source_ids().1;
    assert_ne!(mutated_ast.source_id, ast.source_id);
    assert_eq!(
        source_public_theorem_label_candidates(&mutated_ast, &resolved, &env).unwrap_err(),
        resolved
            .validate_against(&mutated_ast, &module)
            .unwrap_err()
            .to_string()
    );
    let foreign_module_arena =
        SurfaceResolvedArena::lower(&ast, &module_id("pkg", "other")).unwrap();
    assert_eq!(
        source_public_theorem_label_candidates(&ast, &foreign_module_arena, &env).unwrap_err(),
        crate::symbols::validate_source_symbol_env(&foreign_module_arena, &env).unwrap_err()
    );
    let shells = crate::declarations::DeclarationShellCollector::new(&ast, &module).collect();
    let mutated_env = crate::symbols::SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new(format!("{}.other", namespace.as_str())),
    )
    .collect(&module)
    .into_env();
    assert_eq!(
        source_public_theorem_label_candidates(&ast, &resolved, &mutated_env).unwrap_err(),
        crate::symbols::validate_source_symbol_env(&resolved, &mutated_env).unwrap_err()
    );
}

#[test]
fn source_public_theorem_formula_candidates_associate_original_written_nodes() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for (text, expected) in [
        (fixture.to_owned(), vec![("UsePriv1", 112, 139)]),
        (fixture.replacen("private theorem", "public theorem", 1), vec![("PrivT1", 23, 50), ("UsePriv1", 111, 138)]),
        (
            fixture.replace("theorem UsePriv1", "lemma UsePriv1"),
            vec![("UsePriv1", 110, 137)],
        ),
        (
            fixture.replacen(
                "thus X = X by PrivT1;",
                "Inner: X = X;\n  thus X = X by Inner;",
                1,
            ),
            vec![("UsePriv1", 112, 139)],
        ),
        (
            include_str!(
                "../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz"
            )
            .to_owned(),
            vec![("OpenT1", 21, 48), ("AxT1", 73, 100)],
        ),
    ] {
        let (ast, _, _, env, resolved) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), resolved.clone(), env.clone());
        let mut expected_formulas = BTreeMap::new();
        for (label, start, end) in expected {
            let owner = env.symbols().iter().find(|entry| entry.primary_spelling() == label).unwrap();
            assert_eq!(owner.visibility(), Visibility::Public);
            assert_eq!(owner.export_status(), ExportStatus::Exported);
            let expected_range = range(ast.source_id, start, end);
            let nodes = ast.node_views().filter(|node| {
                node.as_formula_expression().is_some() && node.range() == expected_range
            }).collect::<Vec<_>>();
            let [formula] = nodes.as_slice() else { panic!("unique written formula for {label}") };
            assert_eq!(&text[start..end], "for X being set holds X = X");
            let item = ast.node_views().find(|item| {
                matches!(item.kind(), SurfaceNodeKind::TheoremItem | SurfaceNodeKind::LemmaItem)
                    && source_range_from_anchor(owner.origin().anchor()) == Some(item.range())
            }).unwrap();
            assert!(item.child_views().any(|child| child.id() == formula.id()));
            assert!(expected_formulas.insert(owner.symbol().clone(), formula.id()).is_none());
        }
        let candidates = source_public_theorem_formula_candidates(&ast, &resolved, &env).unwrap();
        assert_eq!(candidates, Some(expected_formulas));
        assert_eq!(source_public_theorem_formula_candidates(&ast, &resolved, &env).unwrap(), candidates);
        assert_eq!((ast, resolved, env), before);
    }
    let all_private = fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1");
    let (ast, _, _, env, resolved) = parsed_private_theorem_fixture(&all_private);
    assert_eq!(
        source_public_theorem_formula_candidates(&ast, &resolved, &env).unwrap(),
        Some(BTreeMap::new())
    );
}

#[test]
fn source_public_theorem_formula_candidates_refuse_malformed_written_nodes_after_base_admission() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let unsupported = format!("{fixture}\ntheorem Plain: 0 = 0;\n");
    let (unsupported_ast, module, _, unsupported_env, unsupported_arena) =
        parsed_private_theorem_fixture(&unsupported);
    assert_eq!(
        source_public_theorem_formula_candidates(
            &unsupported_ast,
            &unsupported_arena,
            &unsupported_env
        )
        .unwrap(),
        None
    );
    let (foreign_ast, _, _, foreign_env, _) =
        parsed_private_theorem_fixture(&unsupported.replace("UsePriv1", "Changed1"));
    assert_eq!(
        source_public_theorem_formula_candidates(
            &foreign_ast,
            &unsupported_arena,
            &unsupported_env
        )
        .unwrap_err(),
        unsupported_arena
            .validate_against(&foreign_ast, &module)
            .unwrap_err()
            .to_string()
    );
    assert_eq!(
        source_public_theorem_formula_candidates(
            &unsupported_ast,
            &unsupported_arena,
            &foreign_env
        )
        .unwrap_err(),
        crate::symbols::validate_source_symbol_env(&unsupported_arena, &foreign_env).unwrap_err()
    );
    let (ast, module, namespace, _, _) = parsed_private_theorem_fixture(fixture);
    let owner = exact_proof_label_item_list(&ast)
        .unwrap()
        .child_views()
        .find(|item| {
            exact_theorem_owner(*item, true, false)
                .is_some_and(|owner| owner.spelling == "UsePriv1")
        })
        .unwrap();
    let children = owner.child_views().collect::<Vec<_>>();
    let formula = children[3];
    assert_eq!(formula.range(), range(ast.source_id, 112, 139));
    let descendant = formula
        .child_views()
        .find(|node| node.as_token().is_none())
        .unwrap();
    for mutation in [
        "kind",
        "missing",
        "multiple",
        "misplaced",
        "colon_overlap",
        "proof_overlap",
        "empty",
        "foreign_formula",
        "child_escape",
        "foreign_child",
        "proof_body",
        "justification",
        "computation",
    ] {
        // Replay structured parser output; this mutation is not source-text authentication.
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut mapped = BTreeMap::new();
        for node in ast.node_views() {
            let mut kind = node.kind().clone();
            let mut node_range = node.range();
            let mut mapped_children = node
                .children()
                .iter()
                .map(|child| mapped[child])
                .collect::<Vec<_>>();
            if node.id() == formula.id() {
                match mutation {
                    "kind" => kind = SurfaceNodeKind::Proposition,
                    "colon_overlap" => node_range.start = children[2].range().end - 1,
                    "proof_overlap" => node_range.end = children[4].range().start + 1,
                    "empty" => node_range.end = node_range.start,
                    "foreign_formula" => node_range.source_id = distinct_source_ids().1,
                    _ => {}
                }
            }
            if node.id() == descendant.id() {
                match mutation {
                    "child_escape" => node_range.end = formula.range().end + 1,
                    "foreign_child" => node_range.source_id = distinct_source_ids().1,
                    "proof_body" => kind = SurfaceNodeKind::ProofBlock,
                    "justification" => kind = SurfaceNodeKind::JustificationClause,
                    "computation" => kind = SurfaceNodeKind::ComputationJustification,
                    _ => {}
                }
            }
            if node.id() == owner.id() {
                match mutation {
                    "missing" => {
                        mapped_children.remove(3);
                    }
                    "multiple" => {
                        let extra =
                            builder.add_node(formula.kind().clone(), formula.range(), Vec::new());
                        mapped_children.insert(4, extra);
                    }
                    "misplaced" => mapped_children.swap(3, 4),
                    _ => {}
                }
            }
            let id = match &kind {
                SurfaceNodeKind::Token(token) => {
                    builder.add_token(token.kind, token.text.clone(), node_range)
                }
                _ => builder.add_node(kind, node_range, mapped_children),
            };
            mapped.insert(node.id(), id);
        }
        let rebuilt = builder.finish(Some(mapped[&ast.root().unwrap()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&rebuilt, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&rebuilt, &shells, namespace.clone())
                .collect(&module);
        assert!(
            collected.diagnostics().is_empty(),
            "{mutation}: {:?}",
            collected.diagnostics()
        );
        let env = collected.into_env();
        let arena = SurfaceResolvedArena::lower(&rebuilt, &module).unwrap();
        let before = (rebuilt.clone(), arena.clone(), env.clone());
        assert!(
            source_public_theorem_label_candidates(&rebuilt, &arena, &env)
                .unwrap()
                .is_some(),
            "{mutation}: inherited admission"
        );
        assert_eq!(
            source_public_theorem_formula_candidates(&rebuilt, &arena, &env).unwrap(),
            None,
            "{mutation}"
        );
        assert_eq!((rebuilt, arena, env), before);
    }
}

#[test]
fn repeated_local_citations_keep_each_site_and_proof_owner() {
    let text = "theorem TwiceLocal: 2 = 2
proof
  Anchor: 2 = 2;
  Echo: 2 = 2 by Anchor;
  thus 2 = 2 by Anchor, Echo;
end;

theorem ApartLocal: 3 = 3
proof
  Anchor: 3 = 3;
  thus 3 = 3 by Anchor;
end;
";
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(text);
    let result = source_theorem_label_reference_candidates(&ast, &arena, &env)
        .unwrap()
        .unwrap();
    assert!(result.diagnostics().is_empty());
    assert_eq!(result.index().len(), 5);
    assert_eq!(result.ids().len(), 4);
    for (id, (name, start, declaration)) in result.ids().iter().zip([
        ("Anchor", 66, 34),
        ("Anchor", 90, 34),
        ("Echo", 98, 51),
        ("Anchor", 175, 144),
    ]) {
        let entry = result.table().get(*id).unwrap();
        let site = range(ast.source_id, start, start + name.len());
        assert_eq!(entry.site().range(), site);
        assert_eq!(entry.site().spelling(), name);
        assert_eq!(entry.origin().anchor(), &SourceAnchor::Range(site));
        let LabelResolution::Resolved(target) = entry.resolution() else {
            panic!("expected a local citation at {start}");
        };
        assert_eq!(target.range(), site);
        assert_eq!(target.kind(), LabelKind::ProofStep);
        let label = result.index().get(target.origin()).unwrap();
        assert_eq!(label.origin().module_id(), &module);
        assert_eq!(
            label.origin().anchor(),
            &SourceAnchor::Range(range(ast.source_id, declaration, declaration + name.len()))
        );
    }
}

#[test]
fn source_theorem_label_reference_candidates_preserve_original_batch() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for (text, expected) in [
        (fixture.to_owned(), vec![(178, 184, "PrivT1")]),
        (
            fixture.replace("theorem UsePriv1", "lemma UsePriv1"),
            vec![(176, 182, "PrivT1")],
        ),
        (
            fixture.replace("thus X = X by PrivT1;", "Inner: X = X by PrivT1;\n  thus X = X by Inner, PrivT1, Missing;"),
            vec![(180, 186, "PrivT1"), (204, 209, "Inner"), (211, 217, "PrivT1"), (219, 226, "Missing")],
        ),
        (
            fixture.replacen("thus X = X;", "Inner: X = X\n  proof\n    thus X = X;\n  end;\n  thus X = X by Inner;", 1),
            vec![(136, 141, "Inner"), (233, 239, "PrivT1")],
        ),
        (fixture.replace(" by PrivT1", ""), vec![]),
        (
            include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(),
            vec![],
        ),
    ] {
        let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        let contribution = env.contributions().by_source(ast.source_id)[0].id();
        let collection = ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contribution, &arena)
            .unwrap().collect_with_theorem_owners(&env).unwrap();
        let result = source_theorem_label_reference_candidates(&ast, &arena, &env).unwrap().unwrap();
        assert_eq!(result.ids().len(), expected.len());
        for (id, (start, end, spelling)) in result.ids().iter().zip(expected) {
            assert_eq!(&text[start..end], spelling);
            let reference = ast.node_views().find(|node| {
                matches!(node.kind(), SurfaceNodeKind::Reference)
                    && node.range() == range(ast.source_id, start, end)
            }).unwrap();
            let entry = result.table().get(*id).unwrap();
            assert_eq!(entry.site(), &ReferenceSite::new(arena.resolved_node_for(reference.id()).unwrap(), reference.range(), spelling));
            let original = collection.references().iter().find(|candidate| candidate.site() == entry.site()).unwrap();
            assert_eq!(entry.origin(), original.origin());
            if spelling == "Missing" {
                assert!(matches!(entry.resolution(), LabelResolution::Unresolved(_)));
                assert!(result.has_unresolved());
            } else {
                let projection = collection.projections().iter().find(|projection| projection.primary_spelling() == spelling).unwrap();
                if spelling == "PrivT1" {
                    let owner = env.symbols().iter().find(|owner| owner.primary_spelling() == spelling).unwrap();
                    assert_eq!(projection.origin_path().as_str(), owner.symbol().fqn().as_str());
                    assert_eq!(projection.declaration_range(), range(ast.source_id, 16, 22));
                    assert_eq!(projection.origin(), owner.origin());
                    assert_eq!(projection.visibility(), Visibility::Private);
                } else {
                    assert_eq!(projection.kind(), LabelKind::ProofStep);
                    assert!(matches!(projection.declaration_range().start, 76 | 164));
                    assert_eq!(&text[projection.declaration_range().start..projection.declaration_range().end], "Inner");
                }
                assert_eq!(entry.resolution(), &LabelResolution::Resolved(LabelRef::new(projection.origin_path().clone(), projection.kind(), reference.range())));
            }
        }
        assert_eq!(result, LabelResolver::new(collection.projections()).resolve(&module, &namespace, collection.references()));
        assert_eq!(source_theorem_label_reference_candidates(&ast, &arena, &env).unwrap(), Some(result));
        assert_eq!((ast, arena, env), before);
    }
}

#[test]
fn source_theorem_label_reference_candidates_refuse_incomplete_coverage() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for text in [
        fixture.replace("by PrivT1;", "by PrivT1, main.PrivT1;"),
        fixture.replace("by PrivT1;", "by PrivT1, PrivT1[X];"),
        fixture.replace("by PrivT1;", "by PrivT1, main.{PrivT1};"),
        fixture.replacen("thus X = X;", "assume X = X;\n  thus X = X;", 1),
        fixture.replacen("let X be set;", "let X be set such that A1: X = X;", 1),
    ] {
        let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(&text);
        assert!(
            source_public_theorem_label_candidates(&ast, &arena, &env)
                .unwrap()
                .is_some()
        );
        let collection = ProofLabelSourceCollector::new(
            &ast,
            &module,
            namespace,
            env.contributions().by_source(ast.source_id)[0].id(),
            &arena,
        )
        .unwrap()
        .collect_with_theorem_owners(&env)
        .unwrap();
        assert!(
            !collection.references().is_empty(),
            "supported citation retained: {text}"
        );
        assert_eq!(
            source_theorem_label_reference_candidates(&ast, &arena, &env).unwrap(),
            None,
            "{text}"
        );
    }
    let unsupported = format!("{fixture}\ntheorem Plain: 0 = 0;\n");
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&unsupported);
    assert_eq!(
        source_theorem_label_reference_candidates(&ast, &arena, &env).unwrap(),
        None
    );
    let (foreign_ast, _, _, foreign_env, _) =
        parsed_private_theorem_fixture(&unsupported.replace("UsePriv1", "Changed1"));
    assert_eq!(
        source_theorem_label_reference_candidates(&foreign_ast, &arena, &env).unwrap_err(),
        arena
            .validate_against(&foreign_ast, &module)
            .unwrap_err()
            .to_string()
    );
    assert_eq!(
        source_theorem_label_reference_candidates(&ast, &arena, &foreign_env).unwrap_err(),
        crate::symbols::validate_source_symbol_env(&arena, &foreign_env).unwrap_err()
    );

    let (ast, module, namespace, _, _) = parsed_private_theorem_fixture(fixture);
    let reference = ast
        .node_views()
        .find(|node| matches!(node.kind(), SurfaceNodeKind::Reference))
        .unwrap();
    let list = ast
        .node_views()
        .find(|node| matches!(node.kind(), SurfaceNodeKind::ReferenceList))
        .unwrap();
    let owner = exact_proof_label_item_list(&ast)
        .unwrap()
        .child_views()
        .find(|item| {
            exact_theorem_owner(*item, true, false)
                .is_some_and(|owner| owner.spelling == "UsePriv1")
        })
        .unwrap();
    assert_eq!(owner.range().source_id, ast.source_id);
    let foreign_source_id = distinct_source_ids().1;
    assert_ne!(foreign_source_id, ast.source_id);
    for mutation in [
        "range",
        "child_range",
        "duplicate",
        "orphan",
        "hidden",
        "parent_original_source",
        "parent_foreign_source",
    ] {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut mapped = BTreeMap::new();
        for node in ast.node_views() {
            let mut kind = node.kind().clone();
            let mut node_range = node.range();
            let mut children = node
                .children()
                .iter()
                .map(|child| mapped[child])
                .collect::<Vec<_>>();
            if node.id() == owner.id()
                && matches!(mutation, "parent_original_source" | "parent_foreign_source")
            {
                node_range.source_id = if mutation == "parent_foreign_source" {
                    foreign_source_id
                } else {
                    ast.source_id
                };
            }
            if node.id() == reference.id() && mutation == "range" {
                node_range.start -= 1;
            }
            if reference.children().contains(&node.id()) && mutation == "child_range" {
                node_range.end += 1;
            }
            if node.id() == list.id() && mutation == "duplicate" {
                let identifier = exact_simple_reference_identifier(reference).unwrap();
                let token = identifier.as_token().unwrap();
                let cloned = builder.add_token(token.kind, token.text.clone(), identifier.range());
                children.push(builder.add_node(
                    reference.kind().clone(),
                    reference.range(),
                    vec![cloned],
                ));
            }
            if node.id() == list.id() && mutation == "hidden" {
                // A retained citation under a skipped list wrapper is not an empty batch.
                kind = SurfaceNodeKind::FormulaExpression;
            }
            let id = match &kind {
                SurfaceNodeKind::Token(token) => {
                    builder.add_token(token.kind, token.text.clone(), node_range)
                }
                _ => builder.add_node(kind, node_range, children),
            };
            mapped.insert(node.id(), id);
        }
        if mutation == "orphan" {
            builder.add_node(SurfaceNodeKind::ReferenceList, list.range(), Vec::new());
        }
        let rebuilt = builder.finish(Some(mapped[&ast.root().unwrap()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&rebuilt, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&rebuilt, &shells, namespace.clone())
                .collect(&module);
        assert!(collected.diagnostics().is_empty(), "{mutation}");
        let env = collected.into_env();
        let arena = SurfaceResolvedArena::lower(&rebuilt, &module).unwrap();
        let before = (rebuilt.clone(), arena.clone(), env.clone());
        assert!(
            source_public_theorem_label_candidates(&rebuilt, &arena, &env)
                .unwrap()
                .is_some(),
            "{mutation}: inherited admission"
        );
        let collection = ProofLabelSourceCollector::new(
            &rebuilt,
            &module,
            namespace.clone(),
            env.contributions().by_source(rebuilt.source_id)[0].id(),
            &arena,
        )
        .unwrap()
        .collect_with_theorem_owners(&env)
        .unwrap();
        assert_eq!(
            collection.projections().len(),
            2,
            "{mutation}: genuine owners"
        );
        assert_eq!(
            collection.references().len(),
            match mutation {
                "duplicate" => 2,
                "hidden" => 0,
                _ => 1,
            },
            "{mutation}: actual collector"
        );
        let result = source_theorem_label_reference_candidates(&rebuilt, &arena, &env).unwrap();
        if mutation == "parent_original_source" {
            assert!(
                result.is_some(),
                "original same-source parent remains admitted"
            );
        } else {
            assert_eq!(result, None, "{mutation}");
        }
        assert_eq!((rebuilt, arena, env), before);
    }
}
#[test]
fn source_theorem_builtin_type_reference_candidates_preserve_original_batch() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for (text, expected) in [
        (fixture.to_owned(), vec![(36, 39, "set"), (69, 72, "set"), (124, 127, "set"), (157, 160, "set")]),
        (fixture.replace("private ", ""), vec![(28, 31, "set"), (61, 64, "set"), (116, 119, "set"), (149, 152, "set")]),
        (include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_lemma_reference_001.miz").to_owned(), vec![(24, 27, "set"), (57, 60, "set"), (111, 114, "set"), (144, 147, "set")]),
        (include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(), vec![(33, 36, "set"), (85, 88, "set")]),
        (fixture.replace("set", "object"), vec![(36, 42, "object"), (72, 78, "object"), (130, 136, "object"), (166, 172, "object")]),
        (fixture.replacen("set", "object", 1), vec![(36, 42, "object"), (72, 75, "set"), (127, 130, "set"), (160, 163, "set")]),
        ("theorem Plain: 0 = 0\nproof\n  thus 0 = 0;\nend;\n".to_owned(), vec![]),
    ] {
        let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        let result = crate::names::source_theorem_builtin_type_reference_candidates(&ast, &arena, &env).unwrap().unwrap();
        assert_eq!(result.ids().len(), expected.len());
        assert_eq!(result.table().len(), expected.len());
        assert!(!result.has_unresolved());
        assert_eq!(ast.node_views().filter(|node| matches!(node.kind(), SurfaceNodeKind::TypeHead)).count(), expected.len());
        let mut candidates = Vec::new();
        for (index, (id, (start, end, spelling))) in result.ids().iter().zip(expected).enumerate() {
            assert_eq!(id.index(), index);
            assert_eq!(&text[start..end], spelling);
            let head = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::TypeHead) && node.range() == range(ast.source_id, start, end)).unwrap();
            let mapped = arena.resolved_node_for(head.id()).unwrap();
            let entry = result.table().get(*id).unwrap();
            assert_eq!(entry.site(), &ReferenceSite::new(mapped, head.range(), spelling));
            assert_eq!(entry.origin(), arena.arena().node(mapped).unwrap().origin());
            let builtin = match spelling {
                "set" => "[\"2026\",\"e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335\",\"core\",\"set\"]\n",
                "object" => "[\"2026\",\"e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335\",\"core\",\"object\"]\n",
                _ => unreachable!(),
            };
            assert_eq!(entry.resolution(), &crate::resolved_ast::NameResolution::ResolvedBuiltin(crate::resolved_ast::BuiltinRef::new(crate::resolved_ast::BuiltinId::new(builtin), range(ast.source_id, start, end), spelling)));
            candidates.push(crate::names::NameReferenceCandidate::unqualified(entry.site().clone(), entry.origin().clone(), start));
        }
        let builtins = [
            crate::names::BuiltinNameProjection::new(crate::resolved_ast::BuiltinId::new("[\"2026\",\"e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335\",\"core\",\"set\"]\n"), "set"),
            crate::names::BuiltinNameProjection::new(crate::resolved_ast::BuiltinId::new("[\"2026\",\"e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335\",\"core\",\"object\"]\n"), "object"),
        ];
        assert_eq!(result, crate::names::SymbolNameResolver::new(&[], &builtins).resolve(&module, &namespace, &candidates));
        assert_eq!(crate::names::source_theorem_builtin_type_reference_candidates(&ast, &arena, &env).unwrap(), Some(result));
        assert_eq!((ast, arena, env), before);
    }
}

#[test]
fn source_theorem_builtin_type_reference_candidates_refuse_incomplete_coverage() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let unsupported = fixture.replace("by PrivT1;", "by PrivT1, main.PrivT1;");
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&unsupported);
    assert_eq!(
        source_theorem_label_reference_candidates(&ast, &arena, &env).unwrap(),
        None
    );
    assert_eq!(
        crate::names::source_theorem_builtin_type_reference_candidates(&ast, &arena, &env).unwrap(),
        None
    );
    let (foreign_ast, _, _, foreign_env, _) =
        parsed_private_theorem_fixture(&unsupported.replace("UsePriv1", "Changed1"));
    assert_eq!(
        crate::names::source_theorem_builtin_type_reference_candidates(&foreign_ast, &arena, &env)
            .unwrap_err(),
        arena
            .validate_against(&foreign_ast, &module)
            .unwrap_err()
            .to_string()
    );
    assert_eq!(
        crate::names::source_theorem_builtin_type_reference_candidates(&ast, &arena, &foreign_env)
            .unwrap_err(),
        crate::symbols::validate_source_symbol_env(&arena, &foreign_env).unwrap_err()
    );

    let (ast, module, namespace, _, _) = parsed_private_theorem_fixture(fixture);
    let expression = ast
        .node_views()
        .find(|node| matches!(node.kind(), SurfaceNodeKind::TypeExpression))
        .unwrap();
    assert_eq!(expression.range(), range(ast.source_id, 36, 39));
    let head = expression.child_views().next().unwrap();
    let token = head.child_views().next().unwrap();
    for mutation in [
        "attribute",
        "extra_token",
        "missing_head",
        "missing_token",
        "non_token",
        "named",
        "token_kind",
        "token_text",
        "expression_range",
        "head_range",
        "token_range",
        "empty",
        "uncovered",
        "orphan",
        "foreign_range",
    ] {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut mapped = BTreeMap::new();
        for node in ast.node_views() {
            let mut kind = node.kind().clone();
            let mut node_range = node.range();
            let mut children = node
                .children()
                .iter()
                .map(|child| mapped[child])
                .collect::<Vec<_>>();
            if node.id() == token.id() {
                if mutation == "token_kind" {
                    kind = SurfaceNodeKind::Token(mizar_syntax::SurfaceToken {
                        kind: SurfaceTokenKind::Identifier,
                        text: "set".into(),
                    });
                }
                if mutation == "token_text" {
                    kind = SurfaceNodeKind::Token(mizar_syntax::SurfaceToken {
                        kind: SurfaceTokenKind::ReservedWord,
                        text: "Set".into(),
                    });
                }
                if mutation == "token_range" {
                    node_range.end -= 1;
                }
                if mutation == "foreign_range" {
                    node_range.source_id = distinct_source_ids().1;
                }
            }
            if node.id() == head.id() {
                match mutation {
                    "extra_token" => {
                        let original = token.as_token().unwrap();
                        children.push(builder.add_token(
                            original.kind,
                            original.text.clone(),
                            token.range(),
                        ));
                    }
                    "missing_head" => kind = SurfaceNodeKind::FormulaExpression,
                    "missing_token" => children.clear(),
                    "non_token" | "named" => {
                        children = vec![builder.add_node(
                            if mutation == "named" {
                                SurfaceNodeKind::QualifiedSymbol
                            } else {
                                SurfaceNodeKind::FormulaExpression
                            },
                            token.range(),
                            children,
                        )];
                    }
                    "head_range" => node_range.start -= 1,
                    _ => {}
                }
            }
            if node.id() == expression.id() {
                match mutation {
                    "attribute" => {
                        let original = token.as_token().unwrap();
                        let cloned =
                            builder.add_token(original.kind, original.text.clone(), token.range());
                        children.insert(
                            0,
                            builder.add_node(
                                SurfaceNodeKind::AttributeChain,
                                token.range(),
                                vec![cloned],
                            ),
                        );
                    }
                    "expression_range" => node_range.start -= 1,
                    "uncovered" => kind = SurfaceNodeKind::FormulaExpression,
                    _ => {}
                }
            }
            if mutation == "empty" && [expression.id(), head.id(), token.id()].contains(&node.id())
            {
                node_range.end = node_range.start;
            }
            let id = match &kind {
                SurfaceNodeKind::Token(token) => {
                    builder.add_token(token.kind, token.text.clone(), node_range)
                }
                _ => builder.add_node(kind, node_range, children),
            };
            mapped.insert(node.id(), id);
        }
        if mutation == "orphan" {
            let original = token.as_token().unwrap();
            let cloned = builder.add_token(original.kind, original.text.clone(), token.range());
            builder.add_node(head.kind().clone(), head.range(), vec![cloned]);
        }
        let rebuilt = builder.finish(Some(mapped[&ast.root().unwrap()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&rebuilt, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&rebuilt, &shells, namespace.clone())
                .collect(&module);
        assert!(collected.diagnostics().is_empty(), "{mutation}");
        let env = collected.into_env();
        let arena = SurfaceResolvedArena::lower(&rebuilt, &module).unwrap();
        let before = (rebuilt.clone(), arena.clone(), env.clone());
        assert!(
            source_theorem_label_reference_candidates(&rebuilt, &arena, &env)
                .unwrap()
                .is_some(),
            "{mutation}: inherited admission"
        );
        assert!(
            rebuilt
                .node_views()
                .any(|node| matches!(node.kind(), SurfaceNodeKind::TypeHead)
                    && node.range() == range(ast.source_id, 69, 72)),
            "{mutation}: supported head retained"
        );
        let result =
            crate::names::source_theorem_builtin_type_reference_candidates(&rebuilt, &arena, &env);
        match mutation {
            "missing_token" | "head_range" | "orphan" => assert_eq!(
                result.unwrap_err(),
                format!("{:?}", crate::names::SourceVariableScopeError::InvalidShape),
                "{mutation}"
            ),
            "foreign_range" => assert_eq!(
                result.unwrap_err(),
                format!(
                    "{:?}",
                    crate::names::SourceVariableScopeError::SourceMismatch
                ),
                "{mutation}"
            ),
            _ => assert_eq!(result.unwrap(), None, "{mutation}"),
        }
        assert_eq!((rebuilt, arena, env), before);
    }
}
#[test]
fn source_theorem_resolved_ast_preserves_complete_semantic_snapshot() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for (text, types, citations) in [
        (fixture.to_owned(), vec![(36,39,"set"),(69,72,"set"),(124,127,"set"),(157,160,"set")], vec![(178,184,"PrivT1")]),
        (fixture.replace("private ", ""), vec![(28,31,"set"),(61,64,"set"),(116,119,"set"),(149,152,"set")], vec![(170,176,"PrivT1")]),
        (include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_lemma_reference_001.miz").to_owned(), vec![(24,27,"set"),(57,60,"set"),(111,114,"set"),(144,147,"set")], vec![(165,169,"Lem1")]),
        (include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(), vec![(33,36,"set"),(85,88,"set")], vec![]),
        (fixture.replace("set", "object"), vec![(36,42,"object"),(72,78,"object"),(130,136,"object"),(166,172,"object")], vec![(190,196,"PrivT1")]),
        (fixture.replacen("set", "object", 1), vec![(36,42,"object"),(72,75,"set"),(127,130,"set"),(160,163,"set")], vec![(181,187,"PrivT1")]),
        ("theorem Plain: 0 = 0\nproof\n  thus 0 = 0;\nend;\n".to_owned(), vec![], vec![]),
        (fixture.replace("by PrivT1", "by Missing"), vec![(36,39,"set"),(69,72,"set"),(124,127,"set"),(157,160,"set")], vec![(178,185,"Missing")]),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        let result = crate::resolved_ast::source_theorem_resolved_ast(&ast, &arena, &env).unwrap().unwrap();
        assert_eq!(result.source_id(), ast.source_id);
        assert_eq!(result.module_id(), &module);
        assert_eq!(result.nodes().root(), arena.arena().root());
        assert_eq!(result.nodes().len(), ast.nodes().len());
        assert_eq!(result.imports(), &crate::resolved_ast::ResolvedImports::new());
        let mut expected_names = crate::resolved_ast::NameRefTable::new();
        let mut expected_labels = crate::resolved_ast::LabelRefTable::new();
        let mut attachments = BTreeMap::new();
        for (start, end, spelling) in types {
            assert_eq!(&text[start..end], spelling);
            let head = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::TypeHead) && node.range() == range(ast.source_id, start, end)).unwrap();
            let mapped = arena.resolved_node_for(head.id()).unwrap();
            let origin = SemanticOrigin::new(ast.source_id, module.clone(), SourceAnchor::Range(head.range()), vec![u32::try_from(head.id().index()).unwrap()]);
            let id = expected_names.insert(crate::resolved_ast::NameRefEntry::new(
                ReferenceSite::new(mapped, head.range(), spelling),
                crate::resolved_ast::NameResolution::ResolvedBuiltin(crate::resolved_ast::BuiltinRef::new(crate::resolved_ast::BuiltinId::new(format!("[\"2026\",\"e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335\",\"core\",\"{spelling}\"]\n")), head.range(), spelling)), origin));
            attachments.insert(mapped, (crate::resolved_ast::NodeReferenceKey::Name(id), crate::resolved_ast::NodeResolutionState::Resolved));
        }
        for (start, end, spelling) in citations {
            assert_eq!(&text[start..end], spelling);
            let reference = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::Reference) && node.range() == range(ast.source_id, start, end)).unwrap();
            let statement = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::ConclusionStatement) && node.range().start <= start && node.range().end >= end).unwrap();
            let theorem = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::TheoremItem | SurfaceNodeKind::LemmaItem) && node.range().start <= start && node.range().end >= end).unwrap();
            let origin = SemanticOrigin::new(ast.source_id, module.clone(), SourceAnchor::Range(reference.range()), [theorem.id(), statement.id(), reference.id()].map(|id| u32::try_from(id.index()).unwrap()).to_vec());
            let mapped = arena.resolved_node_for(reference.id()).unwrap();
            assert_ne!(&origin, arena.arena().node(mapped).unwrap().origin());
            let (resolution, state) = if spelling == "Missing" {
                (LabelResolution::Unresolved(crate::resolved_ast::UnresolvedLabelRef::new(spelling, reference.range(), crate::resolved_ast::LabelExpectation::ProofOrTheorem)), crate::resolved_ast::NodeResolutionState::Unresolved)
            } else {
                let owner = env.symbols().iter().find(|entry| entry.primary_spelling() == spelling).unwrap();
                (LabelResolution::Resolved(LabelRef::new(crate::resolved_ast::LabelOriginPath::new(owner.symbol().fqn().as_str()), LabelKind::Theorem, reference.range())), crate::resolved_ast::NodeResolutionState::Resolved)
            };
            let id = expected_labels.insert(crate::resolved_ast::LabelRefEntry::new(ReferenceSite::new(mapped, reference.range(), spelling), resolution, origin));
            attachments.insert(mapped, (crate::resolved_ast::NodeReferenceKey::Label(id), state));
        }
        assert_eq!(result.name_refs(), &expected_names);
        assert_eq!(result.label_refs(), &expected_labels);
        for (id, original) in arena.arena().iter() {
            let expected = if let Some((key, state)) = attachments.get(&id) { original.clone().with_reference_key(*key).with_resolution(*state) } else { original.clone() };
            assert_eq!(result.nodes().node(id).unwrap(), &expected);
            assert_eq!(original.resolution(), crate::resolved_ast::NodeResolutionState::NotApplicable);
            assert_eq!(original.reference_key(), None);
        }
        assert_eq!(result.name_refs(), crate::names::source_theorem_builtin_type_reference_candidates(&ast, &arena, &env).unwrap().unwrap().table());
        assert_eq!(result.label_refs(), source_theorem_label_reference_candidates(&ast, &arena, &env).unwrap().unwrap().table());
        assert_eq!(crate::resolved_ast::source_theorem_resolved_ast(&ast, &arena, &env).unwrap(), Some(result));
        assert_eq!((ast, arena, env), before);
    }
}

#[test]
fn source_theorem_resolved_ast_refuses_incomplete_roles_and_preserves_errors() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let (ast, module, namespace, _, _) = parsed_private_theorem_fixture(fixture);
    let term = ast
        .node_views()
        .find(|node| {
            matches!(node.kind(), SurfaceNodeKind::TermReference)
                && node.range() == range(ast.source_id, 46, 47)
        })
        .unwrap();
    let terminal = term.child_views().next().unwrap();
    let wrapper = ast
        .node_views()
        .find(|node| {
            matches!(node.kind(), SurfaceNodeKind::TermExpression) && node.children() == [term.id()]
        })
        .unwrap();
    let formula = ast
        .node_views()
        .find(|node| {
            matches!(node.kind(), SurfaceNodeKind::BuiltinPredicateApplication)
                && node.range().start == 46
        })
        .unwrap();
    let segment = ast
        .node_views()
        .find(|node| matches!(node.kind(), SurfaceNodeKind::QuantifierVariableSegment))
        .unwrap();
    for mutation in [
        "qualified",
        "template",
        "other_formula",
        "other_term",
        "extra_formula_child",
        "extra_segment_child",
        "hidden_identifier",
        "misclassified_identifier",
        "term_range",
        "wrapper_range",
        "numeral_kind",
        "application",
        "extra_owner_child",
        "extra_proposition_child",
        "extra_quantifier_child",
        "extra_formula_wrapper_child",
        "wrong_let_keyword",
        "wrong_conclusion_keyword",
    ] {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut mapped = BTreeMap::new();
        for node in ast.node_views() {
            let mut kind = node.kind().clone();
            let mut node_range = node.range();
            let mut children = node
                .children()
                .iter()
                .map(|child| mapped[child])
                .collect::<Vec<_>>();
            if node.id() == term.id() {
                match mutation {
                    "qualified" => {
                        children = vec![builder.add_node(
                            SurfaceNodeKind::QualifiedSymbol,
                            node_range,
                            children,
                        )]
                    }
                    "template" => children.push(builder.add_node(
                        SurfaceNodeKind::TemplateArguments,
                        range(ast.source_id, 47, 47),
                        vec![],
                    )),
                    "other_term" => kind = SurfaceNodeKind::ParenthesizedTerm,
                    "application" => kind = SurfaceNodeKind::ApplicationTerm,
                    "misclassified_identifier" | "numeral_kind" => {
                        kind = SurfaceNodeKind::NumeralTerm
                    }
                    "term_range" => node_range.end += 1,
                    _ => {}
                }
            }
            if node.id() == wrapper.id() && matches!(mutation, "wrapper_range" | "term_range") {
                node_range.end += 1;
            }
            if node.id() == formula.id() {
                match mutation {
                    "other_formula" => {
                        kind = SurfaceNodeKind::BinaryFormula(
                            mizar_syntax::SurfaceFormulaBinaryOperator {
                                connective: mizar_syntax::SurfaceFormulaConnective::And,
                                repeated: false,
                            },
                        )
                    }
                    "extra_formula_child" | "hidden_identifier" => {
                        children.insert(
                            1,
                            builder.add_token(
                                if mutation == "hidden_identifier" {
                                    SurfaceTokenKind::Identifier
                                } else {
                                    SurfaceTokenKind::ReservedSymbol
                                },
                                "extra",
                                range(ast.source_id, 47, 47),
                            ),
                        );
                    }
                    _ => {}
                }
            }
            if node.id() == segment.id() && mutation == "extra_segment_child" {
                children.push(builder.add_token(
                    SurfaceTokenKind::ReservedSymbol,
                    ",",
                    range(ast.source_id, 39, 39),
                ));
            }
            if node.id() == terminal.id() && mutation == "numeral_kind" {
                kind = SurfaceNodeKind::Token(mizar_syntax::SurfaceToken {
                    kind: SurfaceTokenKind::ReservedWord,
                    text: "X".into(),
                });
            }
            if mutation == "wrong_let_keyword"
                && node
                    .as_token()
                    .is_some_and(|token| token.text.as_ref() == "let")
            {
                kind = SurfaceNodeKind::Token(mizar_syntax::SurfaceToken {
                    kind: SurfaceTokenKind::ReservedWord,
                    text: "thus".into(),
                });
            }
            if mutation == "wrong_conclusion_keyword"
                && node
                    .as_token()
                    .is_some_and(|token| token.text.as_ref() == "thus")
            {
                kind = SurfaceNodeKind::Token(mizar_syntax::SurfaceToken {
                    kind: SurfaceTokenKind::ReservedWord,
                    text: "let".into(),
                });
            }
            if (mutation == "extra_owner_child"
                && matches!(node.kind(), SurfaceNodeKind::TheoremItem))
                || (mutation == "extra_proposition_child"
                    && matches!(node.kind(), SurfaceNodeKind::Proposition))
                || (mutation == "extra_quantifier_child"
                    && matches!(node.kind(), SurfaceNodeKind::QuantifiedFormula(_)))
                || (mutation == "extra_formula_wrapper_child"
                    && matches!(node.kind(), SurfaceNodeKind::FormulaExpression))
            {
                children.push(builder.add_token(
                    SurfaceTokenKind::ReservedSymbol,
                    "",
                    range(ast.source_id, node_range.end, node_range.end),
                ));
            }
            let id = if let SurfaceNodeKind::Token(token) = &kind {
                builder.add_token(token.kind, token.text.clone(), node_range)
            } else {
                builder.add_node(kind, node_range, children)
            };
            mapped.insert(node.id(), id);
        }
        let rebuilt = builder.finish(Some(mapped[&ast.root().unwrap()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&rebuilt, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&rebuilt, &shells, namespace.clone())
                .collect(&module);
        assert!(collected.diagnostics().is_empty(), "{mutation}");
        let env = collected.into_env();
        let arena = SurfaceResolvedArena::lower(&rebuilt, &module).unwrap();
        let before = (rebuilt.clone(), arena.clone(), env.clone());
        assert!(
            crate::names::source_theorem_builtin_type_reference_candidates(&rebuilt, &arena, &env)
                .unwrap_or_else(|error| panic!("{mutation}: {error}"))
                .is_some(),
            "{mutation}: inherited admission"
        );
        assert!(
            rebuilt
                .node_views()
                .any(|node| matches!(node.kind(), SurfaceNodeKind::TermReference)
                    && node.range() == range(ast.source_id, 50, 51)),
            "{mutation}: supported use retained"
        );
        assert_eq!(
            crate::resolved_ast::source_theorem_resolved_ast(&rebuilt, &arena, &env).unwrap(),
            None,
            "{mutation}"
        );
        assert_eq!((rebuilt, arena, env), before);
    }
    let template_source = fixture.replacen("holds X = X", "holds X[set] = X", 1);
    let (template_ast, template_module, _, template_env, template_arena) =
        parsed_private_theorem_fixture(&template_source);
    let template_names = crate::names::source_theorem_builtin_type_reference_candidates(
        &template_ast,
        &template_arena,
        &template_env,
    )
    .unwrap()
    .unwrap();
    assert_eq!(template_names.table().len(), 5);
    let template_scope = crate::names::SourceVariableScopeResolver::resolve_occurrences(
        crate::names::SourceVariableScopeInput::new(&template_ast, &template_module, &template_env),
    )
    .unwrap();
    assert_eq!(template_scope.references().len(), 8);
    let template_reference = template_ast
        .node_views()
        .find(|node| {
            matches!(node.kind(), SurfaceNodeKind::TermReference)
                && node.range() == range(template_ast.source_id, 46, 52)
        })
        .unwrap();
    assert_eq!(template_reference.children().len(), 2);
    assert!(
        template_scope
            .references()
            .iter()
            .any(|reference| reference.node() == template_reference.id())
    );
    assert_eq!(
        crate::resolved_ast::source_theorem_resolved_ast(
            &template_ast,
            &template_arena,
            &template_env
        )
        .unwrap(),
        None
    );
    let (unsupported_ast, unsupported_module, _, unsupported_env, unsupported_arena) =
        parsed_private_theorem_fixture(&template_source.replacen("X[set] = X", "X[set] = Y", 1));
    assert!(
        crate::names::source_theorem_builtin_type_reference_candidates(
            &unsupported_ast,
            &unsupported_arena,
            &unsupported_env
        )
        .unwrap()
        .is_some()
    );
    assert!(matches!(
        crate::names::SourceVariableScopeResolver::resolve_occurrences(
            crate::names::SourceVariableScopeInput::new(
                &unsupported_ast,
                &unsupported_module,
                &unsupported_env
            )
        ),
        Err(crate::names::SourceVariableScopeError::UnresolvedReference)
    ));
    assert_eq!(
        crate::resolved_ast::source_theorem_resolved_ast(
            &unsupported_ast,
            &unsupported_arena,
            &unsupported_env
        )
        .unwrap(),
        None
    );
    let unsupported = fixture.replace("by PrivT1;", "by main.PrivT1;");
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&unsupported);
    assert_eq!(
        crate::names::source_theorem_builtin_type_reference_candidates(&ast, &arena, &env).unwrap(),
        None
    );
    assert_eq!(
        crate::resolved_ast::source_theorem_resolved_ast(&ast, &arena, &env).unwrap(),
        None
    );
    let (foreign_ast, _, _, foreign_env, _) =
        parsed_private_theorem_fixture(&unsupported.replace("UsePriv1", "Changed1"));
    assert_eq!(
        crate::resolved_ast::source_theorem_resolved_ast(&foreign_ast, &arena, &env).unwrap_err(),
        arena
            .validate_against(&foreign_ast, &module)
            .unwrap_err()
            .to_string()
    );
    assert_eq!(
        crate::resolved_ast::source_theorem_resolved_ast(&ast, &arena, &foreign_env).unwrap_err(),
        crate::symbols::validate_source_symbol_env(&arena, &foreign_env).unwrap_err()
    );
    assert_eq!(
        crate::resolved_ast::source_theorem_resolved_ast(&foreign_ast, &arena, &foreign_env)
            .unwrap_err(),
        arena
            .validate_against(&foreign_ast, &module)
            .unwrap_err()
            .to_string()
    );
    let (ast, module, _, env, arena) =
        parsed_private_theorem_fixture(&fixture.replace("thus X = X;", "thus Y = X;"));
    assert!(
        crate::names::source_theorem_builtin_type_reference_candidates(&ast, &arena, &env)
            .unwrap()
            .is_some()
    );
    let error = crate::names::SourceVariableScopeResolver::resolve_occurrences(
        crate::names::SourceVariableScopeInput::new(&ast, &module, &env),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        crate::names::SourceVariableScopeError::UnresolvedReference
    ));
    assert_eq!(
        crate::resolved_ast::source_theorem_resolved_ast(&ast, &arena, &env).unwrap_err(),
        format!("{error:?}")
    );
}

#[test]
fn source_public_theorem_signature_candidates_frame_original_public_statements() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let quantified = "101:3:for100:1:X101:5:being101:3:set101:5:holds100:1:X102:1:=100:1:X";
    let numeral = "103:1:0102:1:=103:1:0";
    let alpha = "theorem Alpha: 0 = 0\nproof\n  thus 0 = 0;\nend;\n";
    for (text, expected) in [
        (fixture.to_owned(), vec![("UsePriv1", quantified)]),
        (fixture.replacen("private theorem", "public theorem", 1), vec![("PrivT1", quantified), ("UsePriv1", quantified)]),
        (fixture.replace("theorem UsePriv1", "lemma UsePriv1"), vec![("UsePriv1", quantified)]),
        (fixture.replace("private ", ""), vec![("PrivT1", quantified), ("UsePriv1", quantified)]),
        (fixture.replace("UsePriv1", "Renamed1"), vec![("Renamed1", quantified)]),
        (fixture.replace("thus X = X by PrivT1;", "Inner: X = X;\n  thus X = X by Inner;"), vec![("UsePriv1", quantified)]),
        (fixture.replace("holds X = X", "holds\n X  =  X :: \u{03bb} comment\n"), vec![("UsePriv1", quantified)]),
        (format!("{fixture}\n{alpha}"), vec![("UsePriv1", quantified), ("Alpha", numeral)]),
        (format!("{alpha}\n{fixture}"), vec![("UsePriv1", quantified), ("Alpha", numeral)]),
        (include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(), vec![("OpenT1", quantified), ("AxT1", quantified)]),
        (fixture.replace('X', "Y"), vec![("UsePriv1", "101:3:for100:1:Y101:5:being101:3:set101:5:holds100:1:Y102:1:=100:1:Y")]),
        (fixture.replace("holds X = X", "holds X <> X"), vec![("UsePriv1", "101:3:for100:1:X101:5:being101:3:set101:5:holds100:1:X102:2:<>100:1:X")]),
        (alpha.replace("0 = 0", "0 = 12"), vec![("Alpha", "103:1:0102:1:=103:2:12")]),
        (alpha.replace("0 = 0", "12 = 0"), vec![("Alpha", "103:2:12102:1:=103:1:0")]),
        (fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"), vec![]),
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        let mut expected_map = BTreeMap::new();
        for (label, payload) in expected {
            let owner = env.symbols().iter().find(|entry| entry.primary_spelling() == label).unwrap();
            assert_eq!(owner.visibility(), Visibility::Public);
            assert_eq!(owner.export_status(), ExportStatus::Exported);
            assert!(expected_map.insert(owner.symbol().clone(), crate::env::SignatureShell::Opaque {
                schema: "source-theorem-statement-tokens-v1".to_owned(),
                payload: payload.to_owned(),
            }).is_none());
        }
        let result = crate::symbols::source_public_theorem_signature_candidates(&ast, &arena, &env).unwrap();
        assert_eq!(result, Some(expected_map), "{text}");
        assert_eq!(crate::symbols::source_public_theorem_signature_candidates(&ast, &arena, &env).unwrap(), result);
        assert_eq!((ast, arena, env), before);
    }
}

#[test]
fn source_public_theorem_signature_candidates_refuse_whole_maps_and_preserve_errors() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for text in [
        fixture.replacen("private theorem", "public lemma", 1),
        format!("{fixture}\nreserve Y for set;\n"),
        format!("{fixture}\ntheorem Plain: 0 = 0;\n"),
        format!("{fixture}\ntheorem Direct: 0 = 0 by UsePriv1;\n"),
        format!("{fixture}\nopen theorem OpenDirect: 0 = 0 by UsePriv1;\n"),
        format!("{fixture}\nopen theorem OpenComp: 0 = 0 by computation(steps: 1);\n"),
        format!(
            "{fixture}\n{}",
            include_str!(
                "../../../../tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.miz"
            )
        ),
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        assert_eq!(
            source_public_theorem_formula_candidates(&ast, &arena, &env).unwrap(),
            None
        );
        assert_eq!(
            crate::symbols::source_public_theorem_signature_candidates(&ast, &arena, &env).unwrap(),
            None
        );
        assert_eq!((ast, arena, env), before);
    }
    let unsupported = format!("{fixture}\ntheorem Plain: 0 = 0;\n");
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&unsupported);
    let (foreign_ast, _, _, foreign_env, foreign_arena) =
        parsed_private_theorem_fixture(&unsupported.replace("UsePriv1", "Changed1"));
    for (ast, arena, env) in [
        (&foreign_ast, &arena, &env),
        (&ast, &foreign_arena, &env),
        (&ast, &arena, &foreign_env),
        (&foreign_ast, &arena, &foreign_env),
    ] {
        let before = (ast.clone(), arena.clone(), env.clone());
        assert_eq!(
            crate::symbols::source_public_theorem_signature_candidates(ast, arena, env)
                .unwrap_err(),
            source_public_theorem_formula_candidates(ast, arena, env).unwrap_err()
        );
        assert_eq!((ast.clone(), arena.clone(), env.clone()), before);
    }
    let text = format!("{fixture}\ntheorem Alpha: 0 = 0\nproof\n  thus 0 = 0;\nend;\n");
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(&text);
    let original = source_public_theorem_formula_candidates(&ast, &arena, &env)
        .unwrap()
        .unwrap();
    let target_owner = env
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "UsePriv1")
        .unwrap();
    let supported_owner = env
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "Alpha")
        .unwrap();
    let formula = ast.node_view(original[target_owner.symbol()]).unwrap();
    let target = ast
        .node_views()
        .find(|node| {
            node.as_token()
                .is_some_and(|token| token.text.as_ref() == "X")
                && node.range().start >= formula.range().start
                && node.range().end <= formula.range().end
        })
        .unwrap();
    for mutation in [
        "unknown",
        "annotation",
        "string",
        "empty",
        "token_free",
        "error_token",
        "recovery",
    ] {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut mapped = BTreeMap::new();
        for node in ast.node_views() {
            let mut children = node
                .children()
                .iter()
                .map(|child| mapped[child])
                .collect::<Vec<_>>();
            if node.id() == formula.id() && mutation == "token_free" {
                children.clear();
            }
            let id = if let Some(token) = node.as_token() {
                let mut kind = token.kind;
                let mut text = token.text.clone();
                if node.id() == target.id() {
                    match mutation {
                        "unknown" => kind = SurfaceTokenKind::Unknown,
                        "annotation" => kind = SurfaceTokenKind::AnnotationMarker,
                        "string" => kind = SurfaceTokenKind::StringLiteral,
                        "empty" => text = "".into(),
                        "error_token" | "recovery" => kind = SurfaceTokenKind::ErrorRecovery,
                        _ => {}
                    }
                }
                if node.id() == target.id() && mutation == "recovery" {
                    builder.add_recovered_token(kind, text, node.range())
                } else {
                    builder.add_token(kind, text, node.range())
                }
            } else {
                builder.add_node(node.kind().clone(), node.range(), children)
            };
            mapped.insert(node.id(), id);
        }
        let rebuilt = builder.finish(Some(mapped[&ast.root().unwrap()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&rebuilt, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&rebuilt, &shells, namespace.clone())
                .collect(&module);
        let env = collected.into_env();
        let arena = SurfaceResolvedArena::lower(&rebuilt, &module).unwrap();
        let before = (rebuilt.clone(), arena.clone(), env.clone());
        let upstream = source_public_theorem_formula_candidates(&rebuilt, &arena, &env);
        let result =
            crate::symbols::source_public_theorem_signature_candidates(&rebuilt, &arena, &env);
        if mutation == "recovery" {
            assert_eq!(result.unwrap_err(), upstream.unwrap_err());
        } else {
            let formulas = upstream.unwrap().unwrap();
            assert_eq!(formulas.len(), 2, "{mutation}");
            assert!(
                formulas.contains_key(supported_owner.symbol()),
                "{mutation}: supported public owner retained"
            );
            let supported = ast.node_view(original[supported_owner.symbol()]).unwrap();
            assert_eq!(
                rebuilt
                    .node_view(formulas[supported_owner.symbol()])
                    .unwrap()
                    .range(),
                supported.range()
            );
            assert_eq!(result.unwrap(), None, "{mutation}");
        }
        assert_eq!((rebuilt, arena, env), before);
    }
}

#[test]
fn source_theorem_module_candidates_compose_original_metadata_and_identities() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let quantified = "101:3:for100:1:X101:5:being101:3:set101:5:holds100:1:X102:1:=100:1:X";
    let numeral = "103:1:0102:1:=103:1:0";
    let many = (0..12)
        .map(|i| format!("theorem T{i}: 0 = 0\nproof\n  thus 0 = 0;\nend;\n"))
        .collect::<String>();
    for (text, public, citations, nonallocation_order) in [
        (fixture.to_owned(), vec![("UsePriv1".to_owned(), quantified)], vec![("UsePriv1", "PrivT1")], false),
        (format!("{fixture}\ntheorem Alpha: 0 = 0\nproof\n  thus 0 = 0 by UsePriv1;\nend;\n"), vec![("UsePriv1".to_owned(), quantified), ("Alpha".to_owned(), numeral)], vec![("UsePriv1", "PrivT1"), ("Alpha", "UsePriv1")], false),
        (fixture.replace("by PrivT1;", "by PrivT1, PrivT1;"), vec![("UsePriv1".to_owned(), quantified)], vec![("UsePriv1", "PrivT1"), ("UsePriv1", "PrivT1")], false),
        (fixture.replace("theorem UsePriv1", "lemma UsePriv1").replace("private ", ""), vec![("PrivT1".to_owned(), quantified), ("UsePriv1".to_owned(), quantified)], vec![("UsePriv1", "PrivT1")], false),
        (fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"), vec![], vec![("UsePriv1", "PrivT1")], false),
        (include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(), vec![("OpenT1".to_owned(), quantified), ("AxT1".to_owned(), quantified)], vec![], false),
        (many, (0..12).map(|i| (format!("T{i}"), numeral)).collect(), vec![], true),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        if nonallocation_order {
            let ids = env.definitions().iter().map(|entry| entry.id().index()).collect::<Vec<_>>();
            assert_eq!(ids.len(), 12);
            assert!(ids.windows(2).any(|pair| pair[0] > pair[1]), "genuine iterator differs from allocation order");
        }
        let semantic = crate::resolved_ast::source_theorem_resolved_ast(&ast, &arena, &env).unwrap().unwrap();
        let labels = source_theorem_label_reference_candidates(&ast, &arena, &env).unwrap().unwrap();
        let mut signatures = BTreeMap::new();
        for (name, payload) in public {
            let owner = env.symbols().iter().find(|entry| entry.primary_spelling() == name).unwrap();
            assert_eq!(owner.visibility(), Visibility::Public);
            assert!(signatures.insert(owner.symbol().clone(), crate::env::SignatureShell::Opaque {
                schema: "source-theorem-statement-tokens-v1".to_owned(), payload: payload.to_owned(),
            }).is_none());
        }
        assert_eq!(crate::symbols::source_public_theorem_signature_candidates(&ast, &arena, &env).unwrap(), Some(signatures.clone()));
        crate::symbols::validate_source_symbol_env(&arena, &env).unwrap();
        let (actual, composed) = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env).unwrap().unwrap();
        assert_eq!(actual, semantic);
        assert_eq!(composed.module_id(), &module);
        assert_eq!(composed.labels(), labels.index());
        assert_eq!(actual.label_refs(), labels.table());
        assert_eq!(composed.imports(), env.imports());
        assert_eq!(composed.exports(), env.exports());
        assert_eq!(composed.overloads(), env.overloads());
        assert_eq!(composed.registrations(), env.registrations());
        assert_eq!(composed.lexical_summaries(), env.lexical_summaries());
        assert_eq!(composed.namespace_graph(), env.namespace_graph());
        assert_eq!(composed.module_summaries(), env.module_summaries());
        let mut expected_symbols = crate::env::SymbolIndex::new();
        for original in env.symbols().iter() {
            let expected = if let Some(signature) = signatures.get(original.symbol()) {
                original.clone().with_signature(signature.clone())
            } else {
                assert_eq!(original.visibility(), Visibility::Private);
                original.clone()
            };
            expected_symbols.insert(expected);
        }
        assert_eq!(composed.symbols(), &expected_symbols);
        let mut contributions = env.contributions().clone();
        for label in labels.index().iter() {
            let original = env.contributions().get(label.contribution()).unwrap();
            assert_eq!(original.module(), &module);
            contributions.add_label(label.contribution(), label.origin_path().clone());
        }
        let mut dependencies = env.declaration_dependencies().clone();
        let mut by_owner: BTreeMap<SymbolId, Vec<crate::env::DeclarationDependencyId>> = BTreeMap::new();
        assert_eq!(actual.label_refs().len(), citations.len());
        for ((_, row), (source_name, target_name)) in actual.label_refs().iter().zip(citations) {
            assert_eq!(row.site().spelling(), target_name);
            let source_owner = env.symbols().iter().find(|entry| entry.primary_spelling() == source_name).unwrap();
            let target_owner = env.symbols().iter().find(|entry| entry.primary_spelling() == target_name).unwrap();
            let reference = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::Reference) && node.range() == row.site().range()).unwrap();
            let theorem = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::TheoremItem | SurfaceNodeKind::LemmaItem) && node.range().start <= reference.range().start && node.range().end >= reference.range().end).unwrap();
            let statement = ast.node_views().find(|node| matches!(node.kind(), SurfaceNodeKind::ConclusionStatement) && node.range().start <= reference.range().start && node.range().end >= reference.range().end).unwrap();
            assert_eq!(row.origin().structural_path(), [theorem.id(), statement.id(), reference.id()].map(|node| u32::try_from(node.index()).unwrap()));
            assert_eq!(source_owner.origin().anchor(), &SourceAnchor::Range(theorem.range()));
            assert_eq!(row.site().node(), arena.resolved_node_for(reference.id()).unwrap());
            let target = crate::resolved_ast::LabelOriginPath::new(target_owner.symbol().fqn().as_str());
            assert_eq!(row.resolution(), &LabelResolution::Resolved(LabelRef::new(target.clone(), LabelKind::Theorem, reference.range())));
            assert_eq!(composed.labels().get(&target).unwrap().origin(), target_owner.origin());
            let edge = dependencies.insert(
                crate::env::DependencyEndpoint::Symbol(source_owner.symbol().clone()),
                crate::env::DependencyEndpoint::Label(target),
                crate::env::DeclarationDependencyKind::LabelCitation,
                SourceAnchor::Range(reference.range()), source_owner.contribution(),
            );
            contributions.add_declaration_dependency(source_owner.contribution(), edge);
            by_owner.entry(source_owner.symbol().clone()).or_default().push(edge);
            assert_eq!(composed.declaration_dependencies().get(edge), dependencies.get(edge));
        }
        assert_eq!(composed.declaration_dependencies(), &dependencies);
        assert_eq!(composed.contributions(), &contributions);
        assert_eq!(composed.definitions().len(), env.definitions().len());
        for original in env.definitions().iter() {
            let retained = composed.definitions().get(original.id()).unwrap();
            assert_eq!(retained.symbol(), original.symbol());
            assert_eq!(retained.kind(), original.kind());
            assert_eq!(retained.visibility(), original.visibility());
            assert_eq!(retained.parameters(), original.parameters());
            assert_eq!(retained.binders(), original.binders());
            assert_eq!(retained.arity(), original.arity());
            assert_eq!(retained.notation_shape(), original.notation_shape());
            assert_eq!(retained.doc_attachment(), original.doc_attachment());
            assert_eq!(retained.origin(), original.origin());
            assert_eq!(retained.contribution(), original.contribution());
            assert_eq!(retained.conflict(), original.conflict());
            assert_eq!(retained.signature(), signatures.get(original.symbol()).or(original.signature()));
            let mut expected = original.dependencies().to_vec();
            expected.extend(by_owner.remove(original.symbol()).unwrap_or_default());
            expected.sort();
            assert_eq!(retained.dependencies(), expected);
        }
        assert!(by_owner.is_empty());
        assert_eq!(crate::symbols::source_theorem_module_candidates(&ast, &arena, &env).unwrap(), Some((actual, composed.clone())));
        assert!(crate::symbols::validate_source_symbol_env(&arena, &composed).is_err());
        crate::symbols::validate_source_symbol_env(&arena, &env).unwrap();
        assert_eq!((ast, arena, env), before);
    }
}

#[test]
fn source_theorem_module_candidates_refuse_whole_pairs_and_preserve_lower_order() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for text in [
        fixture.replace("by PrivT1", "by Missing"),
        fixture.replace("by PrivT1", "by main.PrivT1"),
        format!("{fixture}\nreserve Y for set;\n"),
        format!("{fixture}\ntheorem Plain: 0 = 0;\n"),
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        let lower = crate::resolved_ast::source_theorem_resolved_ast(&ast, &arena, &env).unwrap();
        if text.contains("by Missing") {
            let lower = lower.unwrap();
            assert!(
                lower
                    .label_refs()
                    .iter()
                    .any(|(_, row)| matches!(row.resolution(), LabelResolution::Unresolved(_)))
            );
            assert!(
                crate::symbols::source_public_theorem_signature_candidates(&ast, &arena, &env)
                    .unwrap()
                    .is_some()
            );
        } else {
            assert_eq!(lower, None);
        }
        assert_eq!(
            crate::symbols::source_theorem_module_candidates(&ast, &arena, &env).unwrap(),
            None
        );
        assert_eq!((ast, arena, env), before);
    }
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(fixture);
    let (foreign_ast, _, _, foreign_env, foreign_arena) =
        parsed_private_theorem_fixture(&fixture.replace("UsePriv1", "Changed1"));
    for (ast, arena, env) in [
        (&foreign_ast, &arena, &env),
        (&ast, &foreign_arena, &env),
        (&ast, &arena, &foreign_env),
    ] {
        let before = (ast.clone(), arena.clone(), env.clone());
        assert_eq!(
            crate::symbols::source_theorem_module_candidates(ast, arena, env).unwrap_err(),
            crate::resolved_ast::source_theorem_resolved_ast(ast, arena, env).unwrap_err()
        );
        assert_eq!((ast.clone(), arena.clone(), env.clone()), before);
    }
    let text = "theorem Numeral: 0 = 0\nproof\n  thus 0 = 0;\nend;\n";
    let (ast, module, namespace, _, _) = parsed_private_theorem_fixture(text);
    let target = ast
        .node_views()
        .find(|node| {
            node.as_token()
                .is_some_and(|token| token.kind == SurfaceTokenKind::Numeral)
        })
        .unwrap()
        .id();
    let mut builder = SurfaceAstBuilder::new(ast.source_id);
    let mut mapped = BTreeMap::new();
    for node in ast.node_views() {
        let children = node.children().iter().map(|child| mapped[child]).collect();
        let id = if let Some(token) = node.as_token() {
            builder.add_token(
                token.kind,
                if node.id() == target {
                    "".into()
                } else {
                    token.text.clone()
                },
                node.range(),
            )
        } else {
            builder.add_node(node.kind().clone(), node.range(), children)
        };
        mapped.insert(node.id(), id);
    }
    let rebuilt = builder.finish(Some(mapped[&ast.root().unwrap()]), None);
    let shells = crate::declarations::DeclarationShellCollector::new(&rebuilt, &module).collect();
    let collected = crate::symbols::SignatureProjectionExtractor::new(&rebuilt, &shells, namespace)
        .collect(&module);
    assert!(collected.diagnostics().is_empty());
    let env = collected.into_env();
    let arena = SurfaceResolvedArena::lower(&rebuilt, &module).unwrap();
    let before = (rebuilt.clone(), arena.clone(), env.clone());
    assert!(
        crate::resolved_ast::source_theorem_resolved_ast(&rebuilt, &arena, &env)
            .unwrap()
            .is_some()
    );
    assert_eq!(
        crate::symbols::source_public_theorem_signature_candidates(&rebuilt, &arena, &env).unwrap(),
        None
    );
    assert_eq!(
        crate::symbols::source_theorem_module_candidates(&rebuilt, &arena, &env).unwrap(),
        None
    );
    assert_eq!((rebuilt, arena, env), before);
}

#[test]
fn source_theorem_module_storage_roundtrips_complete_pairs_and_rebinds() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let many = (0..12)
        .map(|i| format!("theorem T{i}: 0 = 0\nproof\n  thus 0 = 0;\nend;\n"))
        .collect::<String>();
    let mixed = format!(
        "{fixture}\ntheorem Alpha: 0 = 0\nproof\n  thus 0 = 0 by UsePriv1, PrivT1, PrivT1;\nend;\n"
    );
    let trivia = format!(
        "\u{feff}{}",
        fixture
            .replacen("proof\n", "proof\n  :: 日本語 trivia\n", 1)
            .replace('\n', "\r\n")
    );
    for text in [
        fixture.to_owned(),
        mixed,
        fixture.replace("theorem UsePriv1", "lemma UsePriv1"),
        fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"),
        include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(),
        many,
        trivia,
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let expected = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env).unwrap().unwrap();
        if text.contains("theorem T11:") {
            let ids = env.definitions().iter().map(|entry| entry.id().index()).collect::<Vec<_>>();
            assert_eq!(ids.len(), 12);
            assert!(ids.windows(2).any(|pair| pair[0] > pair[1]));
        }
        let nested = ast.canonical_bytes().unwrap();
        let bytes = crate::symbols::source_theorem_module_candidates_canonical_bytes(&ast, &module).unwrap().unwrap();
        let mut literal = b"mizar-resolve/source-theorem-module-storage/v1\0\x03\0\0\0\0\0\0\0pkg\x04\0\0\0\0\0\0\0main".to_vec();
        literal.extend_from_slice(&u64::try_from(nested.len()).unwrap().to_le_bytes());
        literal.extend_from_slice(&nested);
        assert_eq!(bytes, literal);
        assert_eq!(crate::symbols::source_theorem_module_candidates_from_canonical_bytes(&bytes, ast.source_id, &module), Some(expected.clone()));
        assert_eq!(crate::symbols::source_theorem_module_candidates_canonical_bytes(&ast, &module).unwrap(), Some(bytes.clone()));
        let rebound_id = distinct_source_ids().1;
        assert_ne!(rebound_id, ast.source_id);
        // This is storage reconstruction under a genuine id, not a Frontend execution receipt.
        let rebound = SurfaceAst::from_canonical_bytes(&nested, rebound_id).unwrap();
        let shells = crate::declarations::DeclarationShellCollector::new(&rebound, &module).collect();
        let collected = crate::symbols::SignatureProjectionExtractor::new(&rebound, &shells, NamespacePath::new(module.path().as_str())).collect(&module);
        assert!(collected.diagnostics().is_empty());
        let rebound_arena = SurfaceResolvedArena::lower(&rebound, &module).unwrap();
        let rebound_expected = crate::symbols::source_theorem_module_candidates(&rebound, &rebound_arena, collected.env()).unwrap().unwrap();
        assert_ne!(rebound_expected, expected);
        assert_eq!(crate::symbols::source_theorem_module_candidates_from_canonical_bytes(&bytes, rebound_id, &module), Some(rebound_expected));
        assert_eq!(crate::symbols::source_theorem_module_candidates_canonical_bytes(&rebound, &module).unwrap(), Some(bytes));
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn source_theorem_module_storage_rejects_lower_and_storage_failures() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for text in [
        fixture.replace("by PrivT1", "by Missing"),
        fixture.replace("by PrivT1", "by main.PrivT1"),
        format!("{fixture}\nreserve Y for set;\n"),
        fixture.replace("thus X = X;", "thus Y = X;"),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let lower = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env);
        if text.contains("thus Y = X;") {
            assert_eq!(lower.as_ref().unwrap_err(), "UnresolvedReference");
            // Oversize framing must refuse before replaying even an error-producing AST.
            let oversized = module_id(&"p".repeat(32 * 1024 * 1024), "main");
            assert_eq!(
                crate::symbols::source_theorem_module_candidates_canonical_bytes(&ast, &oversized)
                    .unwrap(),
                None
            );
        } else {
            assert_eq!(lower, Ok(None));
        }
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_canonical_bytes(&ast, &module),
            lower.map(|pair| pair.map(|_| unreachable!()))
        );
        let nested = ast.canonical_bytes().unwrap();
        let mut bytes = b"mizar-resolve/source-theorem-module-storage/v1\0".to_vec();
        for field in [b"pkg".as_slice(), b"main".as_slice(), nested.as_slice()] {
            bytes.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(field);
        }
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
                &bytes,
                ast.source_id,
                &module
            ),
            None
        );
        assert_eq!((ast, env, arena), before);
    }
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(fixture);
    let before = (ast.clone(), env.clone(), arena.clone());
    let bytes = crate::symbols::source_theorem_module_candidates_canonical_bytes(&ast, &module)
        .unwrap()
        .unwrap();
    for end in 0..bytes.len() {
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
                &bytes[..end],
                ast.source_id,
                &module
            ),
            None,
            "truncation {end}"
        );
    }
    for expected in [module_id("other", "main"), module_id("pkg", "other")] {
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
                &bytes,
                ast.source_id,
                &expected
            ),
            None
        );
    }
    let domain_len = b"mizar-resolve/source-theorem-module-storage/v1\0".len();
    for offset in [0, domain_len - 1, domain_len + 8, domain_len + 8 + 3 + 8] {
        let mut malformed = bytes.clone();
        malformed[offset] ^= 1;
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
                &malformed,
                ast.source_id,
                &module
            ),
            None
        );
    }
    for offset in [domain_len, domain_len + 8 + 3, domain_len + 8 + 3 + 8 + 4] {
        let mut malformed = bytes.clone();
        malformed[offset..offset + 8].copy_from_slice(&u64::MAX.to_le_bytes());
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
                &malformed,
                ast.source_id,
                &module
            ),
            None
        );
    }
    for suffix in [b"x".as_slice(), &[0; 8]] {
        let mut malformed = bytes.clone();
        malformed.extend_from_slice(suffix);
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
                &malformed,
                ast.source_id,
                &module
            ),
            None
        );
    }
    let nested = ast.canonical_bytes().unwrap();
    let schema = String::from_utf8(nested.clone())
        .unwrap()
        .replacen(
            "mizar-syntax/surface-ast/v2",
            "mizar-syntax/surface-ast/v3",
            1,
        )
        .into_bytes();
    let mut noncanonical = nested.clone();
    noncanonical.push(b' ');
    for nested in [vec![0xff], b"[]".to_vec(), schema, noncanonical] {
        assert!(SurfaceAst::from_canonical_bytes(&nested, ast.source_id).is_none());
        let mut malformed = bytes[..domain_len + 8 + 3 + 8 + 4].to_vec();
        malformed.extend_from_slice(&u64::try_from(nested.len()).unwrap().to_le_bytes());
        malformed.extend_from_slice(&nested);
        assert_eq!(
            crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
                &malformed,
                ast.source_id,
                &module
            ),
            None
        );
    }
    let oversized_module = module_id("pkg", &"m".repeat(32 * 1024 * 1024));
    let mut oversized = b"mizar-resolve/source-theorem-module-storage/v1\0".to_vec();
    for field in [
        oversized_module.package().as_str().as_bytes(),
        oversized_module.path().as_str().as_bytes(),
        nested.as_slice(),
    ] {
        oversized.extend_from_slice(&u64::try_from(field.len()).unwrap().to_le_bytes());
        oversized.extend_from_slice(field);
    }
    assert!(oversized.len() > 32 * 1024 * 1024);
    assert_eq!(
        crate::symbols::source_theorem_module_candidates_from_canonical_bytes(
            &oversized,
            ast.source_id,
            &oversized_module
        ),
        None
    );
    let mut inconsistent = ast.clone();
    inconsistent.source_id = distinct_source_ids().1;
    assert_ne!(inconsistent.source_id, ast.source_id);
    assert_eq!(inconsistent.canonical_bytes(), None);
    assert_eq!(
        crate::symbols::source_theorem_module_candidates_canonical_bytes(&inconsistent, &module)
            .unwrap(),
        None
    );
    assert_eq!((ast, env, arena), before);
}

#[test]
fn source_theorem_module_original_inputs_match_real_original_context() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let many = (0..12)
        .map(|i| format!("theorem T{i}: 0 = 0\nproof\n  thus 0 = 0;\nend;\n"))
        .collect::<String>();
    let trivia = format!(
        "\u{feff}{}",
        fixture
            .replacen("proof\n", "proof\n  :: 日本語 trivia\n", 1)
            .replace('\n', "\r\n")
    );
    for text in [
        fixture.to_owned(),
        fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"),
        fixture.replace("theorem UsePriv1", "lemma UsePriv1").replace("private ", ""),
        include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(),
        format!("{fixture}\ntheorem Alpha: 0 = 0\nproof\n  thus 0 = 0 by UsePriv1, PrivT1, PrivT1;\nend;\n"),
        many,
        trivia,
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), module.clone(), arena.clone(), env.clone());
        if text.contains("theorem T11:") {
            let ids = env.definitions().iter().map(|entry| entry.id().index()).collect::<Vec<_>>();
            assert_eq!(ids.len(), 12);
            assert!(ids.windows(2).any(|pair| pair[0] > pair[1]));
        }
        for expected_module in [module.clone(), module_id("other", "main"), module_id("pkg", "nested.main")] {
            let (expected_arena, expected_env) = if expected_module == module {
                (arena.clone(), env.clone())
            } else {
                let shells = crate::declarations::DeclarationShellCollector::new(&ast, &expected_module).collect();
                let collected = crate::symbols::SignatureProjectionExtractor::new(&ast, &shells, NamespacePath::new(expected_module.path().as_str())).collect(&expected_module);
                assert!(collected.diagnostics().is_empty());
                (SurfaceResolvedArena::lower(&ast, &expected_module).unwrap(), collected.into_env())
            };
            let expected_pair = crate::symbols::source_theorem_module_candidates(&ast, &expected_arena, &expected_env).unwrap().unwrap();
            if text == fixture {
                assert_ne!(&expected_pair.1, &expected_env);
            }
            let module_before = expected_module.clone();
            let (actual_arena, actual_env) = crate::symbols::source_theorem_module_original_inputs(&ast, &expected_module).unwrap().unwrap();
            assert_eq!(actual_arena, expected_arena);
            assert_eq!(actual_env, expected_env);
            assert_eq!(actual_arena.source_id(), ast.source_id);
            assert_eq!(actual_arena.module(), &expected_module);
            assert_eq!(actual_env.module_id(), &expected_module);
            assert_eq!(crate::symbols::source_theorem_module_candidates(&ast, &actual_arena, &actual_env).unwrap(), Some(expected_pair));
            assert_eq!(crate::symbols::source_theorem_module_original_inputs(&ast, &expected_module).unwrap(), Some((expected_arena, expected_env)));
            assert_eq!(expected_module, module_before);
        }
        assert_eq!((ast, module, arena, env), before);
    }
}

#[test]
fn source_theorem_module_original_inputs_preserve_constructor_and_admission_boundaries() {
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, normalize_path,
    };

    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for text in [
        fixture.replace("by PrivT1", "by Missing"),
        fixture.replace("by PrivT1", "by main.PrivT1"),
        format!("{fixture}\nreserve Y for set;\n"),
        format!("{fixture}\ntheorem Plain: 0 = 0;\n"),
        fixture.replace("thus X = X;", "thus Y = X;"),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), module.clone(), arena.clone(), env.clone());
        let expected_pair = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env);
        if text.contains("thus Y = X;") {
            assert_eq!(expected_pair.as_ref().unwrap_err(), "UnresolvedReference");
        } else {
            assert_eq!(expected_pair, Ok(None));
        }
        let (actual_arena, actual_env) =
            crate::symbols::source_theorem_module_original_inputs(&ast, &module)
                .unwrap()
                .unwrap();
        assert_eq!(actual_arena, arena);
        assert_eq!(actual_env, env);
        assert_eq!(
            crate::symbols::source_theorem_module_candidates(&ast, &actual_arena, &actual_env),
            expected_pair
        );
        assert_eq!((ast, module, arena, env), before);
    }
    let root = std::env::temp_dir().join(format!(
        "mizar-resolve-original-inputs-duplicate-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path = root.join("src/main.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        include_str!(
            "../../../../tests/miz/fail/resolve/fail_resolve_duplicate_theorem_symbol_001.miz"
        ),
    )
    .unwrap();
    let output = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImportedSummaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "31".repeat(Hash::BYTE_LEN)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: PackageId::new("pkg"),
                module_path: ModulePath::new("main"),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2025"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let ast = output
        .ast
        .expect("duplicate theorem source has a parser AST");
    let module = module_id("pkg", "main");
    let before = (ast.clone(), module.clone());
    let shells = crate::declarations::DeclarationShellCollector::new(&ast, &module).collect();
    let collected = crate::symbols::SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new(module.path().as_str()),
    )
    .collect(&module);
    assert!(!collected.diagnostics().is_empty());
    assert_eq!(
        crate::symbols::source_theorem_module_original_inputs(&ast, &module).unwrap(),
        None
    );
    assert_eq!((ast, module), before);
}

#[test]
fn source_theorem_module_semantic_payload_matches_real_pair_and_exact_profile() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let quantified = "101:3:for100:1:X101:5:being101:3:set101:5:holds100:1:X102:1:=100:1:X";
    let many = (0..12)
        .map(|i| format!("theorem T{i}: 0 = 0\nproof\n  thus 0 = 0;\nend;\n"))
        .collect::<String>();
    let mixed = format!(
        "{fixture}\ntheorem Alpha: 0 = 12\nproof\n  thus 0 = 12 by UsePriv1, PrivT1, PrivT1;\nend;\n"
    );
    let trivia = format!(
        "\u{feff}{}",
        fixture
            .replacen("proof\n", "proof\n  :: 日本語 trivia\n", 1)
            .replace('\n', "\r\n")
    );
    for text in [fixture.to_owned(), fixture.replace("private ", ""), fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"),
        fixture.replace("theorem UsePriv1", "lemma UsePriv1"),
        include_str!("../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz").to_owned(), mixed, many, trivia] {
        let (ast, module, _, original, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), module.clone(), original.clone(), arena.clone());
        if text.contains("theorem T11:") {
            let ids = original.definitions().iter().map(|row| row.id().index()).collect::<Vec<_>>();
            assert_eq!(ids.len(), 12);
            assert!(ids.windows(2).any(|pair| pair[0] > pair[1]));
        }
        let mut home_bytes = None;
        let mut home_fqns = None;
        for actual_module in [module.clone(), module_id("other", "main"), module_id("pkg", "nested.main")] {
            // Independent original collectors and the whole old pair precede the new API.
            let shells = crate::declarations::DeclarationShellCollector::new(&ast, &actual_module).collect();
            let collected = crate::symbols::SignatureProjectionExtractor::new(&ast, &shells, NamespacePath::new(actual_module.path().as_str())).collect(&actual_module);
            assert!(collected.diagnostics().is_empty());
            let old_arena = SurfaceResolvedArena::lower(&ast, &actual_module).unwrap();
            let expected = crate::symbols::source_theorem_module_candidates(&ast, &old_arena, collected.env()).unwrap().unwrap();
            let (resolved, env, bytes) = crate::symbols::source_theorem_module_semantic_payload(&ast, &actual_module).unwrap().unwrap();
            assert_eq!((&resolved, &env), (&expected.0, &expected.1));
            assert_eq!(crate::symbols::source_theorem_module_semantic_payload(&ast, &actual_module).unwrap(), Some((resolved.clone(), env.clone(), bytes.clone())));
            let fqns = env.symbols().iter().map(|row| row.symbol().fqn().as_str().to_owned()).collect::<Vec<_>>();
            if actual_module == module {
                home_bytes = Some(bytes.clone());
                home_fqns = Some(fqns);
            } else {
                assert_ne!(Some(&bytes), home_bytes.as_ref());
                assert_ne!(Some(&fqns), home_fqns.as_ref());
            }
            assert!(bytes.starts_with(b"mizar-resolve/source-theorem-module-semantics/v1\0"));
            if actual_module == module {
                assert!(bytes.starts_with(b"mizar-resolve/source-theorem-module-semantics/v1\0\x03\0\0\0\0\0\0\0pkg\x04\0\0\0\0\0\0\0main"));
            }
            let mut rest = &bytes[b"mizar-resolve/source-theorem-module-semantics/v1\0".len()..];
            let number = |input: &mut &[u8]| -> usize {
                let (word, tail) = input.split_at(8);
                *input = tail;
                usize::try_from(u64::from_le_bytes(word.try_into().unwrap())).unwrap()
            };
            let string = |input: &mut &[u8]| -> String {
                let length = number(input);
                let (value, tail) = input.split_at(length);
                *input = tail;
                String::from_utf8(value.to_vec()).unwrap()
            };
            let path = |input: &mut &[u8]| -> Vec<u32> {
                (0..number(input)).map(|_| u32::try_from(number(input)).unwrap()).collect()
            };
            assert_eq!(string(&mut rest), actual_module.package().as_str());
            assert_eq!(string(&mut rest), actual_module.path().as_str());
            assert_eq!(number(&mut rest), expected.0.nodes().root().index());
            assert_eq!(number(&mut rest), expected.0.nodes().len());
            let mut seen = Vec::new();
            for _ in 0..expected.0.nodes().len() {
                let id = number(&mut rest);
                let (_, row) = expected.0.nodes().iter().find(|(key, _)| key.index() == id).unwrap();
                seen.push(id);
                let tag = number(&mut rest);
                assert_eq!(tag, row.kind().syntax_kind() as usize);
                match row.kind() {
                    SurfaceNodeKind::Root => assert_eq!(tag, 1),
                    SurfaceNodeKind::TheoremItem => assert_eq!(tag, 96),
                    SurfaceNodeKind::QuantifiedFormula(mizar_syntax::SurfaceQuantifierKind::Universal) => assert_eq!(tag, 55),
                    SurfaceNodeKind::Token(token) => {
                        let token_tag = number(&mut rest);
                        assert_eq!(token_tag, token.kind.syntax_kind() as usize);
                        if token.kind == SurfaceTokenKind::Identifier { assert_eq!(token_tag, 100); }
                        assert_eq!(string(&mut rest), token.text.as_ref());
                    }
                    _ => {}
                }
                let children = (0..number(&mut rest)).map(|_| number(&mut rest)).collect::<Vec<_>>();
                assert_eq!(children, row.children().iter().map(|id| id.index()).collect::<Vec<_>>());
                let state = number(&mut rest);
                assert_eq!(state, match row.resolution() { crate::resolved_ast::NodeResolutionState::NotApplicable => 0, crate::resolved_ast::NodeResolutionState::Resolved => 1, _ => panic!("old pair state") });
                match number(&mut rest) {
                    0 => assert_eq!(row.reference_key(), None),
                    1 => assert!(matches!(row.reference_key(), Some(crate::resolved_ast::NodeReferenceKey::Name(key)) if key.index() == number(&mut rest))),
                    2 => assert!(matches!(row.reference_key(), Some(crate::resolved_ast::NodeReferenceKey::Label(key)) if key.index() == number(&mut rest))),
                    tag => panic!("unexpected reference tag {tag}"),
                }
                assert_eq!(path(&mut rest), row.origin().structural_path());
            }
            assert_eq!(seen, expected.0.nodes().iter().map(|(id, _)| id.index()).collect::<Vec<_>>());
            assert_eq!(number(&mut rest), expected.0.name_refs().len());
            let mut seen = Vec::new();
            for _ in 0..expected.0.name_refs().len() {
                let id = number(&mut rest);
                let (_, row) = expected.0.name_refs().iter().find(|(key, _)| key.index() == id).unwrap();
                seen.push(id);
                let crate::resolved_ast::NameResolution::ResolvedBuiltin(target) = row.resolution() else { panic!("old builtin") };
                assert_eq!(number(&mut rest), row.site().node().index());
                assert_eq!(string(&mut rest), row.site().spelling());
                assert_eq!(string(&mut rest), target.builtin().as_str());
                assert_eq!(string(&mut rest), target.spelling());
                assert_eq!(path(&mut rest), row.origin().structural_path());
            }
            assert_eq!(seen, expected.0.name_refs().iter().map(|(id, _)| id.index()).collect::<Vec<_>>());
            assert_eq!(number(&mut rest), expected.0.label_refs().len());
            let mut seen = Vec::new();
            for _ in 0..expected.0.label_refs().len() {
                let id = number(&mut rest);
                let (_, row) = expected.0.label_refs().iter().find(|(key, _)| key.index() == id).unwrap();
                seen.push(id);
                let LabelResolution::Resolved(target) = row.resolution() else { panic!("old label") };
                assert_eq!(number(&mut rest), row.site().node().index());
                assert_eq!(string(&mut rest), row.site().spelling());
                assert_eq!(string(&mut rest), target.origin().as_str());
                assert_eq!(path(&mut rest), row.origin().structural_path());
            }
            assert_eq!(seen, expected.0.label_refs().iter().map(|(id, _)| id.index()).collect::<Vec<_>>());
            assert_eq!(number(&mut rest), expected.1.symbols().len());
            let mut seen = Vec::new();
            for _ in 0..expected.1.symbols().len() {
                let fqn = string(&mut rest);
                let row = expected.1.symbols().iter().find(|row| row.symbol().fqn().as_str() == fqn).unwrap();
                seen.push(fqn);
                assert_eq!(number(&mut rest), usize::from(row.kind() == crate::env::SymbolKind::Lemma));
                assert_eq!(number(&mut rest), usize::from(row.visibility() == Visibility::Public));
                assert_eq!(number(&mut rest), usize::from(row.export_status() == ExportStatus::Exported));
                assert_eq!(string(&mut rest), row.namespace().as_str());
                assert_eq!(string(&mut rest), row.primary_spelling());
                assert_eq!(number(&mut rest), row.contribution().index());
                let Some(crate::env::SignatureShell::Opaque { schema, payload }) = row.signature() else { panic!("old signature") };
                assert_eq!(string(&mut rest), *schema);
                assert_eq!(string(&mut rest), *payload);
                if row.visibility() == Visibility::Public {
                    assert_eq!(schema, "source-theorem-statement-tokens-v1");
                    assert_eq!(payload, if row.primary_spelling() == "Alpha" { "103:1:0102:1:=103:2:12" } else if row.primary_spelling().starts_with('T') { "103:1:0102:1:=103:1:0" } else { quantified });
                } else { assert_eq!(schema, "parser-signature-v1"); }
                assert_eq!(path(&mut rest), row.origin().structural_path());
            }
            assert_eq!(seen, expected.1.symbols().iter().map(|row| row.symbol().fqn().as_str().to_owned()).collect::<Vec<_>>());
            assert_eq!(number(&mut rest), expected.1.labels().len());
            let mut seen = Vec::new();
            for _ in 0..expected.1.labels().len() {
                let key = string(&mut rest);
                let row = expected.1.labels().iter().find(|row| row.origin_path().as_str() == key).unwrap();
                seen.push(key);
                assert_eq!(number(&mut rest), usize::from(row.visibility() == Visibility::Public));
                assert_eq!(number(&mut rest), usize::from(row.export_status() == ExportStatus::Exported));
                assert_eq!(string(&mut rest), row.namespace().as_str());
                assert_eq!(string(&mut rest), row.primary_spelling());
                assert_eq!(number(&mut rest), row.contribution().index());
                assert_eq!(path(&mut rest), row.origin().structural_path());
            }
            assert_eq!(seen, expected.1.labels().iter().map(|row| row.origin_path().as_str().to_owned()).collect::<Vec<_>>());
            assert_eq!(number(&mut rest), expected.1.definitions().len());
            let mut seen = Vec::new();
            for _ in 0..expected.1.definitions().len() {
                let id = number(&mut rest);
                let row = expected.1.definitions().iter().find(|row| row.id().index() == id).unwrap();
                seen.push(id);
                assert_eq!(string(&mut rest), row.symbol().fqn().as_str());
                assert_eq!(number(&mut rest), usize::from(row.kind() == crate::env::DefinitionKind::Lemma));
                assert_eq!(number(&mut rest), usize::from(row.visibility() == Visibility::Public));
                assert_eq!(number(&mut rest), row.contribution().index());
                let Some(crate::env::SignatureShell::Opaque { schema, payload }) = row.signature() else { panic!("old definition signature") };
                assert_eq!(string(&mut rest), *schema);
                assert_eq!(string(&mut rest), *payload);
                assert_eq!(path(&mut rest), row.origin().structural_path());
                let dependencies = (0..number(&mut rest)).map(|_| number(&mut rest)).collect::<Vec<_>>();
                assert_eq!(dependencies, row.dependencies().iter().map(|key| key.index()).collect::<Vec<_>>());
            }
            assert_eq!(seen, expected.1.definitions().iter().map(|row| row.id().index()).collect::<Vec<_>>());
            assert_eq!(number(&mut rest), expected.1.declaration_dependencies().len());
            let mut seen = Vec::new();
            for _ in 0..expected.1.declaration_dependencies().len() {
                let id = number(&mut rest);
                let row = expected.1.declaration_dependencies().iter().find(|row| row.id().index() == id).unwrap();
                seen.push(id);
                let (crate::env::DependencyEndpoint::Symbol(owner), crate::env::DependencyEndpoint::Label(target)) = (row.source(), row.target()) else { panic!("old citation") };
                assert_eq!(string(&mut rest), owner.fqn().as_str());
                assert_eq!(string(&mut rest), target.as_str());
                assert_eq!(number(&mut rest), row.contribution().index());
                assert_eq!(row.kind(), crate::env::DeclarationDependencyKind::LabelCitation);
            }
            assert_eq!(seen, expected.1.declaration_dependencies().iter().map(|row| row.id().index()).collect::<Vec<_>>());
            assert_eq!(number(&mut rest), expected.1.contributions().iter().count());
            let mut seen = Vec::new();
            for _ in 0..expected.1.contributions().iter().count() {
                let id = number(&mut rest);
                let row = expected.1.contributions().iter().find(|row| row.id().index() == id).unwrap();
                seen.push(id);
                let effects = row.effects();
                let symbols = (0..number(&mut rest)).map(|_| string(&mut rest)).collect::<Vec<_>>();
                let definitions = (0..number(&mut rest)).map(|_| number(&mut rest)).collect::<Vec<_>>();
                let labels = (0..number(&mut rest)).map(|_| string(&mut rest)).collect::<Vec<_>>();
                let dependencies = (0..number(&mut rest)).map(|_| number(&mut rest)).collect::<Vec<_>>();
                assert_eq!(symbols, effects.symbols().iter().map(|key| key.fqn().as_str().to_owned()).collect::<Vec<_>>());
                assert_eq!(definitions, effects.definitions().iter().map(|key| key.index()).collect::<Vec<_>>());
                assert_eq!(labels, effects.labels().iter().map(|key| key.as_str().to_owned()).collect::<Vec<_>>());
                assert_eq!(dependencies, effects.declaration_dependencies().iter().map(|key| key.index()).collect::<Vec<_>>());
                assert!(matches!(row.kind(), ContributionKind::LocalSource { source_id } if *source_id == ast.source_id));
            }
            assert_eq!(seen, expected.1.contributions().iter().map(|row| row.id().index()).collect::<Vec<_>>());
            assert!(rest.is_empty());
            if let Some(storage) = crate::symbols::source_theorem_module_candidates_canonical_bytes(&ast, &actual_module).unwrap() {
                assert_eq!(crate::symbols::source_theorem_module_candidates_from_canonical_bytes(&storage, ast.source_id, &actual_module), Some(expected.clone()));
            }
            let rebound_id = distinct_source_ids().1;
            assert_ne!(rebound_id, ast.source_id);
            let rebound = SurfaceAst::from_canonical_bytes(&ast.canonical_bytes().unwrap(), rebound_id).unwrap();
            let rebound_shells = crate::declarations::DeclarationShellCollector::new(&rebound, &actual_module).collect();
            let rebound_collected = crate::symbols::SignatureProjectionExtractor::new(&rebound, &rebound_shells, NamespacePath::new(actual_module.path().as_str())).collect(&actual_module);
            assert!(rebound_collected.diagnostics().is_empty());
            let rebound_arena = SurfaceResolvedArena::lower(&rebound, &actual_module).unwrap();
            let rebound_expected = crate::symbols::source_theorem_module_candidates(&rebound, &rebound_arena, rebound_collected.env()).unwrap().unwrap();
            assert_ne!(rebound_expected, expected);
            let (rebound_resolved, rebound_env, rebound_bytes) = crate::symbols::source_theorem_module_semantic_payload(&rebound, &actual_module).unwrap().unwrap();
            assert_eq!((rebound_resolved, rebound_env), rebound_expected);
            assert_eq!(rebound_bytes, bytes);
        }
        assert_eq!((ast, module, original, arena), before);
    }
}

#[test]
fn source_theorem_module_semantic_payload_preserves_errors_and_participation() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    for text in [
        fixture.replace("by PrivT1", "by Missing"),
        fixture.replace("by PrivT1", "by main.PrivT1"),
        format!("{fixture}\nreserve Y for set;\n"),
        format!("{fixture}\ntheorem Plain: 0 = 0;\n"),
        fixture.replace("thus X = X;", "thus Y = X;"),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), module.clone(), env.clone(), arena.clone());
        let old = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env);
        let new = crate::symbols::source_theorem_module_semantic_payload(&ast, &module);
        if text.contains("thus Y = X;") {
            assert_eq!(old.as_ref().unwrap_err(), "UnresolvedReference");
            assert_eq!(new.as_ref().unwrap_err(), old.as_ref().unwrap_err());
            let oversized = module_id(&"p".repeat(32 * 1024 * 1024), "main");
            assert_eq!(
                crate::symbols::source_theorem_module_semantic_payload(&ast, &oversized).unwrap(),
                None
            );
        } else {
            assert_eq!(old, Ok(None));
            assert_eq!(new, Ok(None));
        }
        assert_eq!((ast, module, env, arena), before);
    }
    // Negative only: genuine parsed nodes with the second same-width owner restored.
    let duplicate = include_str!(
        "../../../../tests/miz/fail/resolve/fail_resolve_duplicate_theorem_symbol_001.miz"
    );
    let collision_free = duplicate.replacen("\ntheorem Clash", "\ntheorem Other", 1);
    let (ast, module, _, _, _) = parsed_private_theorem_fixture(&collision_free);
    let mut builder = SurfaceAstBuilder::new(ast.source_id);
    let mut rebuilt = Vec::new();
    let mut replacements = 0;
    for node in ast.node_views() {
        let children = node
            .children()
            .iter()
            .map(|id| rebuilt[id.index()])
            .collect::<Vec<_>>();
        let id = if let Some(token) = node.as_token() {
            if token.text.as_ref() == "Other" {
                replacements += 1;
                builder.add_token(token.kind, "Clash", node.range())
            } else {
                builder.add_token(token.kind, token.text.clone(), node.range())
            }
        } else {
            builder.add_node(node.kind().clone(), node.range(), children)
        };
        rebuilt.push(id);
    }
    assert_eq!(replacements, 1);
    let negative = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
    let before = (negative.clone(), module.clone());
    let shells = crate::declarations::DeclarationShellCollector::new(&negative, &module).collect();
    let collected = crate::symbols::SignatureProjectionExtractor::new(
        &negative,
        &shells,
        NamespacePath::new(module.path().as_str()),
    )
    .collect(&module);
    assert!(!collected.diagnostics().is_empty());
    assert_eq!(
        crate::symbols::source_theorem_module_semantic_payload(&negative, &module).unwrap(),
        None
    );
    assert_eq!((negative, module), before);
    let (base_ast, module, _, base_env, base_arena) = parsed_private_theorem_fixture(fixture);
    let baseline =
        crate::symbols::source_theorem_module_candidates(&base_ast, &base_arena, &base_env)
            .unwrap()
            .unwrap();
    let baseline_owner = baseline
        .1
        .symbols()
        .iter()
        .find(|row| row.primary_spelling() == "UsePriv1")
        .unwrap();
    assert_eq!(baseline_owner.kind(), crate::env::SymbolKind::Theorem);
    assert_eq!(baseline_owner.visibility(), Visibility::Public);
    let baseline_bytes = crate::symbols::source_theorem_module_semantic_payload(&base_ast, &module)
        .unwrap()
        .unwrap()
        .2;
    for text in [
        fixture.replace("proof\n", "proof\n :: 日本語\n"),
        fixture.replace("X = X", "X  =  X"),
        format!("\u{feff}{}", fixture.replace('\n', "\r\n")),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let old = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env)
            .unwrap()
            .unwrap();
        let (resolved, symbols, bytes) =
            crate::symbols::source_theorem_module_semantic_payload(&ast, &module)
                .unwrap()
                .unwrap();
        assert_eq!((resolved, symbols), old);
        assert_eq!(bytes, baseline_bytes);
    }
    for (case, text) in [
        ("owner", fixture.replace("PrivT1", "PrivT2")),
        (
            "role",
            fixture.replace("theorem UsePriv1", "lemma UsePriv1"),
        ),
        (
            "visibility",
            fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"),
        ),
        ("binder", fixture.replace('X', "Y")),
        (
            "proof",
            fixture
                .replace("let X be set;", "let Y be set;")
                .replace("thus X = X", "thus Y = Y"),
        ),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let old = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env)
            .unwrap()
            .unwrap();
        let use_owner = old
            .1
            .symbols()
            .iter()
            .find(|row| row.primary_spelling() == "UsePriv1")
            .unwrap();
        match case {
            "owner" => assert!(
                old.1
                    .labels()
                    .iter()
                    .any(|row| row.primary_spelling() == "PrivT2")
            ),
            "role" => assert_eq!(use_owner.kind(), crate::env::SymbolKind::Lemma),
            "visibility" => assert_eq!(use_owner.visibility(), Visibility::Private),
            "binder" | "proof" => assert!(old.0.nodes().iter().any(|(_, row)| matches!(
                row.kind(), SurfaceNodeKind::Token(token)
                    if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == "Y"
            ))),
            _ => unreachable!(),
        }
        let (resolved, symbols, bytes) =
            crate::symbols::source_theorem_module_semantic_payload(&ast, &module)
                .unwrap()
                .unwrap();
        assert_eq!((resolved, symbols), old);
        assert_ne!(bytes, baseline_bytes, "{case}");
    }
    let alpha = "theorem Alpha: 0 = 0\nproof\n thus 0 = 0;\nend;\n";
    let beta = "theorem Beta: 0 = 0\nproof\n thus 0 = 0;\nend;\n";
    let citing =
        format!("{alpha}{beta}theorem Use: 0 = 0\nproof\n thus 0 = 0 by Alpha, Beta;\nend;\n");
    for (left, right, case) in [
        (
            alpha.to_owned(),
            alpha.replace("0 = 0", "0 = 12"),
            "numeral",
        ),
        (
            format!("{alpha}{beta}"),
            format!("{beta}{alpha}"),
            "declaration order",
        ),
        (
            citing.clone(),
            citing.replace("by Alpha, Beta", "by Beta, Alpha"),
            "citation order",
        ),
    ] {
        let mut pairs = Vec::new();
        let mut streams = Vec::new();
        for text in [left, right] {
            let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
            let old = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env)
                .unwrap()
                .unwrap();
            let (resolved, symbols, bytes) =
                crate::symbols::source_theorem_module_semantic_payload(&ast, &module)
                    .unwrap()
                    .unwrap();
            assert_eq!((resolved, symbols), old);
            pairs.push(old);
            streams.push(bytes);
        }
        match case {
            "numeral" => assert_ne!(
                pairs[0].1.symbols().iter().next().unwrap().signature(),
                pairs[1].1.symbols().iter().next().unwrap().signature()
            ),
            "declaration order" => {
                for (pair, expected_id) in pairs.iter().zip([0, 1]) {
                    let (_, env) = pair;
                    let owner = env
                        .symbols()
                        .iter()
                        .find(|row| row.primary_spelling() == "Alpha")
                        .unwrap();
                    let definition = env.definitions().by_symbol(owner.symbol()).unwrap();
                    assert_eq!(definition.id().index(), expected_id);
                }
            }
            "citation order" => {
                for (pair, names) in pairs.iter().zip([["Alpha", "Beta"], ["Beta", "Alpha"]]) {
                    let actual = pair
                        .0
                        .label_refs()
                        .iter()
                        .map(|(_, row)| row.site().spelling())
                        .collect::<Vec<_>>();
                    assert_eq!(actual, names);
                }
                assert_ne!(
                    pairs[0].1.declaration_dependencies(),
                    pairs[1].1.declaration_dependencies()
                );
            }
            _ => unreachable!(),
        }
        assert_ne!(streams[0], streams[1], "{case}");
    }
}

#[test]
fn source_public_theorem_export_candidates_preserve_real_surface_and_identity() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let identity = mizar_artifact::module_summary::ModuleSummaryIdentity {
        package_id: "pkg".to_owned(),
        package_version: Some("1.2.3".to_owned()),
        lockfile_identity: Some("lock:source-test".to_owned()),
        module_path: "main".to_owned(),
        language_edition: "2025".to_owned(),
    };
    let quantified = "theorem UsePriv1 : for X being set holds X = X";
    let statuses = include_str!(
        "../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz"
    );
    let mixed = "lemma Zed: 12 = 0\nproof\n  thus 12 = 0;\nend;\ntheorem Alpha: 0 = 12\nproof\n  thus 0 = 12 by Zed, Zed;\nend;\nprivate theorem Hidden: 0 = 0\nproof\n  thus 0 = 0;\nend;\n";
    let schema = mizar_artifact::module_summary::current_schema_version();
    let mut baseline = None;
    let mut baseline_source = None;
    for case in 0..13 {
        let text = match case {
            12 => fixture.replacen("private theorem", "public theorem", 1),
            1 => fixture.replace("theorem UsePriv1", "lemma UsePriv1"),
            2 => fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"),
            3 => mixed.to_owned(),
            4 => statuses.to_owned(),
            5 => fixture.replace("by PrivT1;", "by PrivT1, PrivT1;"),
            6 => format!(
                ":: λ\n{}",
                fixture.replace("holds X = X", "holds\n X  =  X :: trivia\n")
            ),
            7 => fixture.replace("holds X = X", "holds X <> X"),
            8 => statuses.replace("open theorem", "assumed theorem"),
            _ => fixture.to_owned(),
        };
        let expected = match case {
            12 => vec![
                ("PrivT1", "theorem PrivT1 : for X being set holds X = X"),
                ("UsePriv1", quantified),
            ],
            1 => vec![("UsePriv1", "lemma UsePriv1 : for X being set holds X = X")],
            2 => vec![],
            3 => vec![
                ("Zed", "lemma Zed : 12 = 0"),
                ("Alpha", "theorem Alpha : 0 = 12"),
            ],
            4 => vec![
                (
                    "OpenT1",
                    "open theorem OpenT1 : for X being set holds X = X",
                ),
                ("AxT1", "assumed theorem AxT1 : for X being set holds X = X"),
            ],
            8 => vec![
                (
                    "OpenT1",
                    "assumed theorem OpenT1 : for X being set holds X = X",
                ),
                ("AxT1", "assumed theorem AxT1 : for X being set holds X = X"),
            ],
            7 => vec![(
                "UsePriv1",
                "theorem UsePriv1 : for X being set holds X <> X",
            )],
            _ => vec![("UsePriv1", quantified)],
        };
        let (package, path) = match case {
            9 => ("other-package", "main"),
            10 => ("pkg", "Nested.Main"),
            _ => ("pkg", "main"),
        };
        let (mut ast, module, namespace, env, arena) = parsed_private_theorem_fixture(&text);
        if case == 11 {
            let root = std::env::temp_dir()
                .join(format!("mizar-export-relocation-{}", std::process::id()));
            let path = root.join("src/main.miz");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &text).unwrap();
            let allocator = InMemorySessionIdAllocator::new();
            let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "31".repeat(Hash::BYTE_LEN)
            ))
            .unwrap();
            let skipped = allocator.next_source_id(snapshot).unwrap();
            let output = mizar_frontend::orchestration::Frontend::new(
                mizar_frontend::source::FrontendSourceLoader::new(
                    mizar_session::DiskSourceLoader::new(&root),
                ),
                NoImportedSummaries,
                mizar_frontend::parsing::MizarParserSeam,
            )
            .run(
                mizar_frontend::source::SourceUnitRequest {
                    snapshot,
                    input: mizar_session::SourceInput {
                        package_id: PackageId::new("pkg"),
                        module_path: ModulePath::new("main"),
                        normalized_path: mizar_session::normalize_path(&root, &path).unwrap(),
                        edition: mizar_session::Edition::new("2025"),
                        origin: mizar_session::SourceOriginInput::Disk { path },
                    },
                },
                &allocator,
            )
            .unwrap();
            std::fs::remove_dir_all(root).unwrap();
            assert!(output.diagnostics.is_empty());
            let relocated = output.ast.unwrap();
            assert_ne!(relocated.source_id, skipped);
            assert_ne!(relocated.source_id, ast.source_id);
            ast = relocated;
        }
        // Alternate package/path are honest supplied metadata with real recollection.
        let (module, namespace, env, arena) = if matches!(case, 9..=11) {
            let module = module_id(package, path);
            let namespace = NamespacePath::new(path);
            let shells =
                crate::declarations::DeclarationShellCollector::new(&ast, &module).collect();
            let env =
                crate::symbols::SignatureProjectionExtractor::new(&ast, &shells, namespace.clone())
                    .collect(&module)
                    .into_env();
            let arena = SurfaceResolvedArena::lower(&ast, &module).unwrap();
            (module, namespace, env, arena)
        } else {
            (module, namespace, env, arena)
        };
        let identity = mizar_artifact::module_summary::ModuleSummaryIdentity {
            package_id: package.to_owned(),
            module_path: path.to_owned(),
            ..identity.clone()
        };
        let before = (ast.clone(), arena.clone(), env.clone(), identity.clone());
        let formulas = source_public_theorem_formula_candidates(&ast, &arena, &env)
            .unwrap()
            .unwrap();
        assert_eq!(formulas.len(), expected.len(), "{case}");
        let mut expected_rows = Vec::new();
        for (name, header) in expected {
            let kind = if header.starts_with("lemma ") {
                "lemma"
            } else {
                "theorem"
            };
            let owner = env
                .symbols()
                .iter()
                .find(|owner| owner.primary_spelling() == name)
                .unwrap();
            assert_eq!(owner.symbol().module(), &module);
            assert_eq!(owner.namespace(), &namespace);
            assert_eq!(namespace.as_str(), path);
            assert_eq!(owner.visibility(), Visibility::Public);
            assert_eq!(owner.export_status(), ExportStatus::Exported);
            let expected_kind = match kind {
                "lemma" => crate::env::SymbolKind::Lemma,
                _ => crate::env::SymbolKind::Theorem,
            };
            assert_eq!(owner.kind(), expected_kind);
            let formula = ast.node_view(formulas[owner.symbol()]).unwrap();
            assert!(formula.as_formula_expression().is_some());
            // Expected byte boundaries come from the literal source, not a row traversal.
            let prefix = format!("{}:", header.split(" : ").next().unwrap());
            let start = text.find(&prefix).unwrap();
            let end = if header.starts_with("open ") || header.starts_with("assumed ") {
                start + text[start..].find(';').unwrap() + 1
            } else {
                start + text[start..].find("end;").unwrap() + 4
            };
            assert_eq!(
                owner.origin().anchor(),
                &SourceAnchor::Range(SourceRange {
                    source_id: ast.source_id,
                    start,
                    end
                })
            );
            assert!(formula.range().start > start && formula.range().end < end);
            let fqn = owner.symbol().fqn().as_str();
            let symbol_json = mizar_artifact::store::CanonicalJson::Object(
                [
                    ("origin_id", fqn),
                    ("fully_qualified_name", fqn),
                    ("visibility", "public"),
                    ("declaration_kind", kind),
                    ("rendered_signature", header),
                ]
                .into_iter()
                .map(|(k, v)| (k.into(), mizar_artifact::store::CanonicalJson::string(v)))
                .chain([
                    (
                        "namespace_path".to_owned(),
                        mizar_artifact::store::CanonicalJson::array(
                            path.split('.')
                                .map(mizar_artifact::store::CanonicalJson::string),
                        ),
                    ),
                    (
                        "proof_status".to_owned(),
                        mizar_artifact::store::CanonicalJson::Null,
                    ),
                ])
                .collect(),
            );
            let module_json = mizar_artifact::store::CanonicalJson::Object(
                [
                    ("package_id", package),
                    ("package_version", "1.2.3"),
                    ("lockfile_identity", "lock:source-test"),
                    ("module_path", path),
                    ("language_edition", "2025"),
                ]
                .into_iter()
                .map(|(k, v)| (k.into(), mizar_artifact::store::CanonicalJson::string(v)))
                .collect(),
            );
            let projection = mizar_artifact::store::CanonicalJson::object([
                ("module", module_json),
                ("symbol", symbol_json),
            ])
            .unwrap();
            let fingerprint = mizar_artifact::store::CanonicalHashDomain::new(
                mizar_artifact::store::HashClass::Interface,
                mizar_artifact::module_summary::MODULE_SUMMARY_SCHEMA_FAMILY,
                schema,
            )
            .hash(&projection, &[]);
            expected_rows.push(mizar_artifact::module_summary::ExportedSymbolSummary {
                origin_id: fqn.to_owned(),
                fully_qualified_name: fqn.to_owned(),
                namespace_path: path.split('.').map(str::to_owned).collect(),
                visibility: "public".to_owned(),
                declaration_kind: kind.to_owned(),
                source_range: mizar_artifact::module_summary::SourceRangeSummary {
                    start_byte: start as u64,
                    end_byte: end as u64,
                },
                rendered_signature: header.to_owned(),
                interface_fingerprint: fingerprint,
                proof_status: None,
            });
        }
        let rows =
            crate::symbols::source_public_theorem_export_candidates(&ast, &arena, &env, &identity)
                .unwrap()
                .unwrap();
        assert_eq!(rows, expected_rows, "{case}");
        assert_eq!(
            crate::symbols::source_public_theorem_export_candidates(&ast, &arena, &env, &identity)
                .unwrap(),
            Some(rows.clone())
        );
        if case == 0 {
            baseline = Some(rows.clone());
            baseline_source = Some(ast.source_id);
        }
        if case == 11 {
            assert_eq!(&rows, &baseline.as_ref().unwrap()[..1]);
            assert_ne!(ast.source_id, baseline_source.unwrap());
        }
        if matches!(case, 9 | 10) {
            assert_ne!(
                rows[0].interface_fingerprint,
                baseline.as_ref().unwrap()[0].interface_fingerprint
            );
        }
        if matches!(case, 5..=7) {
            let original = &baseline.as_ref().unwrap()[0];
            assert_ne!(rows[0].source_range, original.source_range);
            if case == 7 {
                assert_ne!(rows[0].rendered_signature, original.rendered_signature);
                assert_ne!(
                    rows[0].interface_fingerprint,
                    original.interface_fingerprint
                );
            } else {
                let mut relocated = rows[0].clone();
                relocated.source_range = original.source_range;
                assert_eq!(&relocated, original);
            }
        }
        if case == 4 || case == 8 {
            let open = rows
                .iter()
                .find(|row| row.rendered_signature.contains("OpenT1"))
                .unwrap();
            let stored = baseline.as_mut().unwrap();
            if case == 4 {
                stored.push(open.clone());
            } else {
                assert_ne!(open.rendered_signature, stored[1].rendered_signature);
                assert_ne!(open.interface_fingerprint, stored[1].interface_fingerprint);
            }
        }
        for field in 0..3 {
            let mut supplied = identity.clone();
            match field {
                0 => supplied.package_version = Some("2.0.0".to_owned()),
                1 => supplied.lockfile_identity = Some("lock:other".to_owned()),
                2 => supplied.language_edition = "2027".to_owned(),
                _ => unreachable!(),
            }
            let changed = crate::symbols::source_public_theorem_export_candidates(
                &ast, &arena, &env, &supplied,
            )
            .unwrap()
            .unwrap();
            assert_eq!(changed.len(), rows.len());
            for (actual, original) in changed.iter().zip(&rows) {
                assert_ne!(actual.interface_fingerprint, original.interface_fingerprint);
                let mut without_hash = actual.clone();
                without_hash.interface_fingerprint = original.interface_fingerprint;
                assert_eq!(&without_hash, original);
            }
        }
        assert_eq!((ast, arena, env, identity.clone()), before);
    }
}

#[test]
fn source_public_theorem_export_candidates_preserve_refusals_and_boundaries() {
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let identity = mizar_artifact::module_summary::ModuleSummaryIdentity {
        package_id: "pkg".to_owned(),
        package_version: None,
        lockfile_identity: None,
        module_path: "main".to_owned(),
        language_edition: "2025".to_owned(),
    };
    let invalid = mizar_artifact::module_summary::ModuleSummaryIdentity {
        language_edition: String::new(),
        ..identity.clone()
    };
    for text in [
        format!("{fixture}\nreserve Y for set;\n"),
        format!("{fixture}\ntheorem Plain: 0 = 0;\n"),
        fixture.replacen("private theorem", "public lemma", 1),
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone());
        let lower = source_public_theorem_formula_candidates(&ast, &arena, &env);
        assert_eq!(lower, Ok(None));
        for supplied in [&identity, &invalid] {
            assert_eq!(
                crate::symbols::source_public_theorem_export_candidates(
                    &ast, &arena, &env, supplied
                ),
                Ok(None)
            );
        }
        assert_eq!((ast, arena, env), before);
    }
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(fixture);
    let (foreign, _, _, foreign_env, foreign_arena) =
        parsed_private_theorem_fixture(&fixture.replace("UsePriv1", "Changed1"));
    let augmented = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env)
        .unwrap()
        .unwrap()
        .1;
    for (ast, arena, env) in [
        (&foreign, &arena, &env),
        (&ast, &foreign_arena, &env),
        (&ast, &arena, &foreign_env),
        (&ast, &arena, &augmented),
    ] {
        let before = (ast.clone(), arena.clone(), env.clone());
        let lower = source_public_theorem_formula_candidates(ast, arena, env).unwrap_err();
        for supplied in [&identity, &invalid] {
            assert_eq!(
                crate::symbols::source_public_theorem_export_candidates(ast, arena, env, supplied)
                    .unwrap_err(),
                lower
            );
        }
        assert_eq!((ast.clone(), arena.clone(), env.clone()), before);
    }
    // Altered tokens are negative-only, with a real valid Alpha row ordered first.
    let text = format!("theorem Alpha: 0 = 0\nproof\n thus 0 = 0;\nend;\n{fixture}");
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
    let original = source_public_theorem_formula_candidates(&ast, &arena, &env)
        .unwrap()
        .unwrap();
    let owners = original.keys().collect::<Vec<_>>();
    assert_eq!(owners.len(), 2);
    for (id, name) in owners.iter().zip(["Alpha", "UsePriv1"]) {
        assert_eq!(env.symbols().get(id).unwrap().primary_spelling(), name);
    }
    let formula = ast.node_view(original[owners[1]]).unwrap();
    let target = ast
        .node_views()
        .find(|node| {
            node.as_token()
                .is_some_and(|token| token.text.as_ref() == "X")
                && node.range().start >= formula.range().start
                && node.range().end <= formula.range().end
        })
        .unwrap()
        .id();
    for mutation in 0..3 {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut mapped = BTreeMap::new();
        for node in ast.node_views() {
            let children = node.children().iter().map(|child| mapped[child]).collect();
            let id = if let Some(token) = node.as_token() {
                let (kind, text) = match (node.id() == target, mutation) {
                    (true, 0) => (SurfaceTokenKind::Unknown, token.text.clone()),
                    (true, 1) => (token.kind, "".into()),
                    _ => (token.kind, token.text.clone()),
                };
                if node.id() == target && mutation == 2 {
                    builder.add_recovered_token(kind, text, node.range())
                } else {
                    builder.add_token(kind, text, node.range())
                }
            } else {
                builder.add_node(node.kind().clone(), node.range(), children)
            };
            mapped.insert(node.id(), id);
        }
        let rebuilt = builder.finish(Some(mapped[&ast.root().unwrap()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&rebuilt, &module).collect();
        let env =
            crate::symbols::SignatureProjectionExtractor::new(&rebuilt, &shells, namespace.clone())
                .collect(&module)
                .into_env();
        let arena = SurfaceResolvedArena::lower(&rebuilt, &module).unwrap();
        let before = (rebuilt.clone(), arena.clone(), env.clone());
        let identities = (identity.clone(), invalid.clone());
        let lower = source_public_theorem_formula_candidates(&rebuilt, &arena, &env);
        if mutation == 2 {
            assert!(lower.is_err());
            for supplied in [&identity, &invalid] {
                assert_eq!(
                    crate::symbols::source_public_theorem_export_candidates(
                        &rebuilt, &arena, &env, supplied
                    )
                    .unwrap_err(),
                    lower.clone().unwrap_err()
                );
            }
        } else {
            let formulas = lower.unwrap().unwrap();
            assert_eq!(formulas.keys().collect::<Vec<_>>(), owners);
            assert_eq!(
                crate::symbols::source_public_theorem_export_candidates(
                    &rebuilt, &arena, &env, &identity
                ),
                Ok(None)
            );
        }
        assert_eq!((rebuilt, arena, env), before);
        assert_eq!((identity.clone(), invalid.clone()), identities);
    }
    for text in [
        fixture.to_owned(),
        fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"),
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), arena.clone(), env.clone(), identity.clone());
        let lower = source_public_theorem_formula_candidates(&ast, &arena, &env)
            .unwrap()
            .unwrap();
        assert_eq!(
            lower.len(),
            usize::from(!text.contains("private theorem UsePriv1"))
        );
        for field in 0..7 {
            let mut supplied = identity.clone();
            match field {
                0 => supplied.package_id = String::new(),
                1 => supplied.module_path = String::new(),
                2 => supplied.language_edition = String::new(),
                3 => supplied.package_version = Some(String::new()),
                4 => supplied.lockfile_identity = Some(String::new()),
                5 => supplied.package_id = "wrong-package".to_owned(),
                6 => supplied.module_path = "wrong.path".to_owned(),
                _ => unreachable!(),
            }
            let result = crate::symbols::source_public_theorem_export_candidates(
                &ast, &arena, &env, &supplied,
            )
            .unwrap_err();
            if field < 5 {
                assert_eq!(result, supplied.canonical_json().unwrap_err().to_string());
            } else {
                assert_eq!(result, "export identity does not match source module");
            }
        }
        assert_eq!((ast, arena, env, identity.clone()), before);
    }
}

#[test]
fn source_theorem_module_summary_candidate_preserves_real_rows_and_hashes() {
    use mizar_artifact::{
        module_summary::*,
        store::{CanonicalHashDomain, CanonicalJson as Json, HashClass},
    };
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, hash_text, normalize_path,
    };
    let simple = "theorem Base: 0 = 0\nproof\n thus 0 = 0;\nend;\n";
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let statuses = include_str!(
        "../../../../tests/miz/pass/theorems/pass_proof_verification_theorem_status_open_assumed_001.miz"
    );
    let mut baseline = None;
    for case in 0..13 {
        let text = match case {
            1 => format!(":: λ relocation\n{simple}"),
            2 => simple.replace(" thus 0 = 0;", " thus 0 = 0;\n thus 0 = 0;"),
            3 => simple.replacen("0 = 0", "0 = 1", 1),
            4 => simple.replace("Base", "Changed"),
            5 => simple.replace("theorem", "lemma"),
            6 => fixture.to_owned(),
            7 => fixture.replace("\ntheorem UsePriv1", "\nprivate theorem UsePriv1"),
            8 => statuses.to_owned(),
            9 => String::new(),
            _ => simple.to_owned(),
        };
        let (package, module_path) = match case {
            10 => ("other-package", "main"),
            11 => ("pkg", "Nested.Main"),
            _ => ("pkg", "main"),
        };
        let root = std::env::temp_dir().join(format!(
            "mizar-summary-positive-{}-{case}",
            std::process::id()
        ));
        let path = root.join(if case == 12 {
            "src/relocated/source.miz"
        } else {
            "src/main.miz"
        });
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "31".repeat(Hash::BYTE_LEN)
        ))
        .unwrap();
        let allocator = InMemorySessionIdAllocator::new();
        if case == 12 {
            allocator.next_source_id(snapshot).unwrap();
        }
        let frontend = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
            NoImportedSummaries,
            MizarParserSeam,
        )
        .run(
            mizar_frontend::source::SourceUnitRequest {
                snapshot,
                input: SourceInput {
                    package_id: PackageId::new(package),
                    module_path: ModulePath::new(module_path),
                    normalized_path: normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2025"),
                    origin: SourceOriginInput::Disk { path },
                },
            },
            &allocator,
        )
        .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        assert!(
            frontend.diagnostics.is_empty(),
            "{case}: {:?}",
            frontend.diagnostics
        );
        let ast = frontend.ast.as_ref().unwrap();
        let module = module_id(package, module_path);
        let shells = crate::declarations::DeclarationShellCollector::new(ast, &module).collect();
        let collected = crate::symbols::SignatureProjectionExtractor::new(
            ast,
            &shells,
            NamespacePath::new(module_path),
        )
        .collect(&module);
        assert!(collected.diagnostics().is_empty());
        let identity = ModuleSummaryIdentity {
            package_id: package.to_owned(),
            package_version: Some("1.2.3".to_owned()),
            lockfile_identity: Some("lock:source-test".to_owned()),
            module_path: module_path.to_owned(),
            language_edition: "2025".to_owned(),
        };
        let before = (frontend.clone(), collected.clone(), identity.clone());
        let lexical = collected
            .export_frontend_lexical_contributions(&frontend, &identity)
            .unwrap();
        assert!(lexical.is_empty());
        let locals = frontend.tokens.local_declarations();
        assert!(locals.user_symbols.is_empty() && locals.operator_declarations.is_empty());
        assert!(frontend.preprocessed.import_stubs.is_empty());
        let arena = SurfaceResolvedArena::lower(ast, &module).unwrap();
        let env = collected.env();
        let semantic = crate::resolved_ast::source_theorem_resolved_ast(ast, &arena, env)
            .unwrap()
            .unwrap();
        let imports = semantic.imports();
        assert!(imports.imports().next().is_none() && imports.exports().next().is_none());
        assert!(imports.canonical_import_modules().is_empty());
        assert!(env.imports().is_empty() && env.exports().is_empty() && env.overloads().is_empty());
        assert!(env.registrations().is_empty() && env.lexical_summaries().is_empty());
        assert!(env.namespace_graph().is_empty() && env.module_summaries().is_empty());
        let symbols =
            crate::symbols::source_public_theorem_export_candidates(ast, &arena, env, &identity)
                .unwrap()
                .unwrap();
        let labels = source_public_theorem_label_candidates(ast, &arena, env)
            .unwrap()
            .unwrap();
        let summary = collected
            .source_theorem_module_summary_candidate(&frontend, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(summary.schema_version, current_schema_version());
        assert_eq!(summary.module, identity);
        assert_eq!(summary.source_hash, frontend.source.source_hash);
        assert_eq!(summary.source_hash, hash_text(&frontend.source.source_text));
        assert_eq!(summary.exported_symbols, symbols);
        assert!(
            summary
                .exported_symbols
                .iter()
                .all(|row| row.proof_status.is_none())
        );
        assert_eq!(summary.exported_labels, labels);
        assert_eq!(
            summary.lexical_summary,
            ModuleLexicalSummary {
                schema_version: "mizar-resolve/exported-lexical/v1".to_owned(),
                fingerprint: None,
                contributions: lexical
            }
        );
        assert!(summary.reexports.is_empty() && summary.dependency_interfaces.is_empty());
        assert_eq!(
            collected
                .source_theorem_module_summary_candidate(&frontend, &identity)
                .unwrap(),
            Some(summary.clone())
        );
        let json = module_summary_json(&summary).unwrap();
        assert_eq!(
            write_module_summary(&summary).unwrap(),
            mizar_artifact::store::canonical_json_bytes(&json)
        );
        assert_eq!(
            read_module_summary(
                &json,
                ModuleSummaryReadOptions {
                    artifact_path: Some("source-summary.json"),
                    expected_module: Some(&identity),
                    expected_interface_hash: Some(summary.interface_hash)
                }
            )
            .unwrap(),
            summary
        );
        if case == 0 {
            let owner = env
                .symbols()
                .iter()
                .find(|owner| owner.primary_spelling() == "Base")
                .unwrap();
            let fqn = owner.symbol().fqn().as_str();
            let module_json = Json::object([
                ("package_id", Json::string("pkg")),
                ("package_version", Json::string("1.2.3")),
                ("lockfile_identity", Json::string("lock:source-test")),
                ("module_path", Json::string("main")),
                ("language_edition", Json::string("2025")),
            ])
            .unwrap();
            let mut symbol = Json::object([
                ("origin_id", Json::string(fqn)),
                ("fully_qualified_name", Json::string(fqn)),
                ("namespace_path", Json::array([Json::string("main")])),
                ("visibility", Json::string("public")),
                ("declaration_kind", Json::string("theorem")),
                ("rendered_signature", Json::string("theorem Base : 0 = 0")),
                ("proof_status", Json::Null),
            ])
            .unwrap();
            let domain = CanonicalHashDomain::new(
                HashClass::Interface,
                MODULE_SUMMARY_SCHEMA_FAMILY,
                current_schema_version(),
            );
            let fingerprint = domain.hash(
                &Json::object([("module", module_json.clone()), ("symbol", symbol.clone())])
                    .unwrap(),
                &[],
            );
            let hash_hex = fingerprint
                .as_bytes()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            let Json::Object(fields) = &mut symbol else {
                unreachable!()
            };
            fields.insert(
                "interface_fingerprint".to_owned(),
                Json::string(format!(
                    "mizar-artifact/artifact-framed-hash-text/v1:interface:mizar-artifact/module-summary:1.0:{hash_hex}"
                )),
            );
            let label = Json::object([
                ("origin_id", Json::string(fqn)),
                ("label", Json::string("Base")),
                ("owner_fully_qualified_name", Json::string(fqn)),
                ("visibility", Json::string("public")),
                ("target_kind", Json::string("theorem")),
            ])
            .unwrap();
            let projection = Json::object([
                ("schema_version", Json::string("1.0")),
                ("module", module_json),
                ("exported_symbols", Json::array([symbol])),
                ("exported_labels", Json::array([label])),
                (
                    "lexical_summary",
                    Json::object([
                        (
                            "schema_version",
                            Json::string("mizar-resolve/exported-lexical/v1"),
                        ),
                        ("fingerprint", Json::Null),
                        ("contributions", Json::array([])),
                    ])
                    .unwrap(),
                ),
                ("reexports", Json::array([])),
                ("dependency_interfaces", Json::array([])),
            ])
            .unwrap();
            assert_eq!(summary.interface_hash, domain.hash(&projection, &[]));
            baseline = Some((
                summary.clone(),
                ast.source_id,
                frontend.source.normalized_path.clone(),
            ));
        }
        let original = &baseline.as_ref().unwrap().0;
        if matches!(case, 1 | 2 | 12) {
            assert_eq!(summary.interface_hash, original.interface_hash);
            if case == 12 {
                assert_eq!(summary.source_hash, original.source_hash);
                assert_ne!(ast.source_id, baseline.as_ref().unwrap().1);
                assert_ne!(
                    frontend.source.normalized_path,
                    baseline.as_ref().unwrap().2
                );
            } else {
                assert_ne!(summary.source_hash, original.source_hash);
            }
        }
        if matches!(case, 3..=5 | 10 | 11) {
            assert_ne!(summary.interface_hash, original.interface_hash);
        }
        if matches!(case, 7 | 9) {
            assert!(symbols.is_empty() && labels.is_empty());
        }
        for field in 0..2 {
            let mut metadata = identity.clone();
            if field == 0 {
                metadata.package_version = Some("2.0.0".to_owned());
            } else {
                metadata.lockfile_identity = Some("lock:other".to_owned());
            }
            let changed = collected
                .source_theorem_module_summary_candidate(&frontend, &metadata)
                .unwrap()
                .unwrap();
            assert_eq!(changed.module, metadata);
            assert_eq!(changed.source_hash, summary.source_hash);
            assert_ne!(changed.interface_hash, summary.interface_hash);
        }
        for field in 0..8 {
            let mut invalid = identity.clone();
            match field {
                0 => invalid.package_id.clear(),
                1 => invalid.module_path.clear(),
                2 => invalid.language_edition.clear(),
                3 => invalid.package_version = Some(String::new()),
                4 => invalid.lockfile_identity = Some(String::new()),
                5 => invalid.package_id = "wrong-package".to_owned(),
                6 => invalid.module_path = "wrong.path".to_owned(),
                7 => invalid.language_edition = "2027".to_owned(),
                _ => unreachable!(),
            }
            assert_eq!(
                collected.export_frontend_lexical_contributions(&frontend, &invalid),
                None
            );
            assert_eq!(
                collected.source_theorem_module_summary_candidate(&frontend, &invalid),
                Ok(None)
            );
        }
        assert_eq!((frontend.clone(), collected, identity), before);
    }
}

#[test]
fn source_theorem_module_summary_candidate_refuses_missing_or_unsupported_inputs() {
    use mizar_artifact::module_summary::ModuleSummaryIdentity;
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, hash_text, normalize_path,
    };
    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let simple = "theorem Base: 0 = 0\nproof\n thus 0 = 0;\nend;\n";
    let identity = ModuleSummaryIdentity {
        package_id: "pkg".to_owned(),
        package_version: None,
        lockfile_identity: None,
        module_path: "main".to_owned(),
        language_edition: "2025".to_owned(),
    };
    let mut original = None;
    for (case, text) in [
        fixture.to_owned(), format!("import std.core;\n{simple}"), format!("export std.core;\n{simple}"),
        format!("{simple}\ndefinition\n let X, Y be set;\n private pred Hidden: X secret Y means X = Y;\nend;\n"),
        format!("{simple}\nprivate infix_operator(\"+\", left, 80);\n"),
        format!("{simple}\ndefinition\n let X, Y be set;\n synonym X alias Y for X base Y;\nend;\n"),
        format!("{simple}\nreserve Y for set;\n"), format!("{simple}\ntheorem Plain: 0 = 0;\n"),
        format!("{simple}\ntheorem Direct: 0 = 0 by Base;\n"),
        simple.replace("0 = 0", "f(0) = 0"),
        include_str!("../../../../tests/miz/fail/resolve/fail_resolve_duplicate_theorem_symbol_001.miz").to_owned(),
        "theorem Broken: 0 = ;\n".to_owned(), fixture.replace("UsePriv1", "Changed1"),
    ].into_iter().enumerate() {
        let root = std::env::temp_dir().join(format!("mizar-summary-negative-{}-{case}", std::process::id()));
        let path = root.join("src/main.miz");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
        let frontend = Frontend::new(FrontendSourceLoader::new(DiskSourceLoader::new(&root)), NoImportedSummaries, MizarParserSeam).run(
            mizar_frontend::source::SourceUnitRequest {
                snapshot: BuildSnapshotId::from_published_schema_str(&format!("mizar-session-build-snapshot-v1:{}", "31".repeat(Hash::BYTE_LEN))).unwrap(),
                input: SourceInput { package_id: PackageId::new("pkg"), module_path: ModulePath::new("main"),
                    normalized_path: normalize_path(&root, &path).unwrap(), edition: Edition::new("2025"), origin: SourceOriginInput::Disk { path }, },
            }, &InMemorySessionIdAllocator::new()).unwrap();
        std::fs::remove_dir_all(root).unwrap();
        let ast = frontend.ast.as_ref().unwrap();
        let module = module_id("pkg", "main");
        let shells = crate::declarations::DeclarationShellCollector::new(ast, &module).collect();
        let collected = crate::symbols::SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new("main")).collect(&module);
        let arena = SurfaceResolvedArena::lower(ast, &module).unwrap();
        let lexical = collected.export_frontend_lexical_contributions(&frontend, &identity);
        let semantic = crate::resolved_ast::source_theorem_resolved_ast(ast, &arena, collected.env());
        let symbol_rows = crate::symbols::source_public_theorem_export_candidates(ast, &arena, collected.env(), &identity);
        let label_rows = source_public_theorem_label_candidates(ast, &arena, collected.env());
        let before = (frontend.clone(), collected.clone(), identity.clone());
        if case == 0 || case == 12 {
            assert_eq!(lexical, Some(Vec::new()));
            assert!(semantic.unwrap().is_some());
            assert!(symbol_rows.unwrap().is_some() && label_rows.unwrap().is_some());
            if case == 0 {
                original = Some((frontend.clone(), collected.clone()));
                let augmented = crate::symbols::source_theorem_module_candidates(ast, &arena, collected.env()).unwrap().unwrap().1;
                assert!(crate::resolved_ast::source_theorem_resolved_ast(ast, &arena, &augmented).is_err());
            } else {
                let (first, first_collection) = original.as_ref().unwrap();
                assert_eq!(first_collection.export_frontend_lexical_contributions(&frontend, &identity), None);
                assert_eq!(collected.export_frontend_lexical_contributions(first, &identity), None);
                assert_eq!(first_collection.source_theorem_module_summary_candidate(&frontend, &identity), Ok(None));
                assert_eq!(collected.source_theorem_module_summary_candidate(first, &identity), Ok(None));
            }
        } else {
            if case == 10 { assert!(!collected.diagnostics().is_empty()); }
            if case == 11 { assert!(!frontend.diagnostics.is_empty()); }
            if case == 3 {
                assert!(!frontend.tokens.local_declarations().user_symbols.is_empty());
                assert_eq!(lexical, Some(Vec::new()), "private lexical omission is not absence");
            }
            let expected = if !collected.diagnostics().is_empty() || lexical.is_none()
                || !frontend.tokens.local_declarations().user_symbols.is_empty()
                || !frontend.tokens.local_declarations().operator_declarations.is_empty()
                || !frontend.preprocessed.import_stubs.is_empty() { Ok(None) }
                else { match semantic { Ok(None) => Ok(None), Err(error) => Err(error), Ok(Some(_)) => panic!("unsupported profile admitted: {case}") } };
            assert_eq!(collected.source_theorem_module_summary_candidate(&frontend, &identity), expected, "{case}");
        }
        let (first, first_collection) = original.as_ref().unwrap();
        if case == 1 {
            assert!(!frontend.preprocessed.import_stubs.is_empty());
            let mut omitted = frontend.clone();
            omitted.preprocessed.import_stubs.clear();
            assert_eq!(collected.export_frontend_lexical_contributions(&omitted, &identity), None);
            assert_eq!(collected.source_theorem_module_summary_candidate(&omitted, &identity), Ok(None));
        }
        if case == 3 {
            let mut stale = first.clone();
            stale.tokens.local_declarations = frontend.tokens.local_declarations.clone();
            assert_eq!(first_collection.export_frontend_lexical_contributions(&stale, &identity), None);
            assert_eq!(first_collection.source_theorem_module_summary_candidate(&stale, &identity), Ok(None));
        }
        if case == 11 {
            let mut diagnostic = first.clone();
            diagnostic.diagnostics = frontend.diagnostics.clone();
            assert_eq!(first_collection.export_frontend_lexical_contributions(&diagnostic, &identity), None);
            assert_eq!(first_collection.source_theorem_module_summary_candidate(&diagnostic, &identity), Ok(None));
        }
        assert_eq!((frontend, collected, identity.clone()), before);
    }
    let ((first, c), id) = (original.unwrap(), identity);
    for mutation in 0..5 {
        let mut f = first.clone();
        match mutation {
            0 => f.ast = None,
            1 => f.source.source_hash = hash_text("stale"),
            2 => f.source.source_text = "stale".into(),
            3 => f.preprocessed.lexical_hash = hash_text("stale lexical text"),
            4 => f.preprocessed.source_map.lexical_text_len += 1,
            _ => unreachable!(),
        }
        assert_eq!(c.export_frontend_lexical_contributions(&f, &id), None);
        assert_eq!(c.source_theorem_module_summary_candidate(&f, &id), Ok(None));
    }
}

#[test]
fn variable_uses_keep_their_original_declaration_across_sibling_blocks() {
    use crate::names::{
        SourceVariableBindingKind as Binding, SourceVariableReferenceKind,
        SourceVariableScopeError, SourceVariableScopeInput, SourceVariableScopeResolver,
    };

    let text = "theorem Pivot: for pivot being object holds pivot = pivot
proof
  let pivot be object;
  now let pivot be set; thus pivot = pivot; end;
  now thus pivot = pivot; end;
  now let pivot be set; thus pivot = pivot; end;
  thus thesis;
end;";
    let (ast, module, _, symbols, source) = parsed_private_theorem_fixture(text);
    let scope = SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .unwrap();
    assert_eq!(scope.source_id(), source.source_id());
    assert_eq!(scope.module_id(), source.module());

    // Number the written sites independently of the resolver's node and binding IDs.
    let sites = text
        .match_indices("pivot")
        .map(|(start, name)| range(ast.source_id, start, start + name.len()))
        .collect::<Vec<_>>();
    let original = |node, span, site: usize| {
        assert_eq!(span, sites[site]);
        let id = source.resolved_node_for(node).unwrap();
        let origin = source.arena().node(id).unwrap().origin();
        assert_eq!(origin.source_id(), ast.source_id);
        assert_eq!(origin.module_id(), &module);
        assert_eq!(origin.anchor(), &SourceAnchor::Range(sites[site]));
        assert!(!origin.is_recovered());
        ast.node_view(node).unwrap()
    };
    let [quantified, outer, first, last] = scope.bindings() else {
        panic!("expected a quantifier and three local declarations")
    };
    assert_eq!(scope.references().len(), 8);
    for (binding, kind, declaration, uses) in [
        (quantified, Binding::Quantifier, 0, [1, 2]),
        (outer, Binding::Let, 3, [7, 8]),
        (first, Binding::Let, 4, [5, 6]),
        (last, Binding::Let, 9, [10, 11]),
    ] {
        assert_eq!(binding.kind(), kind);
        let token = original(binding.node(), binding.range(), declaration);
        assert_eq!(token.as_token().unwrap().text.as_ref(), "pivot");
        let mut references = scope
            .references()
            .iter()
            .filter(|reference| reference.binding() == binding.id());
        for site in uses {
            let reference = references.next().unwrap();
            assert_eq!(&scope.bindings()[reference.binding().index()], binding);
            assert_eq!(reference.kind(), SourceVariableReferenceKind::Term);
            let term = original(reference.node(), reference.range(), site);
            assert_eq!(term.kind(), &SurfaceNodeKind::TermReference);
        }
        assert!(references.next().is_none());
    }

    // Neither sibling nor the theorem quantifier can supply the middle block's uses.
    let missing = text.replacen("let pivot", "let other", 1);
    let (ast, module, _, symbols, _) = parsed_private_theorem_fixture(&missing);
    assert_eq!(
        SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::UnresolvedReference)
    );
}

#[test]
fn source_proof_occurrence_validation_preserves_real_rows_and_inputs() {
    use crate::names::{
        SourceVariableBindingKind, SourceVariableScopeInput, SourceVariableScopeResolver,
    };
    use crate::symbols::validate_source_proof_occurrences;

    let private = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let local = "theorem Local: for X, Y being set holds X = X\nproof\n let X, Y be set;\n thus X = X;\nend;\n";
    for (case, text) in [
        private.to_owned(),
        private.replace("private ", ""),
        local.to_owned(),
        local.replace(" thus X = X;", " now\n let Z, W be object;\n thus Z = Z;\n end;\n thus X = X;"),
        include_str!("../../../../tests/miz/pass/theorems/pass_formula_statement_given_existential_assumption_001.miz").to_owned(),
        include_str!("../../../../tests/miz/pass/theorems/pass_formula_statement_consider_choice_001.miz").to_owned(),
    ].into_iter().enumerate() {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let scope = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &env),
        ).unwrap();
        assert_eq!(scope.source_id(), ast.source_id);
        assert_eq!(scope.module_id(), &module);
        assert!(!scope.bindings().is_empty() && !scope.references().is_empty());
        if case == 3 {
            for name in ["Y", "W"] {
                let unused = scope.bindings().iter().find(|row| row.spelling() == name && row.kind() == SourceVariableBindingKind::Let).unwrap();
                assert!(!scope.references().iter().any(|row| row.binding() == unused.id()));
            }
            assert_eq!(scope.bindings().iter().filter(|row| row.kind() == SourceVariableBindingKind::Let).count(), 4);
        }
        if case >= 4 {
            let (kind, owner) = if case == 4 {
                (SourceVariableBindingKind::GivenWitness, SurfaceNodeKind::GivenStatement)
            } else {
                (SourceVariableBindingKind::ConsiderWitness, SurfaceNodeKind::ConsiderStatement)
            };
            let binding = scope.bindings().iter().find(|row| row.kind() == kind).unwrap();
            assert_eq!(ast.node_view(binding.node()).unwrap().as_token().unwrap().text.as_ref(), binding.spelling());
            assert!(ast.node_views().any(|node| node.kind() == &owner && node.range().start <= binding.range().start && binding.range().end <= node.range().end));
            assert!(scope.references().iter().any(|row| row.binding() == binding.id()));
        }
        let before = (ast.clone(), module.clone(), env.clone(), arena.clone(), scope.clone());
        validate_source_proof_occurrences(&arena, &env, &scope).unwrap();
        let replay = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &env),
        ).unwrap();
        assert_eq!(scope, replay);
        validate_source_proof_occurrences(&arena, &env, &replay).unwrap();
        if case == 2 {
            let legacy = SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
            assert_eq!(scope.source_id(), legacy.source_id());
            assert_eq!(scope.module_id(), legacy.module_id());
            assert_eq!(scope.bindings(), legacy.bindings());
            assert_eq!(scope.references(), legacy.references());
            assert!(scope.thesis().is_none() && scope.statements().is_empty());
            assert!(legacy.thesis().is_some() && !legacy.statements().is_empty());
            let legacy_before = legacy.clone();
            validate_source_proof_occurrences(&arena, &env, &legacy).unwrap();
            assert_eq!(legacy, legacy_before);
        }
        assert_eq!((ast, module, env, arena, scope), before);
    }
}

#[test]
fn source_proof_occurrence_validation_rejects_foreign_rows_and_preserves_errors() {
    use crate::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
    use crate::symbols::{validate_source_proof_occurrences, validate_source_symbol_env};
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, normalize_path,
    };

    let invalid = "source proof occurrences do not match the original source";
    let text = "theorem Local: for X, Y being set holds X = X\nproof\n let X, Y be set;\n thus X = X;\nend;\n";
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(text);
    let scope = SourceVariableScopeResolver::resolve_proof_occurrences(
        SourceVariableScopeInput::new(&ast, &module, &env),
    )
    .unwrap();
    validate_source_proof_occurrences(&arena, &env, &scope).unwrap();
    let before = (
        ast.clone(),
        module.clone(),
        env.clone(),
        arena.clone(),
        scope.clone(),
    );
    for (case, foreign_text) in [
        text.replace("thus X = X", "thus Y = X"),
        text.replace("let X, Y", "let X, Z"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(text.len(), foreign_text.len());
        let (foreign_ast, foreign_module, _, foreign_env, foreign_arena) =
            parsed_private_theorem_fixture(&foreign_text);
        let foreign = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(&foreign_ast, &foreign_module, &foreign_env),
        )
        .unwrap();
        assert_eq!(foreign.source_id(), scope.source_id());
        assert_eq!(foreign.module_id(), scope.module_id());
        assert_eq!(foreign.bindings().len(), scope.bindings().len());
        assert_eq!(foreign.references().len(), scope.references().len());
        if case == 0 {
            assert_eq!(foreign.bindings(), scope.bindings());
            assert_ne!(foreign.references(), scope.references());
        } else {
            assert_eq!(foreign.references(), scope.references());
            assert_ne!(foreign.bindings(), scope.bindings());
        }
        let foreign_before = (
            foreign_ast.clone(),
            foreign_env.clone(),
            foreign_arena.clone(),
            foreign.clone(),
        );
        validate_source_proof_occurrences(&foreign_arena, &foreign_env, &foreign).unwrap();
        assert_eq!(
            validate_source_proof_occurrences(&arena, &env, &foreign).unwrap_err(),
            invalid
        );
        assert_eq!(
            (foreign_ast, foreign_env, foreign_arena, foreign),
            foreign_before
        );
    }
    let other_module = module_id("other", "main");
    let shells = crate::declarations::DeclarationShellCollector::new(&ast, &other_module).collect();
    let collected = crate::symbols::SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new("main"),
    )
    .collect(&other_module);
    assert!(collected.diagnostics().is_empty());
    let other_arena = SurfaceResolvedArena::lower(&ast, &other_module).unwrap();
    let other = SourceVariableScopeResolver::resolve_proof_occurrences(
        SourceVariableScopeInput::new(&ast, &other_module, collected.env()),
    )
    .unwrap();
    assert_eq!(other.source_id(), scope.source_id());
    assert_ne!(other.module_id(), scope.module_id());
    validate_source_proof_occurrences(&other_arena, collected.env(), &other).unwrap();
    assert_eq!(
        validate_source_proof_occurrences(&arena, &env, &other).unwrap_err(),
        invalid
    );
    let (foreign_ast, _, _, foreign_env, foreign_arena) =
        parsed_private_theorem_fixture(&text.replace("Local", "Other"));
    assert_ne!(foreign_env, env);
    validate_source_symbol_env(&foreign_arena, &foreign_env).unwrap();
    let lower = validate_source_symbol_env(&arena, &foreign_env).unwrap_err();
    assert_eq!(
        validate_source_proof_occurrences(&arena, &foreign_env, &other).unwrap_err(),
        lower
    );
    assert_eq!(foreign_ast.source_id, ast.source_id);

    let fixture = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let (original_ast, original_module, _, original_env, original_arena) =
        parsed_private_theorem_fixture(fixture);
    let original = SourceVariableScopeResolver::resolve_proof_occurrences(
        SourceVariableScopeInput::new(&original_ast, &original_module, &original_env),
    )
    .unwrap();
    validate_source_proof_occurrences(&original_arena, &original_env, &original).unwrap();
    let pair = crate::symbols::source_theorem_module_candidates(
        &original_ast,
        &original_arena,
        &original_env,
    )
    .unwrap()
    .unwrap();
    assert_ne!(pair.1, original_env);
    let lower = validate_source_symbol_env(&original_arena, &pair.1).unwrap_err();
    assert_eq!(
        validate_source_proof_occurrences(&original_arena, &pair.1, &other).unwrap_err(),
        lower
    );

    let (unresolved, unresolved_module, _, unresolved_env, unresolved_arena) =
        parsed_private_theorem_fixture(&text.replace("thus X = X", "thus Q = X"));
    validate_source_symbol_env(&unresolved_arena, &unresolved_env).unwrap();
    assert!(
        SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
            &unresolved,
            &unresolved_module,
            &unresolved_env
        ))
        .is_err()
    );
    assert_eq!(
        validate_source_proof_occurrences(&unresolved_arena, &unresolved_env, &scope).unwrap_err(),
        invalid
    );

    let (empty_ast, empty_module, _, empty_env, empty_arena) =
        parsed_private_theorem_fixture("theorem Empty: 0 = 0\nproof\n thus 0 = 0;\nend;\n");
    let empty = SourceVariableScopeResolver::resolve_proof_occurrences(
        SourceVariableScopeInput::new(&empty_ast, &empty_module, &empty_env),
    )
    .unwrap();
    assert!(empty.bindings().is_empty() && empty.references().is_empty());
    validate_source_proof_occurrences(&empty_arena, &empty_env, &empty).unwrap();
    let rebound_id = distinct_source_ids().1;
    let rebound_ast =
        SurfaceAst::from_canonical_bytes(&empty_ast.canonical_bytes().unwrap(), rebound_id)
            .unwrap();
    let shells =
        crate::declarations::DeclarationShellCollector::new(&rebound_ast, &empty_module).collect();
    let rebound_env = crate::symbols::SignatureProjectionExtractor::new(
        &rebound_ast,
        &shells,
        NamespacePath::new("main"),
    )
    .collect(&empty_module);
    assert!(rebound_env.diagnostics().is_empty());
    let rebound_arena = SurfaceResolvedArena::lower(&rebound_ast, &empty_module).unwrap();
    let rebound = SourceVariableScopeResolver::resolve_proof_occurrences(
        SourceVariableScopeInput::new(&rebound_ast, &empty_module, rebound_env.env()),
    )
    .unwrap();
    assert!(rebound.bindings().is_empty() && rebound.references().is_empty());
    assert_eq!(empty.module_id(), rebound.module_id());
    assert_ne!(empty.source_id(), rebound.source_id());
    validate_source_proof_occurrences(&rebound_arena, rebound_env.env(), &rebound).unwrap();
    assert_eq!(
        validate_source_proof_occurrences(&empty_arena, &empty_env, &rebound).unwrap_err(),
        invalid
    );

    let root = std::env::temp_dir().join(format!(
        "mizar-proof-validation-recovery-{}",
        std::process::id()
    ));
    let path = root.join("src/main.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "theorem Broken: 0 = ;\n").unwrap();
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImportedSummaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "31".repeat(Hash::BYTE_LEN)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: PackageId::new("pkg"),
                module_path: ModulePath::new("main"),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2025"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert!(!frontend.diagnostics.is_empty());
    let recovered = frontend.ast.as_ref().unwrap();
    assert!(recovered.node_views().any(
        |node| node.is_recovered() || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_))
    ));
    let shells = crate::declarations::DeclarationShellCollector::new(recovered, &module).collect();
    let recovered_env = crate::symbols::SignatureProjectionExtractor::new(
        recovered,
        &shells,
        NamespacePath::new("main"),
    )
    .collect(&module);
    let recovered_arena = SurfaceResolvedArena::lower(recovered, &module).unwrap();
    let recovered_before = (
        frontend.clone(),
        recovered_env.clone(),
        recovered_arena.clone(),
    );
    let lower = validate_source_symbol_env(&recovered_arena, recovered_env.env()).unwrap_err();
    assert_eq!(
        validate_source_proof_occurrences(&recovered_arena, recovered_env.env(), &other)
            .unwrap_err(),
        lower
    );
    assert_eq!((frontend, recovered_env, recovered_arena), recovered_before);
    assert_eq!((ast, module, env, arena, scope), before);
}

#[test]
fn source_proof_inputs_match_actual_collectors_and_preserve_inputs() {
    use crate::names::{
        SourceVariableBindingKind, SourceVariableScopeInput, SourceVariableScopeResolver,
    };
    use crate::symbols::source_proof_inputs;

    let private = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let nested = "theorem Local: for X, Y being set holds X = X\nproof\n let X, Y be set;\n A: X = X\n proof\n let Z, W be object;\n thus Z = Z;\n end;\n thus X = X by A;\nend;\n";
    for (case, text) in [
        private.to_owned(), private.replace("private ", ""), nested.to_owned(),
        include_str!("../../../../tests/miz/pass/theorems/pass_formula_statement_given_existential_assumption_001.miz").to_owned(),
        include_str!("../../../../tests/miz/pass/theorems/pass_formula_statement_consider_choice_001.miz").to_owned(),
        "theorem Empty: 0 = 0\nproof\n thus 0 = 0;\nend;\n".to_owned(), "".to_owned(),
        "theorem Unknown: 0 = 0\nproof\n thus 0 = 0 by Missing;\nend;\n".to_owned(),
        "theorem Duplicates: 0 = 0\nproof\n D: 0 = 0;\n D: 0 = 0;\n thus 0 = 0 by D;\nend;\n".to_owned(),
    ].into_iter().enumerate() {
        let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), module.clone(), namespace.clone(), env.clone(), arena.clone());
        let scope = SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
        assert_eq!(scope.source_id(), ast.source_id);
        assert_eq!(scope.module_id(), &module);
        assert!(scope.thesis().is_none() && scope.statements().is_empty());
        let lets: Vec<_> = scope.bindings().iter().filter(|row| row.kind() == SourceVariableBindingKind::Let).map(|row| row.spelling()).collect();
        assert_eq!(lets, match case { 0 | 1 => vec!["X", "X"], 2 => vec!["X", "Y", "Z", "W"], 3 => vec!["A"], 4 => vec!["x"], _ => vec![] });
        for row in scope.bindings() {
            assert_eq!(&text[row.range().start..row.range().end], row.spelling());
            assert_eq!(ast.node_view(row.node()).unwrap().as_token().unwrap().text.as_ref(), row.spelling());
        }
        for row in scope.references() {
            assert_eq!(&text[row.range().start..row.range().end], scope.bindings()[row.binding().index()].spelling());
        }
        if case == 2 {
            assert_eq!(scope.references().len(), 8);
            for name in ["Y", "W"] {
                let unused = scope.bindings().iter().find(|row| row.spelling() == name && row.kind() == SourceVariableBindingKind::Let).unwrap();
                assert!(!scope.references().iter().any(|row| row.binding() == unused.id()));
            }
        }
        if case == 3 || case == 4 {
            let (name, kind) = if case == 3 { ("y0", SourceVariableBindingKind::GivenWitness) } else { ("z", SourceVariableBindingKind::ConsiderWitness) };
            let witness = scope.bindings().iter().find(|row| row.spelling() == name && row.kind() == kind).unwrap();
            assert!(scope.references().iter().any(|row| row.binding() == witness.id()));
        }
        if case >= 5 { assert!(scope.bindings().is_empty() && scope.references().is_empty()); }
        let contributions: Vec<_> = env.contributions().iter().filter(|entry| entry.module() == &module && matches!(entry.kind(), ContributionKind::LocalSource { source_id } if *source_id == ast.source_id)).collect();
        assert_eq!(contributions.len(), 1);
        let collection = ProofLabelSourceCollector::new(&ast, &module, namespace.clone(), contributions[0].id(), &arena).unwrap().collect_with_theorem_owners(&env).unwrap();
        let names: Vec<_> = collection.projections().iter().map(|row| row.primary_spelling()).collect();
        assert_eq!(names, match case { 0 | 1 => vec!["PrivT1", "UsePriv1"], 2 => vec!["Local", "A"], 3 => vec!["Given1"], 4 => vec!["Consider1", "A1"], 5 => vec!["Empty"], 6 => vec![], 7 => vec!["Unknown"], _ => vec!["Duplicates", "D", "D"] });
        let citations: Vec<_> = collection.references().iter().map(|row| row.site().spelling()).collect();
        assert_eq!(citations, match case { 0 | 1 => vec!["PrivT1"], 2 => vec!["A"], 3 => vec!["A1"], 7 => vec!["Missing"], 8 => vec!["D"], _ => vec![] });
        for row in collection.projections() {
            assert_eq!(&text[row.declaration_range().start..row.declaration_range().end], row.primary_spelling());
            assert_eq!(row.origin().source_id(), ast.source_id);
            assert_eq!(row.origin().module_id(), &module);
            assert_eq!(row.contribution(), contributions[0].id());
        }
        if case <= 1 {
            assert_eq!(collection.projections()[0].visibility(), if case == 0 { Visibility::Private } else { Visibility::Public });
            assert_eq!(collection.projections()[0].origin_path().as_str(), env.symbols().iter().find(|row| row.primary_spelling() == "PrivT1").unwrap().symbol().fqn().as_str());
        }
        let labels = LabelResolver::new(collection.projections()).resolve(&module, &namespace, collection.references());
        assert_eq!(labels.ids().len(), citations.len());
        assert_eq!(labels.has_unresolved(), case == 3 || case == 7);
        if case == 8 {
            let LabelResolution::Ambiguous(ambiguous) = labels.table().get(labels.ids()[0]).unwrap().resolution() else { panic!("expected genuine duplicate-label ambiguity"); };
            assert_eq!(ambiguous.spelling(), "D");
            assert_eq!(ambiguous.range(), collection.references()[0].site().range());
            assert_eq!(contributions[0].id().index(), 0);
            assert_eq!(ambiguous.candidates().iter().map(|row| row.origin().as_str()).collect::<Vec<_>>(), vec![
                "proof-step-v1|package=3:pkg|module=4:main|contribution=0|owner-kind=theorem|owner=10:Duplicates|owner-occurrence=0|proof-path=0:|label=1:D|label-occurrence=0",
                "proof-step-v1|package=3:pkg|module=4:main|contribution=0|owner-kind=theorem|owner=10:Duplicates|owner-occurrence=0|proof-path=0:|label=1:D|label-occurrence=1",
            ]);
            for (candidate, projection) in ambiguous.candidates().iter().zip(&collection.projections()[1..]) {
                assert_eq!(candidate.origin(), projection.origin_path());
                assert_eq!(candidate.kind(), LabelKind::ProofStep);
                assert_eq!(candidate.range(), projection.declaration_range());
                assert_eq!(projection.origin().anchor(), &SourceAnchor::Range(candidate.range()));
            }
            assert_eq!(labels.diagnostics().len(), 1);
            let diagnostic = &labels.diagnostics()[0];
            assert_eq!(diagnostic.kind(), LabelDiagnosticKind::DuplicateLabel);
            assert_eq!(diagnostic.spelling(), "D");
            assert_eq!(diagnostic.primary_range(), collection.projections()[2].declaration_range());
            assert_eq!(diagnostic.related_ranges(), &[collection.projections()[1].declaration_range()]);
        } else { assert!(labels.diagnostics().is_empty()); }
        let lower = (scope, collection, labels);
        assert_eq!(source_proof_inputs(&arena, &env).unwrap(), lower);
        assert_eq!(source_proof_inputs(&arena, &env).unwrap(), lower);
        assert_eq!((ast, module, namespace, env, arena), before);
    }
}

#[test]
fn source_proof_inputs_preserve_original_errors_and_boundaries() {
    use crate::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
    use crate::symbols::{source_proof_inputs, validate_source_symbol_env};
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, normalize_path,
    };

    let text =
        "theorem Local: for X being set holds X = X\nproof\n let X be set;\n thus X = X;\nend;\n";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let actual = source_proof_inputs(&arena, &env).unwrap();
    let before = (ast.clone(), env.clone(), arena.clone(), actual.clone());
    let (_, _, _, foreign_env, foreign_arena) =
        parsed_private_theorem_fixture(&text.replace("Local", "Other"));
    source_proof_inputs(&foreign_arena, &foreign_env).unwrap();
    let foreign_before = (foreign_env.clone(), foreign_arena.clone());
    for (source, symbols) in [(&arena, &foreign_env), (&foreign_arena, &env)] {
        let lower = validate_source_symbol_env(source, symbols).unwrap_err();
        assert_eq!(source_proof_inputs(source, symbols).unwrap_err(), lower);
    }
    assert_eq!((foreign_env.clone(), foreign_arena.clone()), foreign_before);
    let other_module = module_id("other", "Nested.Main");
    let shells = crate::declarations::DeclarationShellCollector::new(&ast, &other_module).collect();
    let other_env = crate::symbols::SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new("Nested.Main"),
    )
    .collect(&other_module);
    assert!(other_env.diagnostics().is_empty());
    let other_arena = SurfaceResolvedArena::lower(&ast, &other_module).unwrap();
    let other = source_proof_inputs(&other_arena, other_env.env()).unwrap();
    assert_eq!(other.0.module_id(), &other_module);
    let other_before = (other_env.clone(), other_arena.clone(), other.clone());
    for (source, symbols) in [(&arena, other_env.env()), (&other_arena, &env)] {
        let lower = validate_source_symbol_env(source, symbols).unwrap_err();
        assert_eq!(source_proof_inputs(source, symbols).unwrap_err(), lower);
    }
    assert_eq!((other_env, other_arena, other), other_before);
    let (private_ast, _, _, private_env, private_arena) = parsed_private_theorem_fixture(
        include_str!(
            "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
        ),
    );
    source_proof_inputs(&private_arena, &private_env).unwrap();
    let pair = crate::symbols::source_theorem_module_candidates(
        &private_ast,
        &private_arena,
        &private_env,
    )
    .unwrap()
    .unwrap();
    assert_ne!(pair.1, private_env);
    let private_before = (
        private_ast.clone(),
        private_env.clone(),
        private_arena.clone(),
        pair.clone(),
    );
    let lower = validate_source_symbol_env(&private_arena, &pair.1).unwrap_err();
    assert_eq!(
        source_proof_inputs(&private_arena, &pair.1).unwrap_err(),
        lower
    );
    assert_eq!(
        (private_ast, private_env, private_arena, pair),
        private_before
    );
    let (unresolved, unresolved_module, _, unresolved_env, unresolved_arena) =
        parsed_private_theorem_fixture(&text.replace("thus X = X", "thus Q = X"));
    validate_source_symbol_env(&unresolved_arena, &unresolved_env).unwrap();
    assert!(
        SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
            &unresolved,
            &unresolved_module,
            &unresolved_env
        ))
        .is_err()
    );
    let unresolved_before = (
        unresolved.clone(),
        unresolved_env.clone(),
        unresolved_arena.clone(),
    );
    assert_eq!(
        source_proof_inputs(&unresolved_arena, &unresolved_env).unwrap_err(),
        "source proof occurrences do not match the original source"
    );
    let lower = validate_source_symbol_env(&unresolved_arena, &foreign_env).unwrap_err();
    assert_eq!(
        source_proof_inputs(&unresolved_arena, &foreign_env).unwrap_err(),
        lower
    );
    assert_eq!(
        (unresolved, unresolved_env, unresolved_arena),
        unresolved_before
    );
    let root = std::env::temp_dir().join(format!(
        "mizar-proof-inputs-recovery-{}",
        std::process::id()
    ));
    let path = root.join("src/main.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "theorem Broken: 0 = ;\n").unwrap();
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImportedSummaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "31".repeat(Hash::BYTE_LEN)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: PackageId::new("pkg"),
                module_path: ModulePath::new("main"),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2025"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert!(!frontend.diagnostics.is_empty());
    let recovered = frontend.ast.as_ref().unwrap();
    assert!(recovered.node_views().any(
        |node| node.is_recovered() || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_))
    ));
    let shells = crate::declarations::DeclarationShellCollector::new(recovered, &module).collect();
    let recovered_env =
        crate::symbols::SignatureProjectionExtractor::new(recovered, &shells, namespace)
            .collect(&module);
    let recovered_arena = SurfaceResolvedArena::lower(recovered, &module).unwrap();
    let recovered_before = (
        frontend.clone(),
        recovered_env.clone(),
        recovered_arena.clone(),
    );
    let lower = validate_source_symbol_env(&recovered_arena, recovered_env.env()).unwrap_err();
    assert_eq!(
        source_proof_inputs(&recovered_arena, recovered_env.env()).unwrap_err(),
        lower
    );
    assert_eq!((frontend, recovered_env, recovered_arena), recovered_before);
    assert_eq!((ast, env, arena, actual), before);
}

#[test]
fn source_declaration_shells_match_original_collectors() {
    use crate::declarations::{
        DeclarationShellCollector, DeclarationShellKind as K, DeclarationShellVisibilityState as V,
    };
    use crate::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
    use crate::symbols::source_declaration_shells;

    let private = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let lemma = include_str!(
        "../../../../tests/miz/pass/theorems/pass_proof_verification_lemma_reference_001.miz"
    );
    for (case, text) in [
        private,
        lemma,
        "",
        "export std.core, .facade;\n",
        "definition\n let X, Y be set;\n private pred Hidden: X secret Y means X = Y;\nend;\n",
        "theorem Local: for X being set holds X = X\nproof\n let X be set;\n thus Q = X;\nend;\n",
    ]
    .into_iter()
    .enumerate()
    {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let expected = DeclarationShellCollector::new(&ast, &module).collect();
        let roles = expected
            .declarations()
            .iter()
            .map(|row| (row.kind(), row.visibility().state()))
            .collect::<Vec<_>>();
        assert_eq!(
            roles,
            match case {
                0 => vec![(K::Theorem, V::Private), (K::Theorem, V::Unspecified)],
                1 => vec![(K::Lemma, V::Unspecified), (K::Theorem, V::Unspecified)],
                4 => vec![
                    (K::DefinitionBlock, V::Unspecified),
                    (K::PredicateDefinition, V::Private)
                ],
                5 => vec![(K::Theorem, V::Unspecified)],
                _ => vec![],
            }
        );
        let mut nodes = ast
            .node_views()
            .filter(|node| {
                matches!(
                    node.kind(),
                    SurfaceNodeKind::TheoremItem
                        | SurfaceNodeKind::LemmaItem
                        | SurfaceNodeKind::DefinitionBlockItem
                        | SurfaceNodeKind::PredicateDefinition
                )
            })
            .collect::<Vec<_>>();
        nodes.sort_by_key(|node| (node.range().start, std::cmp::Reverse(node.range().end)));
        assert_eq!(nodes.len(), roles.len());
        for (row, node) in expected.declarations().iter().zip(nodes) {
            assert_eq!(row.module(), &module);
            assert_eq!(row.node_id(), node.id());
            assert_eq!(row.range(), node.range());
            assert!(!row.recovered());
            assert_eq!(
                row.parent(),
                if row.kind() == K::PredicateDefinition {
                    Some(expected.declarations()[0].id())
                } else {
                    None
                }
            );
            if let Some(marker) = row.visibility().marker_range() {
                assert_eq!(&text[marker.start..marker.end], "private");
            } else {
                assert_eq!(row.visibility().state(), V::Unspecified);
            }
        }
        assert_eq!(expected.is_empty(), case == 2);
        assert_eq!(expected.exports().len(), usize::from(case == 3));
        if case == 3 {
            let export = &expected.exports()[0];
            let node = ast
                .node_views()
                .find(|node| matches!(node.kind(), SurfaceNodeKind::ExportItem))
                .unwrap();
            assert_eq!(export.node_id(), node.id());
            assert_eq!(export.range(), node.range());
            assert_eq!(export.module(), &module);
            assert!(!export.recovered());
            assert_eq!(
                export
                    .paths()
                    .iter()
                    .map(|path| path.spelling())
                    .collect::<Vec<_>>(),
                vec!["std.core", ".facade"]
            );
            for path in export.paths() {
                assert_eq!(&text[path.range().start..path.range().end], path.spelling());
            }
        }
        if case == 5 {
            assert!(
                SourceVariableScopeResolver::resolve_proof_occurrences(
                    SourceVariableScopeInput::new(&ast, &module, &env)
                )
                .is_err()
            );
        }
        assert_eq!(source_declaration_shells(&arena, &env).unwrap(), expected);
        assert_eq!(source_declaration_shells(&arena, &env).unwrap(), expected);
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn source_declaration_shells_preserve_upstream_errors() {
    use crate::symbols::{source_declaration_shells, validate_source_symbol_env};
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, normalize_path,
    };

    let text = include_str!(
        "../../../../tests/miz/pass/resolve/pass_declaration_symbol_private_theorem_visibility_001.miz"
    );
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let actual = source_declaration_shells(&arena, &env).unwrap();
    let before = (ast.clone(), env.clone(), arena.clone(), actual.clone());
    let (_, _, _, foreign_env, foreign_arena) =
        parsed_private_theorem_fixture(&text.replace("PrivT1", "Other"));
    source_declaration_shells(&foreign_arena, &foreign_env).unwrap();
    let foreign_before = (foreign_env.clone(), foreign_arena.clone());
    for (source, symbols) in [(&arena, &foreign_env), (&foreign_arena, &env)] {
        let lower = validate_source_symbol_env(source, symbols).unwrap_err();
        assert_eq!(
            source_declaration_shells(source, symbols).unwrap_err(),
            lower
        );
    }
    assert_eq!((foreign_env, foreign_arena), foreign_before);
    let other_module = module_id("other", "Nested.Main");
    let shells = crate::declarations::DeclarationShellCollector::new(&ast, &other_module).collect();
    let other_env = crate::symbols::SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new("Nested.Main"),
    )
    .collect(&other_module);
    let other_arena = SurfaceResolvedArena::lower(&ast, &other_module).unwrap();
    source_declaration_shells(&other_arena, other_env.env()).unwrap();
    let other_before = (other_env.clone(), other_arena.clone());
    for (source, symbols) in [(&arena, other_env.env()), (&other_arena, &env)] {
        let lower = validate_source_symbol_env(source, symbols).unwrap_err();
        assert_eq!(
            source_declaration_shells(source, symbols).unwrap_err(),
            lower
        );
    }
    assert_eq!((other_env, other_arena), other_before);
    let pair = crate::symbols::source_theorem_module_candidates(&ast, &arena, &env)
        .unwrap()
        .unwrap();
    let pair_before = pair.clone();
    let lower = validate_source_symbol_env(&arena, &pair.1).unwrap_err();
    assert_eq!(
        source_declaration_shells(&arena, &pair.1).unwrap_err(),
        lower
    );
    assert_eq!(pair, pair_before);
    let root = std::env::temp_dir().join(format!(
        "mizar-declaration-shells-recovery-{}",
        std::process::id()
    ));
    let path = root.join("src/main.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "theorem Broken: 0 = ;\n").unwrap();
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImportedSummaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "31".repeat(Hash::BYTE_LEN)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: PackageId::new("pkg"),
                module_path: ModulePath::new("main"),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2025"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert!(!frontend.diagnostics.is_empty());
    let recovered = frontend.ast.as_ref().unwrap();
    assert!(recovered.node_views().any(
        |node| node.is_recovered() || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_))
    ));
    let shells = crate::declarations::DeclarationShellCollector::new(recovered, &module).collect();
    let recovered_env =
        crate::symbols::SignatureProjectionExtractor::new(recovered, &shells, namespace)
            .collect(&module);
    let recovered_arena = SurfaceResolvedArena::lower(recovered, &module).unwrap();
    let recovered_before = (
        frontend.clone(),
        recovered_env.clone(),
        recovered_arena.clone(),
    );
    let lower = validate_source_symbol_env(&recovered_arena, recovered_env.env()).unwrap_err();
    assert_eq!(
        source_declaration_shells(&recovered_arena, recovered_env.env()).unwrap_err(),
        lower
    );
    assert_eq!((frontend, recovered_env, recovered_arena), recovered_before);
    assert_eq!((ast, env, arena, actual), before);
}

#[test]
fn source_algorithm_module_summary_candidate_preserves_original_projection_and_refusals() {
    use crate::symbols::source_public_algorithm_export_candidates as rows;
    use mizar_artifact::{
        module_summary::*,
        store::{CanonicalHashDomain, CanonicalJson as J, HashClass, canonical_json_bytes},
    };
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, hash_text, normalize_path,
    };
    let fixture = include_str!(
        "../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_var_const_assert_001.miz"
    );
    let mut original = None;
    for case in 0..22 {
        let text = match case {
            1 => fixture.replace("x := c;", "x := a;"),
            2 => format!(":: λ relocation\n{fixture}"),
            3 => fixture.replace("terminating algorithm", "private terminating algorithm"),
            4 => String::new(),
            5 => fixture.replace("terminating ", ""),
            6 => fixture.replace("terminating algorithm", "public terminating algorithm"),
            11 => fixture.replace("swapalgo", "renamed"),
            12 => format!("import std.core;\n{fixture}"),
            13 => format!("{fixture}\ndefinition\n let X, Y be set;\n private pred Hidden: X secret Y means X = Y;\nend;\n"),
            14 => format!("{fixture}\nprivate infix_operator(\"+\", left, 80);\n"),
            15 => format!("{fixture}\ndefinition\n let X, Y be set;\n synonym X alias Y for X base Y;\nend;\n"),
            16 => format!("{fixture}\nreserve Extra for object;\n"),
            17 => fixture.replace("-> object", "-> set"),
            18 => include_str!("../../../../tests/miz/fail/parser/fail_parser_algorithm_verification_recovery_001.miz").to_owned(),
            19 => format!("export std.core;\n{fixture}"),
            20 => format!("{fixture}\n{}", fixture.replace("swapalgo", "second")),
            21 => include_str!("../../../../tests/miz/fail/resolve/fail_resolve_duplicate_theorem_symbol_001.miz").to_owned(),
            _ => fixture.to_owned(),
        };
        let package = if case == 7 { "other-package" } else { "pkg" };
        let module_path = if case == 8 { "Nested.Main" } else { "main" };
        let edition = if case == 9 { "2026" } else { "2025" };
        let root = std::env::temp_dir().join(format!(
            "mizar-algorithm-summary-{}-{case}",
            std::process::id()
        ));
        let path = root.join("src/main.miz");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
        let frontend = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
            NoImportedSummaries,
            MizarParserSeam,
        )
        .run(
            mizar_frontend::source::SourceUnitRequest {
                snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                    "mizar-session-build-snapshot-v1:{}",
                    "31".repeat(Hash::BYTE_LEN)
                ))
                .unwrap(),
                input: SourceInput {
                    package_id: PackageId::new(package),
                    module_path: ModulePath::new(module_path),
                    normalized_path: normalize_path(&root, &path).unwrap(),
                    edition: Edition::new(edition),
                    origin: SourceOriginInput::Disk { path },
                },
            },
            &InMemorySessionIdAllocator::new(),
        )
        .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        let ast = frontend.ast.as_ref().unwrap();
        let module = module_id(package, module_path);
        let shells = crate::declarations::DeclarationShellCollector::new(ast, &module).collect();
        let collected = crate::symbols::SignatureProjectionExtractor::new(
            ast,
            &shells,
            NamespacePath::new(module_path),
        )
        .collect(&module);
        let arena = SurfaceResolvedArena::lower(ast, &module).unwrap();
        let identity = ModuleSummaryIdentity {
            package_id: package.into(),
            package_version: Some(if case == 10 { "2.0" } else { "1.0" }.into()),
            lockfile_identity: Some("caller-lock".into()),
            module_path: module_path.into(),
            language_edition: edition.into(),
        };
        let before = (frontend.clone(), collected.clone(), identity.clone());
        let lexical = collected.export_frontend_lexical_contributions(&frontend, &identity);
        let exported = rows(&arena, collected.env(), &identity);
        let locals = frontend.tokens.local_declarations();
        if case <= 11 {
            assert!(
                frontend.diagnostics.is_empty() && collected.diagnostics().is_empty(),
                "{case}"
            );
            assert_eq!(lexical, Some(vec![]));
            assert!(locals.user_symbols.is_empty() && locals.operator_declarations.is_empty());
            assert!(frontend.preprocessed.import_stubs.is_empty());
            assert!(collected.env().imports().is_empty() && collected.env().exports().is_empty());
            assert_eq!(frontend.source.source_hash, hash_text(&text));
            let exported = exported.unwrap().unwrap();
            assert_eq!(exported.len(), usize::from(!matches!(case, 3 | 4)));
            assert!(exported.iter().all(|row| row.proof_status.is_none()));
            // Ordinary expected data comes from the two existing lower producers.
            let mut expected = ModuleSummary {
                schema_version: current_schema_version(),
                module: identity.clone(),
                source_hash: frontend.source.source_hash,
                interface_hash: frontend.source.source_hash,
                exported_symbols: exported,
                exported_labels: vec![],
                lexical_summary: ModuleLexicalSummary {
                    schema_version: "mizar-resolve/exported-lexical/v1".into(),
                    fingerprint: None,
                    contributions: lexical.unwrap(),
                },
                reexports: vec![],
                dependency_interfaces: vec![],
            };
            expected.refresh_interface_hash().unwrap();
            let json = module_summary_json(&expected).unwrap();
            assert_eq!(
                write_module_summary(&expected).unwrap(),
                canonical_json_bytes(&json)
            );
            assert_eq!(
                read_module_summary(
                    &json,
                    ModuleSummaryReadOptions {
                        artifact_path: Some("algorithm-summary.json"),
                        expected_module: Some(&identity),
                        expected_interface_hash: Some(expected.interface_hash),
                    }
                )
                .unwrap(),
                expected
            );
            if case == 0 {
                let row = &expected.exported_symbols[0];
                assert_eq!(
                    row.rendered_signature,
                    "let a be object ; terminating algorithm swapalgo ( a ) -> object ensures result = a"
                );
                let fingerprint = row
                    .interface_fingerprint
                    .as_bytes()
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                let symbol = J::object([
                    ("origin_id", J::string(&row.origin_id)),
                    ("fully_qualified_name", J::string(&row.fully_qualified_name)),
                    ("namespace_path", J::array([J::string("main")])),
                    ("visibility", J::string("public")),
                    ("declaration_kind", J::string("algorithm")),
                    ("rendered_signature", J::string("let a be object ; terminating algorithm swapalgo ( a ) -> object ensures result = a")),
                    ("interface_fingerprint", J::string(format!("mizar-artifact/artifact-framed-hash-text/v1:interface:mizar-artifact/module-summary:1.0:{fingerprint}"))),
                    ("proof_status", J::Null),
                ]).unwrap();
                // This displayed interface projection excludes source hash and ranges.
                let projection = J::object([
                    ("schema_version", J::string("1.0")),
                    (
                        "module",
                        J::object([
                            ("package_id", J::string("pkg")),
                            ("package_version", J::string("1.0")),
                            ("lockfile_identity", J::string("caller-lock")),
                            ("module_path", J::string("main")),
                            ("language_edition", J::string("2025")),
                        ])
                        .unwrap(),
                    ),
                    ("exported_symbols", J::array([symbol])),
                    ("exported_labels", J::array([])),
                    (
                        "lexical_summary",
                        J::object([
                            (
                                "schema_version",
                                J::string("mizar-resolve/exported-lexical/v1"),
                            ),
                            ("fingerprint", J::Null),
                            ("contributions", J::array([])),
                        ])
                        .unwrap(),
                    ),
                    ("reexports", J::array([])),
                    ("dependency_interfaces", J::array([])),
                ])
                .unwrap();
                let domain = CanonicalHashDomain::new(
                    HashClass::Interface,
                    MODULE_SUMMARY_SCHEMA_FAMILY,
                    current_schema_version(),
                );
                assert_eq!(expected.interface_hash, domain.hash(&projection, &[]));
                original = Some((
                    frontend.clone(),
                    collected.clone(),
                    identity.clone(),
                    expected.clone(),
                ));
            }
            let baseline = &original.as_ref().unwrap().3;
            if matches!(case, 1 | 2) {
                assert_eq!(expected.interface_hash, baseline.interface_hash);
                assert_ne!(expected.source_hash, baseline.source_hash);
            }
            if matches!(case, 5 | 7..=11) {
                assert_ne!(expected.interface_hash, baseline.interface_hash);
            }
            let got = collected.source_algorithm_module_summary_candidate(&frontend, &identity);
            assert_eq!(got, Ok(Some(expected.clone())));
            assert_eq!(
                collected.source_algorithm_module_summary_candidate(&frontend, &identity),
                got
            );
            let mut invalid = identity.clone();
            invalid.package_version = Some(String::new());
            if case == 11 {
                let (first, first_collection, first_id, _) = original.as_ref().unwrap();
                assert_eq!(
                    first_collection.export_frontend_lexical_contributions(&frontend, &identity),
                    None
                );
                assert_eq!(
                    collected.export_frontend_lexical_contributions(first, first_id),
                    None
                );
                assert_eq!(
                    first_collection
                        .source_algorithm_module_summary_candidate(&frontend, &identity),
                    Ok(None)
                );
                assert_eq!(
                    first_collection.source_algorithm_module_summary_candidate(&frontend, &invalid),
                    Ok(None)
                );
                assert_eq!(
                    collected.source_algorithm_module_summary_candidate(first, first_id),
                    Ok(None)
                );
                let error = rows(&arena, first_collection.env(), &identity).unwrap_err();
                assert_eq!(
                    rows(&arena, first_collection.env(), &invalid).unwrap_err(),
                    error
                );
                let first_arena =
                    SurfaceResolvedArena::lower(first.ast.as_ref().unwrap(), &module).unwrap();
                assert!(rows(&first_arena, collected.env(), first_id).is_err());
            }
            assert_eq!(
                collected.export_frontend_lexical_contributions(&frontend, &invalid),
                None
            );
            assert_eq!(
                collected.source_algorithm_module_summary_candidate(&frontend, &invalid),
                Ok(None)
            );
            assert_eq!(
                rows(&arena, collected.env(), &invalid).unwrap_err(),
                invalid.canonical_json().unwrap_err().to_string()
            );
        } else {
            assert_eq!(
                collected.source_algorithm_module_summary_candidate(&frontend, &identity),
                Ok(None),
                "{case}"
            );
            match case {
                12 | 19 => {
                    assert!(
                        !frontend.preprocessed.import_stubs.is_empty()
                            || !shells.exports().is_empty()
                    );
                    assert_eq!(exported.unwrap(), None);
                }
                13 => {
                    assert!(!locals.user_symbols.is_empty());
                    assert_eq!(
                        lexical,
                        Some(vec![]),
                        "private lexical omission is not absence"
                    );
                    assert_eq!(
                        exported.unwrap(),
                        None,
                        "extra source also fails the row profile"
                    );
                    let (first, first_collection, first_id, _) = original.as_ref().unwrap();
                    let mut stale = first.clone();
                    stale.tokens.local_declarations = frontend.tokens.local_declarations.clone();
                    assert_eq!(
                        first_collection.export_frontend_lexical_contributions(&stale, first_id),
                        None
                    );
                    assert_eq!(
                        first_collection
                            .source_algorithm_module_summary_candidate(&stale, first_id),
                        Ok(None)
                    );
                }
                14 => {
                    assert!(!locals.operator_declarations.is_empty());
                    assert_eq!(lexical, None);
                }
                15 => assert_eq!(lexical, None),
                16 | 17 | 20 => assert_eq!(exported.unwrap(), None),
                18 => {
                    assert!(!frontend.diagnostics.is_empty());
                    assert_eq!(lexical, None);
                    let (first, first_collection, first_id, _) = original.as_ref().unwrap();
                    let mut diagnostic = first.clone();
                    diagnostic.diagnostics = frontend.diagnostics.clone();
                    assert_eq!(
                        first_collection
                            .export_frontend_lexical_contributions(&diagnostic, first_id),
                        None
                    );
                    assert_eq!(
                        first_collection
                            .source_algorithm_module_summary_candidate(&diagnostic, first_id),
                        Ok(None)
                    );
                }
                21 => assert!(!collected.diagnostics().is_empty()),
                _ => unreachable!(),
            }
        }
        assert_eq!((frontend, collected, identity), before);
    }
    let (first, collected, identity, _) = original.unwrap();
    for mutation in 0..5 {
        let mut stale = first.clone();
        match mutation {
            0 => stale.ast = None,
            1 => stale.source.source_hash = hash_text("stale"),
            2 => stale.source.source_text = "stale".into(),
            3 => stale.preprocessed.lexical_hash = hash_text("stale lexical text"),
            4 => stale.preprocessed.source_map.lexical_text_len += 1,
            _ => unreachable!(),
        }
        assert_eq!(
            collected.export_frontend_lexical_contributions(&stale, &identity),
            None
        );
        assert_eq!(
            collected.source_algorithm_module_summary_candidate(&stale, &identity),
            Ok(None)
        );
    }
}
#[test]
fn registration_uses_resolve_to_their_own_original_formals() {
    use crate::names::resolve_registration_parameter;
    use SurfaceNodeKind as K;
    use std::collections::BTreeSet;

    let text = concat!(
        include_str!(
            "../../../../tests/miz/pass/clusters/pass_advanced_semantics_functorial_registration_001.miz"
        ),
        "\n",
        include_str!(
            "../../../../tests/miz/pass/clusters/pass_advanced_semantics_reduce_registration_001.miz"
        ),
    );
    let (ast, _, _, symbols, source) = parsed_private_theorem_fixture(text);
    assert_eq!(symbols.registrations().len(), 2);
    let node = |id| ast.node_view(id).unwrap();
    let original_x = |id, start| {
        let token = node(id);
        assert_eq!(token.as_token().unwrap().text.as_ref(), "X");
        assert_eq!(&text[start..start + 1], "X");
        assert_eq!(token.range(), range(ast.source_id, start, start + 1));
        let resolved = source.resolved_node_for(id).unwrap();
        assert_eq!(
            source.arena().node(resolved).unwrap().origin().anchor(),
            &SourceAnchor::Range(token.range())
        );
        resolved
    };

    let mut formals = BTreeSet::new();
    let mut uses = BTreeSet::new();
    for block in ast
        .node_views()
        .filter_map(SurfaceNodeView::as_registration_block_item)
    {
        let [_, parameter, item, _, _] = block.children() else {
            panic!("expected one parameter and one registration")
        };
        let parameter = node(*parameter).as_registration_parameter().unwrap();
        let segment = node(parameter.children()[1])
            .as_qualified_variable_segment()
            .unwrap();
        let formal = original_x(
            segment.children()[0],
            parameter.range().start + "let ".len(),
        );
        assert!(resolve_registration_parameter(&source, formal).is_err());
        assert!(formals.insert(formal));

        let item = node(*item);
        let anchor = SourceAnchor::Range(item.range());
        assert!(
            symbols
                .registrations()
                .iter()
                .any(|entry| entry.origin().anchor() == &anchor)
        );
        let prefixes: &[&str] = match item.kind() {
            K::FunctorialRegistration => &["cluster CReg3: cbox "],
            K::ReductionRegistration => &["reduce CRed1: cbox2 ", "reduce CRed1: cbox2 X to "],
            _ => panic!("unexpected registration"),
        };
        let mut terms = item
            .child_views()
            .filter_map(SurfaceNodeView::as_term_expression);
        for prefix in prefixes {
            assert!(text[item.range().start..].starts_with(prefix));
            let operand = node(terms.next().unwrap().children()[0]);
            let reference = match operand.kind() {
                K::PrefixExpression(_) => node(operand.children()[1]),
                _ => operand,
            };
            let token = reference.as_term_reference().unwrap().children()[0];
            let occurrence = original_x(token, item.range().start + prefix.len());
            assert_eq!(
                resolve_registration_parameter(&source, occurrence),
                Ok(formal)
            );
            assert!(uses.insert(occurrence));
        }
        assert!(terms.next().is_none());
    }
    assert_eq!(formals.len(), 2);
    assert_eq!(uses.len(), 3);
}

#[test]
fn algorithm_ordinary_occurrences_retain_exact_source_targets() {
    use crate::names::{
        SourceVariableBindingKind as B, SourceVariableReferenceKind as R,
        SourceVariableScopeResolver, SourceVariableTypeRadix,
    };

    for (label, text, declarations, references) in [
        (
            "shadow_ghost_copies",
            "definition let a be object; terminating algorithm sample(a) -> object ensures result = a do ghost const before := a; var a := a; ghost var g := a; const c := a; a := c; assert not a = c; ghost const after := a; return a; end; end;",
            vec![
                (15, "a"),
                (104, "before"),
                (121, "a"),
                (139, "g"),
                (153, "c"),
                (199, "after"),
            ],
            vec![
                (57, "header", 15),
                (87, "term", 15),
                (114, "term", 15),
                (126, "term", 15),
                (144, "term", 121),
                (158, "term", 121),
                (161, "write", 121),
                (166, "term", 153),
                (180, "term", 121),
                (184, "term", 153),
                (208, "term", 121),
                (218, "term", 121),
            ],
        ),
        (
            "parameter_result",
            "definition let result be object; algorithm named(result) -> object do var result := result; return result; end; end;",
            vec![(15, "result"), (74, "result")],
            vec![(49, "header", 15), (84, "term", 15), (99, "term", 74)],
        ),
        (
            "local_result",
            "definition let a be object; algorithm ordinary(a) -> object ensures result = a do var result := a; result := a; assert result = a; return result; end; end;",
            vec![(15, "a"), (86, "result")],
            vec![
                (47, "header", 15),
                (77, "term", 15),
                (96, "term", 15),
                (99, "write", 86),
                (109, "term", 15),
                (119, "term", 86),
                (128, "term", 15),
                (138, "term", 86),
            ],
        ),
        (
            "while",
            include_str!(
                "../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz"
            ),
            vec![(17, "a"), (100, "x")],
            vec![
                (51, "header", 17),
                (85, "term", 17),
                (105, "term", 17),
                (122, "term", 100),
                (126, "term", 17),
                (147, "term", 100),
                (151, "term", 100),
                (160, "write", 100),
                (165, "term", 17),
                (188, "term", 100),
            ],
        ),
        (
            "choice",
            include_str!(
                "../../../../tests/miz/fail/algorithms/fail_proof_verification_algorithm_ensures_unprovable_001.miz"
            ),
            vec![(17, "a")],
            vec![(62, "header", 17), (96, "term", 17)],
        ),
        (
            "ghost",
            include_str!(
                "../../../../tests/miz/fail/algorithms/fail_type_elaboration_algorithm_ghost_isolation_001.miz"
            ),
            vec![(17, "a"), (96, "g"), (112, "x")],
            vec![
                (64, "header", 17),
                (101, "term", 17),
                (117, "term", 96),
                (131, "term", 112),
            ],
        ),
        (
            "break",
            include_str!(
                "../../../../tests/miz/fail/algorithms/fail_type_elaboration_algorithm_break_outside_loop_001.miz"
            ),
            vec![(17, "a")],
            vec![(63, "header", 17), (103, "term", 17)],
        ),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let expected_binders = declarations.iter().map(|(start, spelling)| {
            let matches = ast.node_views().filter(|node| {
                node.range() == SourceRange { source_id: ast.source_id, start: *start, end: start + spelling.len() }
                    && matches!(node.kind(), SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == *spelling)
            }).map(|node| node.id()).collect::<Vec<_>>();
            assert_eq!(matches.len(), 1, "{label} original binder {start}");
            matches[0]
        }).collect::<Vec<_>>();
        let definition = ast
            .node_views()
            .find(|node| matches!(node.kind(), SurfaceNodeKind::DefinitionBlockItem))
            .unwrap();
        let body = ast
            .node_views()
            .find(|node| matches!(node.kind(), SurfaceNodeKind::AlgorithmBody))
            .unwrap();
        let definition_scope = vec![u32::try_from(definition.id().index()).unwrap()];
        let body_scope = vec![
            definition_scope[0],
            u32::try_from(body.id().index()).unwrap(),
        ];
        let expected_references = references.iter().map(|(start, role, target)| {
            let target_index = declarations.iter().position(|(declaration, _)| declaration == target).unwrap();
            let spelling = declarations[target_index].1;
            let matches = ast.node_views().filter(|node| {
                node.range() == SourceRange { source_id: ast.source_id, start: *start, end: start + spelling.len() }
                    && match *role {
                        "header" => matches!(node.kind(), SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == spelling),
                        "term" => matches!(node.kind(), SurfaceNodeKind::TermReference),
                        "write" => matches!(node.kind(), SurfaceNodeKind::Lvalue),
                        _ => unreachable!(),
                    }
            }).map(|node| node.id()).collect::<Vec<_>>();
            assert_eq!(matches.len(), 1, "{label} original use {start}");
            (matches[0], target_index)
        }).collect::<Vec<_>>();
        let actual =
            SourceVariableScopeResolver::resolve_algorithm_occurrences(&arena, &env).unwrap();
        assert_eq!(actual.source_id(), ast.source_id);
        assert_eq!(actual.module_id(), &module);
        assert_eq!(actual.bindings().len(), declarations.len(), "{label}");
        assert_eq!(actual.references().len(), references.len(), "{label}");
        assert!(actual.thesis().is_none());
        assert!(actual.statements().is_empty());
        for (ordinal, (binding, (start, spelling))) in
            actual.bindings().iter().zip(&declarations).enumerate()
        {
            assert_eq!(binding.id().index(), ordinal);
            assert_eq!(binding.ordinal(), ordinal);
            assert_eq!(binding.node(), expected_binders[ordinal]);
            assert_eq!(binding.spelling(), *spelling);
            assert_eq!(
                binding.range(),
                SourceRange {
                    source_id: ast.source_id,
                    start: *start,
                    end: start + spelling.len()
                }
            );
            assert_eq!(
                binding.kind(),
                if ordinal == 0 {
                    B::DefinitionParameter
                } else {
                    B::AlgorithmLocal
                }
            );
            assert_eq!(
                binding.scope().path(),
                if ordinal == 0 {
                    &definition_scope
                } else {
                    &body_scope
                }
            );
            assert!(binding.arity().is_none());
            assert!(binding.captures().is_empty());
            if ordinal == 0 {
                let ty = binding.declared_type().unwrap();
                assert_eq!(ty.radix(), SourceVariableTypeRadix::Object);
                assert!(ty.attributes().is_empty());
            } else {
                assert!(binding.declared_type().is_none());
            }
        }
        for (ordinal, ((reference, (start, role, _)), (node, target_index))) in actual
            .references()
            .iter()
            .zip(&references)
            .zip(&expected_references)
            .enumerate()
        {
            let target = actual
                .bindings()
                .iter()
                .find(|binding| binding.id() == reference.binding())
                .unwrap();
            assert_eq!(target.node(), expected_binders[*target_index]);
            assert_eq!(reference.id().index(), ordinal);
            assert_eq!(reference.ordinal(), ordinal);
            assert_eq!(reference.node(), *node);
            assert_eq!(reference.spelling(), declarations[*target_index].1);
            assert_eq!(
                reference.range(),
                SourceRange {
                    source_id: ast.source_id,
                    start: *start,
                    end: start + declarations[*target_index].1.len()
                }
            );
            assert_eq!(
                reference.kind(),
                match *role {
                    "header" => R::AlgorithmParameter,
                    "term" => R::Term,
                    "write" => R::AlgorithmAssignmentTarget,
                    _ => unreachable!(),
                }
            );
            assert!(reference.kind().arity().is_none());
            let expected_scope = if *role == "header"
                || ast.node_views().any(|owner| {
                    matches!(owner.kind(), SurfaceNodeKind::AlgorithmEnsuresClause)
                        && owner.range().start <= *start
                        && *start < owner.range().end
                }) {
                &definition_scope
            } else {
                &body_scope
            };
            assert_eq!(reference.scope().path(), expected_scope);
        }
        assert_eq!(
            SourceVariableScopeResolver::resolve_algorithm_occurrences(&arena, &env).unwrap(),
            actual
        );
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn algorithm_ordinary_occurrences_refuse_visibility_and_profile_errors() {
    use crate::names::{SourceVariableScopeError as E, SourceVariableScopeResolver};
    let original = "definition let a be object; algorithm ordinary(a) -> object ensures result = a do var x := a; x := a; return x; end; end;";
    for (label, text, expected) in [
        (
            "header",
            original.replace("ordinary(a)", "ordinary(absent)"),
            E::UnresolvedReference,
        ),
        (
            "self_initializer",
            original.replace("var x := a", "var x := x"),
            E::UnresolvedReference,
        ),
        (
            "forward_initializer",
            original.replace("var x := a", "var x := later; var later := a"),
            E::UnresolvedReference,
        ),
        (
            "assignment",
            original.replace("x := a; return", "absent := a; return"),
            E::UnresolvedReference,
        ),
        (
            "return",
            original.replace("return x", "return absent"),
            E::UnresolvedReference,
        ),
        (
            "ensures_local",
            original.replace("result = a", "result = x"),
            E::UnresolvedReference,
        ),
        (
            "result_body",
            original.replace("return x", "return result"),
            E::UnresolvedReference,
        ),
        (
            "formal_type",
            original.replace("let a be object", "let a be set"),
            E::InvalidShape,
        ),
        (
            "result_formal_with_ensures",
            "definition let result be object; algorithm ordinary(result) -> object ensures result = result do var x := result; x := result; return x; end; end;".to_owned(),
            E::InvalidShape,
        ),
        (
            "literal",
            original.replace("return x", "return 0"),
            E::InvalidShape,
        ),
        (
            "extra_item",
            format!("{original} definition end;"),
            E::InvalidShape,
        ),
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), env.clone(), arena.clone());
        assert_eq!(
            SourceVariableScopeResolver::resolve_algorithm_occurrences(&arena, &env),
            Err(expected),
            "{label}"
        );
        assert_eq!(
            SourceVariableScopeResolver::resolve_algorithm_occurrences(&arena, &env),
            Err(expected),
            "{label} replay"
        );
        assert_eq!((ast, env, arena), before);
    }
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(original);
    let (_, _, _, foreign_env, _) =
        parsed_private_theorem_fixture(&original.replace("ordinary", "different"));
    let empty_env = SymbolEnv::new(module.clone(), SymbolEnvIndexes::default());
    let foreign_module = module_id("pkg", "foreign");
    let foreign_arena = SurfaceResolvedArena::lower(&ast, &foreign_module).unwrap();
    let before = (
        ast.clone(),
        env.clone(),
        arena.clone(),
        foreign_env.clone(),
        empty_env.clone(),
        foreign_arena.clone(),
    );
    for (source, symbols) in [
        (&arena, &foreign_env),
        (&arena, &empty_env),
        (&foreign_arena, &env),
    ] {
        let first = SourceVariableScopeResolver::resolve_algorithm_occurrences(source, symbols);
        assert!(first.is_err());
        assert_eq!(
            SourceVariableScopeResolver::resolve_algorithm_occurrences(source, symbols),
            first
        );
    }
    assert_eq!(
        (ast, env, arena, foreign_env, empty_env, foreign_arena),
        before
    );
}

#[test]
fn algorithm_ordinary_occurrences_reject_source_recovery_and_missing_write_token() {
    use crate::names::{SourceVariableScopeError, SourceVariableScopeResolver};
    let text = "definition let a be object; algorithm ordinary(a) -> object do var x := a; x := a; return x; var y := a; end; end;";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let before = (ast.clone(), env.clone(), arena.clone());
    assert_eq!(
        SourceVariableScopeResolver::resolve_algorithm_occurrences(&arena, &env)
            .unwrap()
            .bindings()
            .len(),
        3
    );
    for mutation in 0..4 {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut rebuilt = Vec::new();
        for node in ast.node_views() {
            let mut range = node.range();
            if mutation == 2 {
                // Exchange only the one-character assignment operands and descendants.
                range.start = match (range.start, range.end) {
                    (75, 76) => 80,
                    (80, 81) => 75,
                    _ => range.start,
                };
                range.end = range.start + (node.range().end - node.range().start);
            }
            let children = node
                .children()
                .iter()
                .map(|id| rebuilt[id.index()])
                .collect();
            let replacement = match node.kind() {
                SurfaceNodeKind::Token(token) if mutation == 1 && node.range().start == 15 => {
                    builder.add_recovered_token(token.kind, token.text.clone(), range)
                }
                SurfaceNodeKind::Token(token) if mutation == 3 && node.range().start == 97 => {
                    assert_eq!(token.text.as_ref(), "y");
                    builder.add_token(token.kind, "x", range)
                }
                SurfaceNodeKind::Token(token) => {
                    builder.add_token(token.kind, token.text.clone(), range)
                }
                SurfaceNodeKind::Lvalue if mutation == 0 => {
                    builder.add_node(node.kind().clone(), range, Vec::new())
                }
                kind => builder.add_node(kind.clone(), range, children),
            };
            rebuilt.push(replacement);
        }
        let changed = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&changed, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&changed, &shells, namespace.clone())
                .collect(&module);
        let changed_arena = SurfaceResolvedArena::lower(&changed, &module).unwrap();
        if mutation >= 2 {
            assert!(collected.diagnostics().is_empty());
            if mutation == 2 {
                assert_eq!(collected.env(), &env);
            }
            crate::symbols::validate_source_symbol_env(&changed_arena, collected.env()).unwrap();
        }
        let changed_before = (changed.clone(), collected.clone(), changed_arena.clone());
        let first = SourceVariableScopeResolver::resolve_algorithm_occurrences(
            &changed_arena,
            collected.env(),
        );
        assert!(first.is_err(), "source mutation {mutation}");
        if mutation >= 2 {
            assert_eq!(first, Err(SourceVariableScopeError::InvalidShape));
        }
        assert_eq!(
            SourceVariableScopeResolver::resolve_algorithm_occurrences(
                &changed_arena,
                collected.env()
            ),
            first
        );
        assert_eq!((changed, collected, changed_arena), changed_before);
    }
    assert_eq!((ast, env, arena), before);
}

#[test]
fn binder_candidates_and_constructor_formals_keep_original_sites() {
    use crate::names::{
        SourceFunctionBinderPosition, SourceVariableBindingKind, SourceVariableScopeError,
        SourceVariableScopeInput, SourceVariableScopeResolver,
    };
    use crate::symbols::{source_constructor_formals, source_function_binder_candidates};

    let text = "definition let T be type; let a be T; let z be object;
        private struct Spindle[T,z,a] where field axle -> set; end; end;
        reserve a,z for set;
        theorem Twists: (z,a) |-> a = (a,z) |-> a;";
    let (ast, module, _, symbols, source) = parsed_private_theorem_fixture(text);
    let original = |site: &str| {
        let start = text.find(site).unwrap();
        let token = ast
            .node_views()
            .find(|node| node.range().start == start && node.as_token().is_some())
            .unwrap();
        source.resolved_node_for(token.id()).unwrap()
    };
    let owner = symbols
        .symbols()
        .iter()
        .find(|entry| entry.kind() == SymbolKind::Structure)
        .unwrap();
    let structure = ast
        .node_views()
        .find(|node| node.kind() == &SurfaceNodeKind::StructureDefinition)
        .unwrap();
    assert_eq!(
        owner.origin().anchor(),
        &SourceAnchor::Range(structure.range())
    );
    let ty = original("T be type");
    assert_eq!(
        source_constructor_formals(&source, &symbols, owner.symbol()).unwrap(),
        [
            (ty, None),
            (original("z be object"), Some(original("object;"))),
            (original("a be T"), Some(ty)),
        ]
    );
    let theorem = symbols
        .symbols()
        .iter()
        .find(|entry| entry.kind() == SymbolKind::Theorem)
        .unwrap();
    assert!(source_constructor_formals(&source, &symbols, theorem.symbol()).is_err());

    let candidates = source_function_binder_candidates(&source, &symbols).unwrap();
    assert_eq!(candidates.len(), 2);
    let scope = SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
        &ast, &module, &symbols,
    ))
    .unwrap();
    assert_eq!(scope.function_binders(), candidates);
    let [left, right] = scope.references() else {
        panic!("expected both bodies")
    };
    assert_ne!(left.binding(), right.binding());
    for (candidate, reference, site, index) in [
        (&candidates[0], left, "(z,a) |-> a", 1),
        (&candidates[1], right, "(a,z) |-> a", 0),
    ] {
        let root = ast.node_view(candidate.node()).unwrap();
        assert_eq!(root.kind(), &SurfaceNodeKind::BinderExpression);
        assert_eq!(root.range().start, text.find(site).unwrap());
        assert_eq!(
            candidate.position(),
            &SourceFunctionBinderPosition::Mathematical
        );
        let [_, first, _, second, _, _, body] = root.children() else {
            panic!("expected a two-head binder")
        };
        assert_eq!(candidate.heads(), [*first, *second]);
        assert_eq!(candidate.body(), *body);
        let binding = &scope.bindings()[reference.binding().index()];
        assert_eq!(binding.kind(), SourceVariableBindingKind::FunctionBinder);
        assert_eq!(binding.node(), candidate.heads()[index]);
        assert_eq!(reference.scope(), binding.scope());
        assert_ne!(binding.scope(), candidate.incoming_scope());
        let (outer, _) = binding.function_binder_source().unwrap();
        let reserve = &scope.bindings()[outer.index()];
        assert_eq!(reserve.kind(), SourceVariableBindingKind::Reserve);
        assert_eq!(reserve.scope(), candidate.incoming_scope());
        assert_eq!(
            source.resolved_node_for(reserve.node()),
            Some(original("a,z for set"))
        );
        assert_eq!(reference.range(), ast.node_view(*body).unwrap().range());
    }

    // The constructor's same-spelled formals cannot supply outer head types.
    let unreserved = text.replace("reserve a,z for set;", "");
    let (ast, module, _, symbols, source) = parsed_private_theorem_fixture(&unreserved);
    assert_eq!(
        source_function_binder_candidates(&source, &symbols)
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
            &ast, &module, &symbols,
        )),
        Err(SourceVariableScopeError::UnresolvedReference)
    );
}

#[test]
fn pattern_binder_intake_original_fixture() {
    use crate::names::SourceFunctionBinderPosition as Position;
    for (pattern, expected_groups, expected_names) in [
        ("x |-> body", vec![vec!["x"]], vec!["x", "body"]),
        (
            "(x,y) |-> body",
            vec![vec!["x", "y"]],
            vec!["x", "y", "body"],
        ),
        ("((x |-> (x)))", vec![vec!["x"]], vec!["x", "x"]),
        (
            "(x,y) |-> (z |-> x)",
            vec![vec!["x", "y"], vec!["z"]],
            vec!["x", "y", "z", "x"],
        ),
    ] {
        let text = format!(
            "definition let n be object; algorithm inspect(n) -> object do match n do case {pattern} do return n; end; end; return n; end; end;"
        );
        let (ast, _, _, symbols, source) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), symbols.clone(), source.clone());
        let actual = crate::symbols::source_function_binder_candidates(&source, &symbols).unwrap();
        assert_eq!(
            actual,
            crate::symbols::source_function_binder_candidates(&source, &symbols).unwrap()
        );
        let case = ast
            .node_views()
            .find(|node| node.kind() == &SurfaceNodeKind::MatchCase)
            .unwrap();
        let pattern = ast
            .node_views()
            .find(|node| {
                node.kind() == &SurfaceNodeKind::TermExpression
                    && node.range().start == text.find("case ").unwrap() + 5
            })
            .unwrap();
        let branch = case
            .children()
            .iter()
            .copied()
            .find(|id| {
                ast.node_view(*id).unwrap().kind() == &SurfaceNodeKind::AlgorithmStatementList
            })
            .unwrap();
        let spelling = |id| {
            ast.node_view(id)
                .unwrap()
                .as_token()
                .unwrap()
                .text
                .to_string()
        };
        assert_eq!(
            actual
                .iter()
                .map(|candidate| candidate
                    .heads()
                    .iter()
                    .copied()
                    .map(spelling)
                    .collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            expected_groups
        );
        for candidate in &actual {
            let root = ast.node_view(candidate.node()).unwrap();
            assert_eq!(root.kind(), &SurfaceNodeKind::BinderExpression);
            assert_eq!(Some(&candidate.body()), root.children().last());
            let Position::Pattern {
                case: actual_case,
                pattern: actual_pattern,
                branch: actual_branch,
                names,
            } = candidate.position()
            else {
                panic!("pattern provenance: {pattern:?}")
            };
            assert_eq!(
                (*actual_case, *actual_pattern, *actual_branch),
                (case.id(), pattern.id(), branch)
            );
            assert_eq!(
                names.iter().copied().map(spelling).collect::<Vec<_>>(),
                expected_names
            );
            assert!(
                names
                    .windows(2)
                    .all(|pair| ast.node_view(pair[0]).unwrap().range().start
                        < ast.node_view(pair[1]).unwrap().range().start)
            );
        }
        assert_eq!((ast, symbols, source), before);
    }
}

#[test]
fn fresh_function_binders_preserve_source_identity_types_scopes_and_captures() {
    use crate::names::{
        SourceVariableBindingKind as B, SourceVariableScopeInput, SourceVariableScopeResolver,
        SourceVariableTypeRadix as T,
    };
    use crate::symbols::{source_proof_scope_maps, validate_source_proof_occurrences};
    for (
        text,
        declarations,
        targets,
        captures,
        binding_paths,
        reference_paths,
        body_positions,
        origins,
    ) in [
        (
            "reserve x for set; reserve y,z for object; theorem B: x = x proof let x be object; thus x = x; thus (x,y) |-> x = y |-> x |-> y; thus (x |-> x) = (x |-> y); thus x = y; end;",
            vec![
                ("x", 0, B::Reserve, T::Set),
                ("y", 0, B::Reserve, T::Object),
                ("z", 0, B::Reserve, T::Object),
                ("x", 3, B::Let, T::Object),
                ("x", 6, B::FunctionBinder, T::Object),
                ("y", 1, B::FunctionBinder, T::Object),
                ("y", 2, B::FunctionBinder, T::Object),
                ("x", 8, B::FunctionBinder, T::Object),
                ("x", 9, B::FunctionBinder, T::Object),
                ("x", 11, B::FunctionBinder, T::Object),
            ],
            vec![0, 0, 3, 3, 4, 6, 8, 1, 3, 1],
            None,
            // The proof is theorem child 4. Binder bodies use child 6, then
            // child 2; sibling collisions at child 2 allocate 7 and 8.
            vec![
                vec![],
                vec![],
                vec![],
                vec![4],
                vec![4, 6],
                vec![4, 6],
                vec![4, 2],
                vec![4, 2, 2],
                vec![4, 7],
                vec![4, 8],
            ],
            vec![
                vec![],
                vec![],
                vec![4],
                vec![4],
                vec![4, 6],
                vec![4, 2, 2],
                vec![4, 7],
                vec![4, 8],
                vec![4],
                vec![4],
            ],
            vec![6, 2, 2, 2, 2],
            vec![(3, 2), (1, 1), (1, 1), (3, 2), (3, 2), (3, 2)],
        ),
        (
            "reserve x,y for set; theorem B: x = y proof deffunc F(n be object) -> set equals x |-> {x,y}; thus x = y; end;",
            vec![
                ("x", 0, B::Reserve, T::Set),
                ("y", 0, B::Reserve, T::Set),
                ("F", 0, B::InlineFunctor, T::Set),
                ("n", 0, B::InlineParameter, T::Object),
                ("x", 2, B::FunctionBinder, T::Set),
            ],
            vec![0, 1, 4, 1, 0, 1],
            Some((2, vec![1])),
            // The Inline definition is proof child 1; its Binder body is child 2.
            vec![vec![], vec![], vec![4], vec![4, 1], vec![4, 1, 2]],
            vec![
                vec![],
                vec![],
                vec![4, 1, 2],
                vec![4, 1, 2],
                vec![4],
                vec![4],
            ],
            vec![2],
            vec![(0, 0)],
        ),
        (
            "reserve x,y for set; reserve z for object; lemma B: (z,x,y) |-> {x,y,z} = x;",
            vec![
                ("x", 0, B::Reserve, T::Set),
                ("y", 0, B::Reserve, T::Set),
                ("z", 0, B::Reserve, T::Object),
                ("z", 1, B::FunctionBinder, T::Object),
                ("x", 1, B::FunctionBinder, T::Set),
                ("y", 1, B::FunctionBinder, T::Set),
            ],
            vec![4, 5, 3, 0],
            None,
            // The lemma has no proof boundary; the ordered ternary body is child 8.
            vec![vec![], vec![], vec![], vec![8], vec![8], vec![8]],
            vec![vec![8], vec![8], vec![8], vec![]],
            vec![8],
            vec![(2, 1), (0, 0), (1, 0)],
        ),
    ] {
        for text in [
            text.to_owned(),
            text.replace(' ', "\n  "),
            text.replace('x', "u").replace('y', "v").replace('z', "w"),
        ] {
            let renamed = text.contains("reserve u");
            let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
            let pristine = (ast.clone(), env.clone(), arena.clone());
            let mut expected_nodes = Vec::new();
            for (spelling, occurrence, _, _) in &declarations {
                let spelling = if renamed {
                    match *spelling {
                        "x" => "u",
                        "y" => "v",
                        "z" => "w",
                        other => other,
                    }
                } else {
                    spelling
                };
                let starts = text
                    .match_indices(spelling)
                    .filter(|(start, _)| {
                        let bytes = text.as_bytes();
                        (*start == 0 || !bytes[*start - 1].is_ascii_alphanumeric())
                            && (*start + spelling.len() == bytes.len()
                                || !bytes[*start + spelling.len()].is_ascii_alphanumeric())
                    })
                    .map(|(start, _)| start)
                    .collect::<Vec<_>>();
                let start = starts[*occurrence];
                let range = SourceRange {
                    source_id: ast.source_id,
                    start,
                    end: start + spelling.len(),
                };
                let nodes = ast.node_views().filter(|node| node.range() == range && matches!(node.kind(), SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::Identifier && token.text.as_ref() == spelling)).collect::<Vec<_>>();
                assert_eq!(nodes.len(), 1);
                expected_nodes.push(nodes[0].id());
            }
            let mut uses = ast
                .node_views()
                .filter(|node| matches!(node.kind(), SurfaceNodeKind::TermReference))
                .collect::<Vec<_>>();
            uses.sort_by_key(|node| node.range().start);
            assert_eq!(uses.len(), targets.len());
            let mut binders = ast
                .node_views()
                .filter(|node| matches!(node.kind(), SurfaceNodeKind::BinderExpression))
                .collect::<Vec<_>>();
            binders.sort_by_key(|node| node.range().start);
            assert_eq!(
                binders
                    .iter()
                    .map(|node| node.children().len() - 1)
                    .collect::<Vec<_>>(),
                body_positions
            );
            let mut type_nodes = ast
                .node_views()
                .filter(|node| node.kind() == &SurfaceNodeKind::TypeExpression)
                .collect::<Vec<_>>();
            type_nodes.sort_by_key(|node| node.range().start);
            if let Some(proof) = ast
                .node_views()
                .find(|node| matches!(node.kind(), SurfaceNodeKind::ProofBlock))
            {
                let theorem = ast
                    .node_views()
                    .find(|node| matches!(node.kind(), SurfaceNodeKind::TheoremItem))
                    .unwrap();
                assert_eq!(theorem.children()[4], proof.id());
                if let Some(inline) = ast
                    .node_views()
                    .find(|node| matches!(node.kind(), SurfaceNodeKind::InlineFunctorDefinition))
                {
                    assert_eq!(proof.children()[1], inline.id());
                }
            }
            for resolve in [
                SourceVariableScopeResolver::resolve_occurrences,
                SourceVariableScopeResolver::resolve_proof_occurrences,
                SourceVariableScopeResolver::resolve_proof_bindings,
            ] {
                let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
                assert_eq!(
                    actual.bindings().len(),
                    declarations.len(),
                    "fresh head identities: {text}"
                );
                assert_eq!(actual.source_id(), ast.source_id);
                assert_eq!(actual.module_id(), &module);
                assert!(actual.thesis().is_none());
                assert!(actual.statements().is_empty());
                validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
                let (scopes, _) = source_proof_scope_maps(&arena, &env, &actual).unwrap();
                assert_eq!(actual.function_binders().len(), binders.len());
                for (candidate, binder) in actual.function_binders().iter().zip(&binders) {
                    let heads = binder.children()[..binder.children().len() - 1]
                        .iter()
                        .copied()
                        .filter(|id| {
                            ast.node_view(*id)
                                .unwrap()
                                .as_token()
                                .is_some_and(|token| token.kind == SurfaceTokenKind::Identifier)
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(candidate.node(), binder.id());
                    assert_eq!(
                        candidate.position(),
                        &crate::names::SourceFunctionBinderPosition::Mathematical
                    );
                    assert_eq!(candidate.heads(), heads);
                    let head_ordinal = expected_nodes
                        .iter()
                        .position(|node| *node == heads[0])
                        .unwrap();
                    let mut incoming_path = binding_paths[head_ordinal].clone();
                    incoming_path.pop();
                    assert_eq!(candidate.incoming_scope().path(), incoming_path);
                    assert_eq!(candidate.body(), *binder.children().last().unwrap());
                    assert_eq!(candidate.incoming_scope(), &scopes[&binder.id()]);
                    assert_eq!(
                        scopes[&candidate.body()].path().len(),
                        candidate.incoming_scope().path().len() + 1
                    );
                }
                let mut fresh_origins = origins.iter();
                for (ordinal, (binding, (_, _, kind, radix))) in
                    actual.bindings().iter().zip(&declarations).enumerate()
                {
                    let token = ast.node_view(expected_nodes[ordinal]).unwrap();
                    assert_eq!(binding.id().index(), ordinal);
                    assert_eq!(binding.ordinal(), ordinal);
                    assert_eq!(binding.node(), token.id());
                    assert_eq!(binding.range(), token.range());
                    assert_eq!(binding.spelling(), token.as_token().unwrap().text.as_ref());
                    assert_eq!(binding.kind(), *kind);
                    if *kind == B::FunctionBinder {
                        let (outer, physical) = *fresh_origins.next().unwrap();
                        let physical = type_nodes[physical];
                        assert_eq!(
                            binding.function_binder_source(),
                            Some((actual.bindings()[outer].id(), physical.id()))
                        );
                        assert_eq!(
                            &text[physical.range().start..physical.range().end],
                            match radix {
                                T::Set => "set",
                                T::Object => "object",
                            }
                        );
                    } else {
                        assert!(binding.function_binder_source().is_none());
                    }
                    assert_eq!(binding.scope().path(), binding_paths[ordinal]);
                    let mut token_path = binding_paths[ordinal].clone();
                    if *kind == B::FunctionBinder {
                        token_path.pop();
                    }
                    if *kind == B::InlineFunctor {
                        token_path.push(1);
                    }
                    assert_eq!(scopes[&token.id()].path(), token_path);
                    assert_eq!(binding.declared_type().unwrap().radix(), *radix);
                    assert!(binding.declared_type().unwrap().attributes().is_empty());
                    assert_eq!(binding.arity(), (*kind == B::InlineFunctor).then_some(1));
                    let expected_captures = captures
                        .as_ref()
                        .filter(|(owner, _)| *owner == ordinal)
                        .map(|(_, ids)| ids.clone())
                        .unwrap_or_default();
                    assert_eq!(
                        binding
                            .captures()
                            .iter()
                            .map(|id| id.index())
                            .collect::<Vec<_>>(),
                        expected_captures
                    );
                    if *kind == B::FunctionBinder {
                        let owner = ast
                            .node_views()
                            .find(|node| {
                                matches!(node.kind(), SurfaceNodeKind::BinderExpression)
                                    && node.children().contains(&token.id())
                            })
                            .unwrap();
                        let body = *owner.children().last().unwrap();
                        assert_eq!(scopes[&body].path(), binding_paths[ordinal]);
                        assert_eq!(scopes[&owner.id()].path(), token_path);
                        assert!(
                            binding.id()
                                != actual
                                    .bindings()
                                    .iter()
                                    .find(|other| other.spelling() == binding.spelling())
                                    .unwrap()
                                    .id()
                        );
                    }
                }
                assert_eq!(actual.references().len(), targets.len());
                for (ordinal, ((reference, node), target)) in actual
                    .references()
                    .iter()
                    .zip(&uses)
                    .zip(&targets)
                    .enumerate()
                {
                    assert_eq!(reference.id().index(), ordinal);
                    assert_eq!(reference.ordinal(), ordinal);
                    assert_eq!(reference.node(), node.id());
                    assert_eq!(reference.range(), node.range());
                    assert_eq!(reference.spelling(), actual.bindings()[*target].spelling());
                    assert_eq!(reference.binding(), actual.bindings()[*target].id());
                    assert_eq!(reference.scope().path(), reference_paths[ordinal]);
                    assert_eq!(scopes[&node.id()].path(), reference_paths[ordinal]);
                    assert_eq!(
                        reference.kind(),
                        crate::names::SourceVariableReferenceKind::Term
                    );
                    assert!(
                        reference
                            .scope()
                            .path()
                            .starts_with(actual.bindings()[*target].scope().path())
                    );
                }
                assert_eq!(
                    resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap(),
                    actual
                );
            }
            assert_eq!((ast, env, arena), pristine);
        }
    }
}

#[test]
fn fresh_function_binders_refuse_unsupported_sources_and_protect_legacy_output() {
    use crate::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
    for text in [
        "theorem B: x |-> x = 0;",
        "theorem B: x |-> x = 0; reserve x for set;",
        "theorem B: 0 = 0 proof thus x |-> x = 0; let x be set; end;",
        "theorem B: 0 = 0 proof let x; thus x |-> x = 0; end;",
        "reserve x for set; theorem B: 0 = 0 proof set x = 0; thus x |-> x = 0; end;",
        "reserve x for set; theorem B: 0 = 0 proof reconsider x = 0 as set; thus x |-> x = 0; end;",
        "reserve x for set; theorem B: 0 = 0 proof given x be set such that x = x; thus x |-> x = 0; end;",
        "reserve x for set; theorem B: 0 = 0 proof consider x be set such that x = x by B; thus x |-> x = 0; end;",
        "reserve x for set; theorem B: 0 = 0 proof take x = 0; thus x |-> x = 0; end;",
        "reserve x for set; theorem B: 0 = 0 proof deffunc F(x be set) -> set equals x |-> x; thus 0 = 0; end;",
        "reserve x for set; theorem B: for x being object holds x |-> x = 0;",
        "reserve x for set; set f = x |-> x;",
        "reserve x for expr of set; theorem B: x |-> x = x;",
        "reserve x for set; theorem B: (x |-> x) qua expr of set = x;",
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(text);
        let pristine = (ast.clone(), env.clone(), arena.clone());
        for resolve in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
            SourceVariableScopeResolver::resolve_proof_bindings,
        ] {
            assert!(
                resolve(SourceVariableScopeInput::new(&ast, &module, &env)).is_err(),
                "{text}"
            );
        }
        assert_eq!((ast, env, arena), pristine);
    }
    for text in [
        "reserve x for set; theorem B: x |-> x = x;",
        "reserve x for set; theorem B: x = x proof thus x |-> x = x; end;",
    ] {
        let (ast, module, _, env, _) = parsed_private_theorem_fixture(text);
        assert!(
            SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
                &ast, &module, &env
            ))
            .is_ok()
        );
        assert!(
            SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
                &ast, &module, &env
            ))
            .is_err(),
            "legacy must not flatten {text}"
        );
    }
    let (ast, module, _, env, _) = parsed_private_theorem_fixture(
        "reserve x for set; theorem B: x = x proof thus x = x; end;",
    );
    assert!(
        SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(&ast, &module, &env))
            .is_ok()
    );
    let (ast, module, _, env, _) = parsed_private_theorem_fixture(
        "definition let x be set; func F: f x -> set equals x |-> x; end; reserve y for set; theorem B: y = y;",
    );
    for resolve in [
        SourceVariableScopeResolver::resolve,
        SourceVariableScopeResolver::resolve_occurrences,
        SourceVariableScopeResolver::resolve_proof_occurrences,
        SourceVariableScopeResolver::resolve_proof_bindings,
    ] {
        let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
        assert_eq!(actual.bindings().len(), 1);
        assert_eq!(actual.bindings()[0].spelling(), "y");
    }
}

#[test]
fn fresh_function_binders_inherit_prior_defaults_and_nested_head_types() {
    use crate::names::{
        SourceVariableScopeInput, SourceVariableScopeResolver, SourceVariableTypeRadix as T,
    };
    for (text, types, targets) in [
        (
            "reserve x for set; theorem B: x = x proof let x; thus x |-> x |-> x = x; end;",
            vec![T::Set, T::Set, T::Set],
            vec![0, 0, 3, 1],
        ),
        (
            "reserve x for set; theorem B: x = x proof let x be set; thus x |-> x |-> x = x; end;",
            vec![T::Set, T::Set, T::Set],
            vec![0, 0, 3, 1],
        ),
        (
            "reserve x for set; theorem B: x = x proof let x be object; thus x |-> x |-> x = x; end;",
            vec![T::Object, T::Object, T::Object],
            vec![0, 0, 3, 1],
        ),
    ] {
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(text);
        for resolve in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
            SourceVariableScopeResolver::resolve_proof_bindings,
        ] {
            let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
            assert_eq!(actual.bindings().len(), 4);
            let mut physical_types = ast
                .node_views()
                .filter(|node| node.kind() == &SurfaceNodeKind::TypeExpression)
                .collect::<Vec<_>>();
            physical_types.sort_by_key(|node| node.range().start);
            let physical = physical_types[usize::from(!text.contains("let x;"))];
            assert_eq!(
                actual.bindings()[2].function_binder_source(),
                Some((actual.bindings()[1].id(), physical.id()))
            );
            assert_eq!(
                actual.bindings()[3].function_binder_source(),
                Some((actual.bindings()[2].id(), physical.id()))
            );
            assert!(actual.bindings()[1].function_binder_source().is_none());
            if text.contains("let x be set") {
                assert_ne!(physical_types[0].id(), physical_types[1].id());
                assert_ne!(physical_types[0].range(), physical_types[1].range());
                assert_eq!(
                    &text[physical_types[0].range().start..physical_types[0].range().end],
                    &text[physical_types[1].range().start..physical_types[1].range().end]
                );
            }
            assert_eq!(
                actual.bindings()[0].declared_type().unwrap().radix(),
                T::Set
            );
            for (binding, radix) in actual.bindings().iter().skip(1).zip(&types) {
                if binding.kind() == crate::names::SourceVariableBindingKind::Let
                    && text.contains("let x;")
                {
                    assert!(binding.declared_type().is_none());
                } else {
                    assert_eq!(binding.declared_type().unwrap().radix(), *radix);
                }
            }
            assert_eq!(
                actual
                    .references()
                    .iter()
                    .map(|r| r.binding().index())
                    .collect::<Vec<_>>(),
                targets
            );
            assert!(
                actual.bindings()[3]
                    .scope()
                    .path()
                    .starts_with(actual.bindings()[2].scope().path())
            );
            assert_eq!(
                actual.bindings()[3].scope().path().len(),
                actual.bindings()[2].scope().path().len() + 1
            );
            crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
        }
    }
}

#[test]
fn fresh_function_binders_keep_ordinary_type_annotations_mathematical() {
    use crate::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
    for term in ["x |-> x qua set", "(x |-> x) qua set"] {
        let text = format!("reserve x for set; theorem B: {term} = x;");
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        for resolve in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
            SourceVariableScopeResolver::resolve_proof_bindings,
        ] {
            let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
            assert_eq!(actual.bindings().len(), 2);
            assert_eq!(
                actual
                    .references()
                    .iter()
                    .map(|r| r.binding().index())
                    .collect::<Vec<_>>(),
                [1, 0]
            );
            crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
        }
    }
}

#[test]
fn fresh_function_binders_see_incoming_initializer_and_sibling_contexts() {
    use crate::names::{
        SourceVariableScopeInput, SourceVariableScopeResolver, SourceVariableTypeRadix,
    };
    for declaration in [
        "take x = (x |-> x);",
        "set x = (x |-> x);",
        "reconsider x = (x |-> x) as set;",
    ] {
        let text =
            format!("reserve x for set; theorem B: x = x proof {declaration} thus x = x; end;");
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        for (profile, resolve) in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
            SourceVariableScopeResolver::resolve_proof_bindings,
        ]
        .into_iter()
        .enumerate()
        {
            let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
            let named_take = declaration.starts_with("take") && profile < 2;
            let head = if named_take { 1 } else { 2 };
            assert_eq!(actual.bindings().len(), head + 1);
            assert_eq!(
                format!("{:?}", actual.bindings()[head].kind()),
                "FunctionBinder"
            );
            assert_eq!(
                actual.bindings()[head].declared_type().unwrap().radix(),
                SourceVariableTypeRadix::Set
            );
            assert_eq!(
                actual
                    .references()
                    .iter()
                    .map(|r| r.binding().index())
                    .collect::<Vec<_>>(),
                [
                    0,
                    0,
                    head,
                    if named_take { 0 } else { 1 },
                    if named_take { 0 } else { 1 }
                ]
            );
            crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
        }
    }
    let text = "reserve x for set; theorem B: x = x proof now given x be object such that x = x; thus x = x; end; thus x |-> x = x; end;";
    let (ast, module, _, env, arena) = parsed_private_theorem_fixture(text);
    for (profile, resolve) in [
        SourceVariableScopeResolver::resolve_occurrences,
        SourceVariableScopeResolver::resolve_proof_occurrences,
        SourceVariableScopeResolver::resolve_proof_bindings,
    ]
    .into_iter()
    .enumerate()
    {
        let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
        let head = actual.bindings().last().unwrap();
        assert_eq!(
            head.kind(),
            crate::names::SourceVariableBindingKind::FunctionBinder
        );
        assert_eq!(
            head.declared_type().unwrap().radix(),
            SourceVariableTypeRadix::Set
        );
        assert_eq!(
            actual.references().last().unwrap().binding(),
            actual.bindings()[0].id()
        );
        if profile == 0 {
            // The legacy occurrence profile omits Given rows; native replay
            // authenticates the two proof occurrence profiles.
            assert!(
                crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).is_err()
            );
        } else {
            crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
        }
    }
}

#[test]
fn fresh_function_binder_free_references_see_prior_initializer_values() {
    use crate::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
    for declaration in ["set x = y |-> x;", "reconsider x = y |-> x as set;"] {
        let text = format!(
            "reserve y for set; theorem B: 0 = 0 proof let x be set; now {declaration} thus x = x; end; thus x = x; end;"
        );
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        for resolve in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
            SourceVariableScopeResolver::resolve_proof_bindings,
        ] {
            let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
            assert_eq!(actual.bindings().len(), 4);
            assert_eq!(
                actual
                    .references()
                    .iter()
                    .map(|reference| reference.binding().index())
                    .collect::<Vec<_>>(),
                [1, 2, 2, 1, 1],
                "{declaration}"
            );
            assert_eq!(
                actual.bindings()[3].kind(),
                crate::names::SourceVariableBindingKind::FunctionBinder
            );
            assert!(
                actual.bindings()[1].scope().path().len()
                    < actual.bindings()[2].scope().path().len()
            );
            crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
        }
    }
}

#[test]
fn fresh_function_binder_free_references_refuse_omitted_witness_winners() {
    use crate::names::{
        SourceVariableBindingKind as B, SourceVariableScopeInput, SourceVariableScopeResolver,
    };
    for (declaration, kind, first_supported) in [
        ("take y = 0;", B::NamedWitness, 2),
        ("given y be set such that y = y;", B::GivenWitness, 1),
        (
            "consider y be set such that y = y by B;",
            B::ConsiderWitness,
            1,
        ),
    ] {
        let text = format!(
            "reserve x,y for set; theorem B: 0 = 0 proof {declaration} thus x |-> y = 0; end;"
        );
        let (ast, module, _, env, arena) = parsed_private_theorem_fixture(&text);
        let pristine = (ast.clone(), env.clone(), arena.clone());
        for (profile, resolve) in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
            SourceVariableScopeResolver::resolve_proof_bindings,
        ]
        .into_iter()
        .enumerate()
        {
            let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env));
            if profile < first_supported {
                assert!(
                    actual.is_err(),
                    "omitted {kind:?} winner in profile {profile}"
                );
            } else {
                let actual = actual.unwrap();
                assert_eq!(actual.bindings().len(), 4);
                assert_eq!(actual.bindings()[2].kind(), kind);
                assert_eq!(actual.bindings()[3].kind(), B::FunctionBinder);
                assert_eq!(
                    actual
                        .references()
                        .iter()
                        .map(|reference| reference.binding().index())
                        .collect::<Vec<_>>(),
                    if kind == B::NamedWitness {
                        vec![2]
                    } else {
                        vec![2, 2, 2]
                    }
                );
                crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
                assert_eq!(
                    resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap(),
                    actual
                );
            }
        }
        assert_eq!((ast, env, arena), pristine);
        let (ast, module, _, env, arena) =
            parsed_private_theorem_fixture(&text.replace("x |-> y", "y"));
        for (profile, resolve) in [
            SourceVariableScopeResolver::resolve_occurrences,
            SourceVariableScopeResolver::resolve_proof_occurrences,
            SourceVariableScopeResolver::resolve_proof_bindings,
        ]
        .into_iter()
        .enumerate()
        {
            let actual = resolve(SourceVariableScopeInput::new(&ast, &module, &env)).unwrap();
            assert_eq!(
                actual.references().last().unwrap().binding().index(),
                if profile < first_supported { 1 } else { 2 }
            );
            if profile >= first_supported {
                crate::symbols::validate_source_proof_occurrences(&arena, &env, &actual).unwrap();
            }
        }
    }
}

fn algorithm_inventory_node_at(
    ast: &SurfaceAst,
    start: usize,
    text: &str,
    kind: SurfaceNodeKind,
) -> mizar_syntax::SurfaceNodeId {
    let matches = ast
        .node_views()
        .filter(|node| {
            node.kind() == &kind
                && node.range().start == start
                && node.range().end == start + text.len()
        })
        .map(|node| node.id())
        .collect::<Vec<_>>();
    assert_eq!(matches.len(), 1, "original {kind:?} at {start}: {text}");
    matches[0]
}

fn assert_algorithm_inventory_call(
    ast: &SurfaceAst,
    call: &crate::symbols::SourceAlgorithmCallSite,
    start: usize,
    application: &str,
    callee: &str,
    arguments: &[(usize, &str)],
) {
    assert_eq!(
        call.application(),
        algorithm_inventory_node_at(ast, start, application, SurfaceNodeKind::ApplicationTerm)
    );
    assert_eq!(
        call.callee(),
        algorithm_inventory_node_at(ast, start, callee, SurfaceNodeKind::TermReference)
    );
    assert_eq!(
        call.arguments(),
        arguments
            .iter()
            .map(|(start, text)| algorithm_inventory_node_at(
                ast,
                *start,
                text,
                SurfaceNodeKind::TermExpression
            ))
            .collect::<Vec<_>>()
    );
}

#[test]
fn algorithm_call_inventory_preserves_empty_and_call_free_declarations() {
    for text in [
        "",
        "theorem Unrelated: 0 = 0;",
        "definition let n be object; algorithm quiet(n) -> object do return n; end; algorithm still(n) -> object do return n; end; end;",
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let rows = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
        let owners = env
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Algorithm)
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), owners.len());
        for (ordinal, row) in rows.iter().enumerate() {
            let name = ["quiet", "still"][ordinal];
            let owner = owners
                .iter()
                .find(|entry| entry.primary_spelling() == name)
                .unwrap();
            assert!(std::ptr::eq(row.owner(), *owner));
            assert!(row.owner().signature().is_some());
            let declaration = format!("algorithm {name}(n) -> object do return n; end;");
            let start = text.find(&declaration).unwrap();
            assert_eq!(
                row.declaration(),
                algorithm_inventory_node_at(
                    &ast,
                    start,
                    &declaration,
                    SurfaceNodeKind::AlgorithmDefinition
                )
            );
            let body_start = start + declaration.find("do").unwrap();
            assert_eq!(
                row.body(),
                algorithm_inventory_node_at(
                    &ast,
                    body_start,
                    "do return n; end",
                    SurfaceNodeKind::AlgorithmBody
                )
            );
            assert_eq!(
                row.definition_block(),
                algorithm_inventory_node_at(&ast, 0, text, SurfaceNodeKind::DefinitionBlockItem)
            );
            assert!(row.calls().is_empty());
            let header = row
                .header()
                .iter()
                .map(|id| ast.node_view(*id).unwrap())
                .collect::<Vec<_>>();
            assert!(header.iter().all(|node| node.range().end <= body_start));
            assert!(
                header
                    .iter()
                    .any(|node| matches!(node.kind(), SurfaceNodeKind::AlgorithmParameters))
            );
            assert!(
                header
                    .iter()
                    .any(|node| matches!(node.kind(), SurfaceNodeKind::TypeExpression))
            );
        }
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn algorithm_call_inventory_keeps_nested_recursive_sites_and_repeated_arguments() {
    let text = "definition let n,m be object; algorithm alpha(n,m) -> object do var x := beta(alpha(n,n),n); var z := packed([n,n], vacant()); return beta(n,n); end; algorithm beta(n,m) -> object do return alpha(n,m); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let rows = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
    assert_eq!(
        rows.iter()
            .map(|row| row.owner().primary_spelling())
            .collect::<Vec<_>>(),
        ["alpha", "beta"]
    );
    assert_eq!(rows[0].calls().len(), 6);
    assert_eq!(rows[1].calls().len(), 1);
    let outer = text.find("beta(alpha").unwrap();
    let inner = outer + 5;
    let repeated = text.find("beta(n,n)").unwrap();
    let mutual = text.find("alpha(n,m); end").unwrap();
    for (row, call, start, application, callee, arguments) in [
        (
            0,
            0,
            outer,
            "beta(alpha(n,n),n)",
            "beta",
            vec![(inner, "alpha(n,n)"), (outer + 16, "n")],
        ),
        (
            0,
            1,
            inner,
            "alpha(n,n)",
            "alpha",
            vec![(inner + 6, "n"), (inner + 8, "n")],
        ),
        (
            0,
            5,
            repeated,
            "beta(n,n)",
            "beta",
            vec![(repeated + 5, "n"), (repeated + 7, "n")],
        ),
        (
            1,
            0,
            mutual,
            "alpha(n,m)",
            "alpha",
            vec![(mutual + 6, "n"), (mutual + 8, "m")],
        ),
    ] {
        let site = &rows[row].calls()[call];
        assert_algorithm_inventory_call(&ast, site, start, application, callee, &arguments);
        assert_eq!(site.region(), rows[row].body());
        let body = ast.node_view(rows[row].body()).unwrap().range();
        assert!(body.start <= start && start + application.len() <= body.end);
    }
    let sites = rows[0]
        .calls()
        .iter()
        .map(|call| call.application())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(sites.len(), 6);
    let packed = text.find("packed(").unwrap();
    let bracket = packed + 7;
    let vacant = text.find("vacant()").unwrap();
    assert_algorithm_inventory_call(
        &ast,
        &rows[0].calls()[2],
        packed,
        "packed([n,n], vacant())",
        "packed",
        &[(bracket, "[n,n]"), (vacant, "vacant()")],
    );
    assert_algorithm_inventory_call(&ast, &rows[0].calls()[4], vacant, "vacant()", "vacant", &[]);
    assert_eq!(rows[0].calls()[2].region(), rows[0].body());
    assert_eq!(rows[0].calls()[4].region(), rows[0].body());
    let site = &rows[0].calls()[3];
    assert_eq!(site.region(), rows[0].body());
    assert_eq!(
        site.application(),
        algorithm_inventory_node_at(&ast, bracket, "[n,n]", SurfaceNodeKind::ApplicationTerm)
    );
    let opener = ast.node_views().find(|node| node.range().start == bracket && node.range().end == bracket + 1 && matches!(node.kind(), SurfaceNodeKind::Token(token) if token.text.as_ref() == "[")).unwrap();
    assert_eq!(site.callee(), opener.id());
    assert_eq!(
        site.arguments(),
        [
            algorithm_inventory_node_at(&ast, bracket + 1, "n", SurfaceNodeKind::TermExpression),
            algorithm_inventory_node_at(&ast, bracket + 3, "n", SurfaceNodeKind::TermExpression)
        ]
    );
    assert_ne!(
        rows[0].calls()[5].arguments()[0],
        rows[0].calls()[5].arguments()[1]
    );
    let text = "definition let n be object; algorithm a(n) -> object do assert n = n by computation(inspect(n = n)); return n; end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let rows = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].calls().len(), 1);
    let start = text.find("inspect(n = n)").unwrap();
    let call = &rows[0].calls()[0];
    assert_eq!(call.region(), rows[0].body());
    assert_eq!(
        call.application(),
        algorithm_inventory_node_at(
            &ast,
            start,
            "inspect(n = n)",
            SurfaceNodeKind::ApplicationTerm
        )
    );
    assert_eq!(
        call.callee(),
        algorithm_inventory_node_at(&ast, start, "inspect", SurfaceNodeKind::TermReference)
    );
    assert_eq!(
        call.arguments(),
        [algorithm_inventory_node_at(
            &ast,
            start + 8,
            "n = n",
            SurfaceNodeKind::FormulaExpression
        )]
    );
}

#[test]
fn algorithm_call_inventory_keeps_signature_and_contract_regions_separate() {
    let text = "definition let n be object; mode FamilyDef: Family of n is object; end; definition let n be object; algorithm contract(n) -> Family[shape(n)] requires allowed(n) = n ensures result = promised(n) decreasing measure(n) do return bodycall(n); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let rows = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.calls().len(), 5);
    for (ordinal, application, callee, region_text, kind) in [
        (
            0,
            "shape(n)",
            "shape",
            "Family[shape(n)]",
            SurfaceNodeKind::TypeExpression,
        ),
        (
            1,
            "allowed(n)",
            "allowed",
            "requires allowed(n) = n",
            SurfaceNodeKind::AlgorithmRequiresClause,
        ),
        (
            2,
            "promised(n)",
            "promised",
            "ensures result = promised(n)",
            SurfaceNodeKind::AlgorithmEnsuresClause,
        ),
        (
            3,
            "measure(n)",
            "measure",
            "decreasing measure(n)",
            SurfaceNodeKind::AlgorithmDecreasingClause,
        ),
        (
            4,
            "bodycall(n)",
            "bodycall",
            "do return bodycall(n); end",
            SurfaceNodeKind::AlgorithmBody,
        ),
    ] {
        let start = text.find(application).unwrap();
        let region =
            algorithm_inventory_node_at(&ast, text.find(region_text).unwrap(), region_text, kind);
        assert_algorithm_inventory_call(
            &ast,
            &row.calls()[ordinal],
            start,
            application,
            callee,
            &[(start + callee.len() + 1, "n")],
        );
        assert_eq!(row.calls()[ordinal].region(), region);
        if ordinal < 4 {
            assert!(row.header().contains(&region));
            assert_ne!(region, row.body());
        } else {
            assert_eq!(region, row.body());
            assert!(!row.header().contains(&region));
        }
    }
    let declaration = ast.node_view(row.declaration()).unwrap();
    assert!(
        row.header()
            .iter()
            .all(|id| declaration.children().contains(id))
    );
}

#[test]
fn algorithm_call_navigation_keeps_original_contract_and_body_ranges_unresolved() {
    use crate::resolved_ast::NodeResolutionState;
    use crate::symbols::{SignatureProjectionExtractor, source_algorithm_call_navigation};
    use SurfaceNodeKind::{AlgorithmBody, AlgorithmEnsuresClause, AlgorithmRequiresClause};
    use mizar_frontend::{
        orchestration::Frontend,
        parsing::MizarParserSeam,
        source::{FrontendSourceLoader, SourceUnitLoader, SourceUnitRequest},
    };
    use mizar_session::{
        DiskSourceLoader, Edition, LoadedToOriginalRange, LoadedToOriginalRangeKind, SourceInput,
        SourceOriginInput, TextRange, normalize_path,
    };

    let text = concat!(
        "\u{feff}definition\r\n  let n,m be object;\r\n",
        "  func MirrorDef: mirror(n) -> object equals n;\r\n",
        "  algorithm pair(n,m) -> object do return n; end;\r\n",
        "  algorithm caller(n) -> object\r\n",
        "    requires mirror(n) = n\r\n",
        "    ensures result = mirror(n)\r\n",
        "  do return pair(mirror(n),\r\n    missing([n,n])); end;\r\nend;\r\n",
    );
    let root = std::env::temp_dir().join(format!("mizar-call-nav-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/main.miz");
    std::fs::write(&path, text).unwrap();
    let loader = FrontendSourceLoader::new(DiskSourceLoader::new(&root));
    let source = loader
        .load_source_unit(
            SourceUnitRequest {
                snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                    "mizar-session-build-snapshot-v1:{}",
                    "13".repeat(Hash::BYTE_LEN)
                ))
                .unwrap(),
                input: SourceInput {
                    package_id: PackageId::new("pkg"),
                    module_path: ModulePath::new("main"),
                    normalized_path: normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Disk { path: path.clone() },
                },
            },
            &InMemorySessionIdAllocator::new(),
        )
        .unwrap();
    let (output, witness) = Frontend::new(loader, NoImportedSummaries, MizarParserSeam)
        .run_loaded_with_comment_metadata(source.clone(), text)
        .unwrap();
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let arena = SurfaceResolvedArena::lower_edition_bound_frontend(
        &output,
        Some(&source),
        witness.as_ref(),
    )
    .unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root.join("src")).unwrap();
    std::fs::remove_dir(root).unwrap();

    let ast = output.ast.as_ref().unwrap();
    let shells = crate::declarations::DeclarationShellCollector::new(ast, arena.module()).collect();
    let symbols = SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new("main"))
        .collect(arena.module());
    assert!(symbols.diagnostics().is_empty());
    let env = symbols.env();
    let unbound = SurfaceResolvedArena::lower(ast, arena.module()).unwrap();
    assert!(source_algorithm_call_navigation(&unbound, env).is_err());
    let rows = source_algorithm_call_navigation(&arena, env).unwrap();
    let caller = env
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "caller")
        .unwrap();
    assert_eq!(caller.origin().source_id(), source.source_id);
    let span = |start, s: &str| LoadedToOriginalRange {
        original: TextRange {
            start,
            end: start + s.len(),
        },
        kind: LoadedToOriginalRangeKind::Exact,
    };
    let requires = text.find("requires mirror").unwrap() + "requires ".len();
    let ensures = text.find("= mirror").unwrap() + "= ".len();
    let outer = text.find("pair(mirror").unwrap();
    let inner = outer + "pair(".len();
    let missing = text.find("missing(").unwrap();
    let bracket = text.find("[n,n]").unwrap();
    let mirror = |region, start| {
        (
            region,
            span(start, "mirror(n)"),
            span(start, "mirror"),
            vec![span(start + "mirror(".len(), "n")],
        )
    };
    let expected = [
        mirror(AlgorithmRequiresClause, requires),
        mirror(AlgorithmEnsuresClause, ensures),
        (
            AlgorithmBody,
            LoadedToOriginalRange {
                kind: LoadedToOriginalRangeKind::Degraded,
                ..span(outer, "pair(mirror(n),\r\n    missing([n,n]))")
            },
            span(outer, "pair"),
            vec![span(inner, "mirror(n)"), span(missing, "missing([n,n])")],
        ),
        mirror(AlgorithmBody, inner),
        (
            AlgorithmBody,
            span(missing, "missing([n,n])"),
            span(missing, "missing"),
            vec![span(bracket, "[n,n]")],
        ),
        (
            AlgorithmBody,
            span(bracket, "[n,n]"),
            span(bracket, "["),
            vec![span(bracket + 1, "n"), span(bracket + 3, "n")],
        ),
    ];
    assert_eq!(rows.len(), expected.len());
    for ((owner, kind, app, callee, args, state), (region, call, head, actuals)) in
        rows.into_iter().zip(expected)
    {
        assert!(std::ptr::eq(owner, caller));
        assert_eq!(kind, &region);
        assert_eq!((app, callee, args), (call, head, actuals));
        assert_eq!(state, NodeResolutionState::Unresolved);
    }
}

#[test]
fn algorithm_call_inventory_does_not_select_overloads_or_relax_forward_uses() {
    let text = "theorem Earlier: sharedfn(0) = 0; definition let n be object; func Unary: sharedfn(n) -> object equals n; algorithm sample(n) -> object do var sample := n; return sample(n); end; end; definition let n be set; func SetCase: sharedfn(n) -> object equals n; algorithm pair(n) -> object do return Ns.sharedfn(unknown(n)); end; end; definition let n be object; algorithm later(n) -> object do return absent(n); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let before = (ast.clone(), env.clone(), arena.clone());
    let rows = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(env.overloads().iter().count(), 1);
    for (row, declaration_text, body_text, block_text) in [
        (
            0,
            "algorithm sample(n) -> object do var sample := n; return sample(n); end;",
            "do var sample := n; return sample(n); end",
            "definition let n be object; func Unary: sharedfn(n) -> object equals n; algorithm sample(n) -> object do var sample := n; return sample(n); end; end;",
        ),
        (
            1,
            "algorithm pair(n) -> object do return Ns.sharedfn(unknown(n)); end;",
            "do return Ns.sharedfn(unknown(n)); end",
            "definition let n be set; func SetCase: sharedfn(n) -> object equals n; algorithm pair(n) -> object do return Ns.sharedfn(unknown(n)); end; end;",
        ),
        (
            2,
            "algorithm later(n) -> object do return absent(n); end;",
            "do return absent(n); end",
            "definition let n be object; algorithm later(n) -> object do return absent(n); end; end;",
        ),
    ] {
        let start = text.find(declaration_text).unwrap();
        let declaration = algorithm_inventory_node_at(
            &ast,
            start,
            declaration_text,
            SurfaceNodeKind::AlgorithmDefinition,
        );
        assert_eq!(rows[row].declaration(), declaration);
        assert_eq!(
            rows[row].body(),
            algorithm_inventory_node_at(
                &ast,
                text.find(body_text).unwrap(),
                body_text,
                SurfaceNodeKind::AlgorithmBody
            )
        );
        assert_eq!(
            rows[row].definition_block(),
            algorithm_inventory_node_at(
                &ast,
                text.find(block_text).unwrap(),
                block_text,
                SurfaceNodeKind::DefinitionBlockItem
            )
        );
        let owner = env
            .symbols()
            .iter()
            .find(|entry| {
                source_range_from_anchor(entry.origin().anchor())
                    == Some(ast.node_view(declaration).unwrap().range())
            })
            .unwrap();
        assert!(std::ptr::eq(rows[row].owner(), owner));
    }
    assert_eq!(
        rows.iter().map(|row| row.calls().len()).collect::<Vec<_>>(),
        [1, 2, 1]
    );
    for (row, ordinal, application, callee, argument) in [
        (0, 0, "sample(n)", "sample", "n"),
        (1, 0, "Ns.sharedfn(unknown(n))", "Ns.sharedfn", "unknown(n)"),
        (1, 1, "unknown(n)", "unknown", "n"),
        (2, 0, "absent(n)", "absent", "n"),
    ] {
        let start = text.rfind(application).unwrap();
        assert_algorithm_inventory_call(
            &ast,
            &rows[row].calls()[ordinal],
            start,
            application,
            callee,
            &[(start + callee.len() + 1, argument)],
        );
        assert_eq!(rows[row].calls()[ordinal].region(), rows[row].body());
    }
    assert!(rows.iter().flat_map(|row| row.calls()).all(|call| {
        ast.node_view(call.application()).unwrap().range().start > text.find("definition").unwrap()
    }));
    assert_eq!((ast, env, arena), before);
}

#[test]
fn algorithm_call_inventory_excludes_func_definiens_and_synonym_applications() {
    let text = "definition let n be object; func Wrapped: wrapped(n) -> object equals ignored(n); synonym alias(n) for ignored(n); algorithm actual(n) -> object do return kept(n); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let definiens = algorithm_inventory_node_at(
        &ast,
        text.find("ignored(n)").unwrap(),
        "ignored(n)",
        SurfaceNodeKind::ApplicationTerm,
    );
    let synonym = algorithm_inventory_node_at(
        &ast,
        text.find("synonym").unwrap(),
        "synonym alias(n) for ignored(n);",
        SurfaceNodeKind::NotationAlias,
    );
    let synonym_target = algorithm_inventory_node_at(
        &ast,
        text.rfind("ignored(n)").unwrap(),
        "ignored(n)",
        SurfaceNodeKind::NotationPattern,
    );
    assert!(
        ast.node_view(synonym).unwrap().range().start
            < ast.node_view(synonym_target).unwrap().range().start
            && ast.node_view(synonym_target).unwrap().range().end
                <= ast.node_view(synonym).unwrap().range().end
    );
    let rows = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].owner().primary_spelling(), "actual");
    assert_eq!(rows[0].calls().len(), 1);
    assert_ne!(rows[0].calls()[0].application(), definiens);
    assert_ne!(rows[0].calls()[0].application(), synonym_target);
    let start = text.find("kept(n)").unwrap();
    assert_algorithm_inventory_call(
        &ast,
        &rows[0].calls()[0],
        start,
        "kept(n)",
        "kept",
        &[(start + 5, "n")],
    );
    assert_eq!(rows[0].calls()[0].region(), rows[0].body());
}

#[test]
fn algorithm_call_inventory_refuses_stale_augmented_and_recovered_inputs_atomically() {
    let text = "definition let n be object; algorithm first(n) -> object do return stable(n); end; algorithm second(n) -> object do return late(n); end; end;";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let (_, _, _, stale, _) =
        parsed_private_theorem_fixture(&text.replace("second(n)", "changed(n)"));
    let (_, _, _, augmented, _) = parsed_private_theorem_fixture(&format!(
        "{text} definition let n be object; algorithm extra(n) -> object do return n; end; end;"
    ));
    let foreign = SurfaceResolvedArena::lower(&ast, &module_id("pkg", "foreign")).unwrap();
    for (source, symbols) in [(&arena, &stale), (&arena, &augmented), (&foreign, &env)] {
        let before = (source.clone(), symbols.clone());
        assert!(crate::symbols::source_algorithm_call_inventory(source, symbols).is_err());
        assert_eq!((source.clone(), symbols.clone()), before);
    }
    let before = (ast.clone(), env.clone(), arena.clone());
    assert_eq!(
        crate::symbols::source_algorithm_call_inventory(&arena, &env)
            .unwrap()
            .len(),
        2
    );
    for mutation in 0..3 {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut rebuilt = Vec::new();
        let late = text.find("late(n)").unwrap();
        for node in ast.node_views() {
            let mut children = node
                .children()
                .iter()
                .map(|id| rebuilt[id.index()])
                .collect::<Vec<_>>();
            let mut range = node.range();
            if matches!(node.kind(), SurfaceNodeKind::ApplicationTerm) && range.start == late {
                if mutation == 1 {
                    children.clear();
                } else if mutation == 2 {
                    range.end = text.len() + 1;
                }
            }
            let next = match node.kind() {
                SurfaceNodeKind::Token(token) if mutation == 0 && range.start == late => {
                    builder.add_recovered_token(token.kind, token.text.clone(), range)
                }
                SurfaceNodeKind::Token(token) => {
                    builder.add_token(token.kind, token.text.clone(), range)
                }
                kind => builder.add_node(kind.clone(), range, children),
            };
            rebuilt.push(next);
        }
        let changed = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&changed, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&changed, &shells, namespace.clone())
                .collect(&module);
        let changed_arena = SurfaceResolvedArena::lower(&changed, &module).unwrap();
        let original = (changed.clone(), collected.clone(), changed_arena.clone());
        assert!(
            crate::symbols::source_algorithm_call_inventory(&changed_arena, collected.env())
                .is_err(),
            "mutation {mutation}"
        );
        assert_eq!((changed, collected, changed_arena), original);
    }
    assert_eq!((ast, env, arena), before);
}

#[test]
fn algorithm_call_candidates_preserve_original_call_free_inventory() {
    for text in [
        "",
        "theorem Unrelated: 0 = 0;",
        "definition let n be object; algorithm quiet(n) -> object do return n; end; algorithm still(n) -> object do return n; end; end;",
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let original = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
        let (rows, candidates) =
            crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
        assert!(candidates.is_empty());
        assert_eq!(rows.len(), original.len());
        for (row, previous) in rows.iter().zip(&original) {
            assert!(std::ptr::eq(row.owner(), previous.owner()));
            assert!(std::ptr::eq(
                row.owner().signature().unwrap(),
                previous.owner().signature().unwrap()
            ));
            assert_eq!(row.declaration(), previous.declaration());
            assert_eq!(row.definition_block(), previous.definition_block());
            assert_eq!(row.body(), previous.body());
            assert_eq!(row.header(), previous.header());
            assert!(row.calls().is_empty());
        }
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn algorithm_call_candidates_keep_recursive_sites_and_binder_free_control_flow() {
    let text = "definition let n,m be object; algorithm alpha(n,m) -> object do if beta(n,n) = n do return n; end; if alpha(n,n) = n do return beta(alpha(n,n),n); else while beta(n,m) = n do return alpha(n,m); end; end; return n; end; algorithm beta(n,m) -> object do return alpha(n,m); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let original = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
    let (rows, candidates) =
        crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].calls().len(), 6);
    assert_eq!(rows[1].calls().len(), 1);
    assert_eq!(candidates.len(), 7);
    let alpha = rows[0].owner();
    let beta = rows[1].owner();
    for (row, previous) in rows.iter().zip(&original) {
        assert!(std::ptr::eq(row.owner(), previous.owner()));
        assert_eq!(row.header(), previous.header());
        assert_eq!(row.body(), previous.body());
        assert_eq!(row.declaration(), previous.declaration());
        assert_eq!(row.definition_block(), previous.definition_block());
        for (call, old) in row.calls().iter().zip(previous.calls()) {
            assert_eq!(call.application(), old.application());
            assert_eq!(call.callee(), old.callee());
            assert_eq!(call.arguments(), old.arguments());
            assert_eq!(call.region(), old.region());
        }
    }
    for (row, ordinal, application, owner, occurrence) in [
        (0, 0, "beta(n,n)", beta, 0),
        (0, 1, "alpha(n,n)", alpha, 0),
        (0, 2, "beta(alpha(n,n),n)", beta, 0),
        (0, 3, "alpha(n,n)", alpha, 1),
        (0, 4, "beta(n,m)", beta, 0),
        (0, 5, "alpha(n,m)", alpha, 1),
        (1, 0, "alpha(n,m)", alpha, 2),
    ] {
        let start = text.match_indices(application).nth(occurrence).unwrap().0;
        let call = &rows[row].calls()[ordinal];
        assert_eq!(
            call.application(),
            algorithm_inventory_node_at(&ast, start, application, SurfaceNodeKind::ApplicationTerm)
        );
        assert_eq!(call.region(), rows[row].body());
        let selected = &candidates[&call.application()];
        assert_eq!(selected.len(), 1);
        assert!(std::ptr::eq(selected[0], owner));
    }
    let first = text.find("beta(n,n)").unwrap();
    assert_algorithm_inventory_call(
        &ast,
        &rows[0].calls()[0],
        first,
        "beta(n,n)",
        "beta",
        &[(first + 5, "n"), (first + 7, "n")],
    );
    assert_ne!(
        rows[0].calls()[0].arguments()[0],
        rows[0].calls()[0].arguments()[1]
    );
    assert_ne!(
        rows[0].calls()[1].application(),
        rows[0].calls()[3].application()
    );
}

#[test]
fn algorithm_call_candidates_keep_completed_header_regions_without_forward_permission() {
    let text = "definition let n be object; mode FamilyDef: Family of n is object; algorithm shape(n) -> object do return n; end; algorithm allowed(n) -> object do return n; end; algorithm promised(n) -> object do return n; end; algorithm measure(n) -> object do return n; end; algorithm bodycall(n) -> object do return n; end; algorithm contract(n) -> Family[shape(n)] requires allowed(n) = n ensures result = promised(n) decreasing measure(n) do return bodycall(n); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let (rows, candidates) =
        crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    let row = rows.last().unwrap();
    assert_eq!(row.owner().primary_spelling(), "contract");
    assert_eq!(row.calls().len(), 5);
    assert_eq!(candidates.len(), 5);
    for (call, application) in row.calls().iter().zip([
        "shape(n)",
        "allowed(n)",
        "promised(n)",
        "measure(n)",
        "bodycall(n)",
    ]) {
        let start = text.rfind(application).unwrap();
        assert_eq!(
            call.application(),
            algorithm_inventory_node_at(&ast, start, application, SurfaceNodeKind::ApplicationTerm)
        );
        let declaration = format!("algorithm {}", application.split('(').next().unwrap());
        let expected = env
            .symbols()
            .iter()
            .find(|entry| {
                source_range_from_anchor(entry.origin().anchor())
                    .is_some_and(|range| range.start == text.find(&declaration).unwrap())
            })
            .unwrap();
        let entries = &candidates[&call.application()];
        assert_eq!(entries.len(), 1);
        assert!(std::ptr::eq(entries[0], expected));
        if application == "bodycall(n)" {
            assert_eq!(call.region(), row.body());
        } else {
            assert!(row.header().contains(&call.region()));
        }
    }
    for (header, body, expected) in [
        (
            "requires target(n) = n",
            "var target := n; return target(n);",
            vec![true, false],
        ),
        (
            "requires ex target being Family[target(n)] st target(n) = n",
            "return target(n);",
            vec![true, false, true],
        ),
        (
            "ensures (target |-> target(n)) = n",
            "return target(n);",
            vec![false, true],
        ),
        (
            "requires target(n) = n",
            "match n do case (local,target) |-> body do return target |-> target(n); end; end;",
            vec![true, false],
        ),
    ] {
        let text = format!(
            "definition let n be object; algorithm target(n) -> object do return n; end; end; definition let n be object; mode FamilyDef: Family of n is object; algorithm caller(n) -> object {header} do {body} end; end;"
        );
        let (_, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let (rows, candidates) =
            crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
        assert_eq!(rows[1].calls().len(), expected.len(), "{header}");
        for (call, allowed) in rows[1].calls().iter().zip(expected) {
            let entries = &candidates[&call.application()];
            assert_eq!(entries.len(), usize::from(allowed), "{header}");
            if allowed {
                assert!(std::ptr::eq(entries[0], rows[0].owner()));
            }
        }
    }
    let text = "definition let n be object; algorithm caller(n) -> object requires caller(n) = later(n) ensures result = caller(n) decreasing later(n) do return later(caller(n)); end; algorithm later(n) -> object do return n; end; end;";
    let (_, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let (rows, candidates) =
        crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    assert_eq!(rows[0].calls().len(), 6);
    for call in &rows[0].calls()[..4] {
        assert!(rows[0].header().contains(&call.region()));
        assert!(candidates[&call.application()].is_empty());
    }
    for (call, expected) in rows[0].calls()[4..]
        .iter()
        .zip([rows[1].owner(), rows[0].owner()])
    {
        assert_eq!(call.region(), rows[0].body());
        assert_eq!(candidates[&call.application()].len(), 1);
        assert!(std::ptr::eq(candidates[&call.application()][0], expected));
    }
}

#[test]
fn algorithm_call_candidates_keep_completed_overloads_in_source_order() {
    let text = "theorem Earlier: 0 = 0; definition let n be object; func Unary: sharedfn(n) -> object equals n; end; definition let n,m be set; func Binary: sharedfn(n,m) -> set equals n; end; definition let n be object; algorithm caller(n) -> object do if sharedfn(n) = n do return Earlier(n); end; return future(n); end; end; definition let n be object; algorithm future(n) -> object do return n; end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let before = (ast.clone(), env.clone(), arena.clone());
    let (rows, candidates) =
        crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(candidates.len(), 3);
    let expected = ["func Unary:", "func Binary:"].map(|declaration| {
        env.symbols()
            .iter()
            .find(|entry| {
                source_range_from_anchor(entry.origin().anchor())
                    .unwrap()
                    .start
                    == text.find(declaration).unwrap()
            })
            .unwrap()
    });
    let shared = &candidates[&rows[0].calls()[0].application()];
    assert_eq!(shared.len(), 2);
    for (actual, expected) in shared.iter().zip(expected) {
        assert!(std::ptr::eq(*actual, expected));
    }
    let theorem = env
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "Earlier")
        .unwrap();
    assert_eq!(theorem.kind(), SymbolKind::Theorem);
    let earlier = &candidates[&rows[0].calls()[1].application()];
    assert_eq!(earlier.len(), 1);
    assert!(std::ptr::eq(earlier[0], theorem));
    assert!(candidates[&rows[0].calls()[2].application()].is_empty());
    assert_eq!((ast, env, arena), before);
}

#[test]
fn algorithm_call_candidates_exclude_bindings_and_unsupported_callees() {
    let mut cases = vec![
        (
            "definition let n be object; algorithm caller(n) -> object do return target(n); end; end;".to_owned(),
            vec![true],
        ),
        (
            "definition let n be object; algorithm caller(target) -> object do return target(n); end; end;".to_owned(),
            vec![false],
        ),
        (
            "definition let target,n be object; algorithm caller(n) -> object do return target(n); end; end;".to_owned(),
            vec![false],
        ),
        (
            "reserve target for object; definition let n be object; algorithm caller(n) -> object do return target(n); end; end;".to_owned(),
            vec![false],
        ),
        (
            "definition let n be object; algorithm caller(n) -> object do if target(n) = n do return n; end; var local := n; return target(n); end; end;".to_owned(),
            vec![true, true],
        ),
        (
            "definition let n be object; mode FamilyDef: Family of n is object; let local be Family[target(n)]; algorithm caller(n) -> object do return target(n); end; end;".to_owned(),
            vec![true],
        ),
        (
            "definition let n be object such that target(n) = n; algorithm caller(n) -> object do return target(n); end; end;".to_owned(),
            vec![true],
        ),
        (
            "definition let n be object; mode FamilyDef: Family of n is object; end; reserve local for Family[target(0)]; definition let n be object; algorithm caller(n) -> object do return target(n); end; end;".to_owned(),
            vec![true],
        ),
        (
            "definition let n be object; algorithm caller(n) -> object do return target(n); end; let target be object; end;".to_owned(),
            vec![false],
        ),
        (
            "definition let n be object; algorithm caller(n) -> object do return target(n); end; end; reserve target for object;".to_owned(),
            vec![false],
        ),
    ];
    for prefix in ["var", "const", "ghost var", "ghost const"] {
        if matches!(prefix, "var" | "ghost var") {
            for (name, supported) in [("local", true), ("target", false)] {
                cases.push((
                    format!("definition let n be object; algorithm caller(n) -> object do return target(n); {prefix} {name}; return target(n); end; end;"),
                    vec![true, supported],
                ));
            }
            cases.push((
                format!("definition let n be object; mode FamilyDef: Family of n is object; algorithm caller(n) -> object do {prefix} local := target(n), target, another := target(n) as Family[target(n)]; return target(n); end; end;"),
                vec![true, false, false, false],
            ));
        }
        for (body, expected) in [
            (
                format!("{prefix} target := n; return target(n);"),
                vec![false],
            ),
            (
                format!("@trace(\"entry\", 1) {prefix} target := n; return target(n);"),
                vec![false],
            ),
            (
                format!(
                    "return target(n); @trace(\"entry\", 1) {prefix} local := target(n), target := target(n), another := target(n) as Family[target(n)]; return target(n);"
                ),
                vec![true, true, true, false, false, false],
            ),
            (
                format!(
                    "return target(n); if target(n) = n do @trace(\"entry\", 1) {prefix} target := target(n); return target(n); else return target(n); end; return target(n);"
                ),
                vec![true, true, true, false, true, true],
            ),
            (
                format!(
                    "return target(n); {prefix} target := target(n); if target(n) = n do return target(n); end; return target(n);"
                ),
                vec![true, true, false, false, false],
            ),
            (
                format!(
                    "return target(n); {prefix} local := target(n), target := target(n); if target(n) = n do return target(n); end; return target(n);"
                ),
                vec![true, true, true, false, false, false],
            ),
            (
                format!(
                    "{prefix} target := n, local := target(n), another := target(n) as Family[target(n)]; while target(n) = n do return target(n); end;"
                ),
                vec![false; 5],
            ),
            (
                format!(
                    "{prefix} local := target(n), another := n as Family[target(n)]; if target(n) = n do return target(n); end; return target(n);"
                ),
                vec![true; 5],
            ),
            (
                format!(
                    "return target(n); {prefix} target := target(n) as Family[target(n)]; return target(n);"
                ),
                vec![true, true, false, false],
            ),
            (
                format!(
                    "{prefix} local := target(n), target := target(n), another := target(n) as Family[target(n)]; return target(n);"
                ),
                vec![true, true, false, false, false],
            ),
            (
                format!(
                    "{prefix} local := target(n), another := target(n), target := target(n) as Family[target(n)]; return target(n);"
                ),
                vec![true, true, true, false, false],
            ),
            (
                format!(
                    "{prefix} target := target(n); if target(n) = n do {prefix} local := target(n), target := target(n), another := target(n) as Family[target(n)]; return target(n); end; return target(n);"
                ),
                vec![true, false, false, false, false, false, false, false],
            ),
            (
                format!(
                    "return target(n); if target(n) = n do return target(n); {prefix} local := target(n), target := target(n) as Family[target(n)]; while target(n) = n do return target(n); end; else return target(n); while target(n) = n do {prefix} local := target(n), target := target(n) as Family[target(n)]; return target(n); end; return target(n); end; return target(n);"
                ),
                vec![
                    true, true, true, true, true, false, false, false, true, true, true, true,
                    false, false, true, true,
                ],
            ),
            (
                format!(
                    "return target(n); {prefix} local := target(n), target := target(n) as Family[target(n)] by Trusted; return target(n);"
                ),
                vec![true, true, true, false, false],
            ),
        ] {
            cases.push((
                format!("definition let n be object; mode FamilyDef: Family of n is object; algorithm caller(n) -> object do {body} end; end;"),
                expected,
            ));
        }
    }
    for (body, expected) in [
        (
            "for local = target(n) to target(n) step target(n) do invariant target(n) = n; return target(n); end; return target(n);",
            vec![true; 6],
        ),
        (
            "for target = target(n) downto target(n) step target(n) do invariant target(n) = n; return target(n); end; return target(n);",
            vec![true, true, true, false, false, true],
        ),
        (
            "for target = target(n) to n do for local = target(n) to n do return target(n); end; return target(n); end; return target(n);",
            vec![true, false, false, false, true],
        ),
        (
            "for local in target(n) do invariant target(n) = n; return target(n); end; return target(n);",
            vec![true; 4],
        ),
        (
            "for target in target(n) do invariant target(n) = n; return target(n); end; return target(n);",
            vec![true, false, false, true],
        ),
        (
            "for local in target(n) processed target do invariant target(n) = n; return target(n); end; return target(n);",
            vec![true, false, false, true],
        ),
        (
            "for target in target(n) do for local in target(n) do return target(n); end; return target(n); end; return target(n);",
            vec![true, false, false, false, true],
        ),
        (
            "if for local being object holds target(local) = local do return target(n); end; return target(n);",
            vec![true; 3],
        ),
        (
            "if for target being Family[target(n)] holds target(n) = n do return target(n); else return target(n); end; return target(n);",
            vec![true, false, true, true, true],
        ),
        (
            "if ex target being object st target(n) = n do return target(n); end; return target(n);",
            vec![false, true, true],
        ),
        (
            "var local := {target(n) where local is object : target(n) = n}; return target(n);",
            vec![true; 3],
        ),
        (
            "var local := {target(n) where target is object : target(n) = n}; return target(n);",
            vec![false, false, true],
        ),
        (
            "var local := target |-> target(n); return target(n);",
            vec![false, true],
        ),
        (
            "var local := (local,target) |-> target(n); return target(n);",
            vec![false, true],
        ),
        (
            "var local := local |-> target(n); return target(n);",
            vec![true, true],
        ),
        (
            "var local := target |-> local |-> target(n); return target(n);",
            vec![false, true],
        ),
        (
            "match target(n) do case target do return target(n); end; case local do return target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![true, false, true, true, true],
        ),
        (
            "match target(n) do case target & local do return target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![true, false, true, true],
        ),
        (
            "match target(n) do case target do match target(n) do case local do return target(n); end; end; return target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![true, false, false, false, true, true],
        ),
        (
            "match target(n) do case (local,target) |-> body do return (local,target) |-> target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![true, false, true, true],
        ),
        (
            "match target(n) do case (local,target) |-> body do return target |-> target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![false; 4],
        ),
        (
            "match target(n) do case (local,target) |-> body do return (target,local) |-> target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![false; 4],
        ),
        (
            "match target(n) do case (local,target) |-> body do return (local,another) |-> target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![false; 4],
        ),
        (
            "match n do case (local,target) |-> body do match n do case (target,local) |-> inner do return (local,target) |-> target(n); end; end; end; end; return target(n);",
            vec![false; 2],
        ),
        (
            "match n do case (local,target) |-> body do var local := n; return (local,target) |-> target(n); end; end; return target(n);",
            vec![false; 2],
        ),
        (
            "ghost const marker := n; var local := the Family[target(n)]; return target(n);",
            vec![true, true],
        ),
        (
            "return target(n) by Trusted; return target(n);",
            vec![true; 2],
        ),
        (
            "assert target(n) = n by Trusted; return target(n);",
            vec![true; 2],
        ),
        (
            "assert target(n) = n proof thus target(n) = n; end; return target(n);",
            vec![true; 3],
        ),
        (
            "assert target(n) = n proof now let target be Family[target(n)]; thus target(n) = n; end; end; return target(n);",
            vec![true, true, false, true],
        ),
        (
            "assert n = n proof given target being Family[target(n)] such that target(n) = n; thus target(n) = n; end; return target(n);",
            vec![true, false, false, true],
        ),
        (
            "assert n = n proof consider target being Family[target(n)] such that target(n) = n by Trusted; thus target(n) = n; end; return target(n);",
            vec![true, false, false, true],
        ),
        (
            "assert n = n proof set target = target(n); thus target(n) = n; end; return target(n);",
            vec![true, false, true],
        ),
        (
            "assert n = n proof take target = target(n); thus target(n) = n; end; return target(n);",
            vec![true, false, true],
        ),
        (
            "assert n = n proof reconsider target = target(n) as object by Trusted; thus target(n) = n; end; return target(n);",
            vec![true, false, true],
        ),
        (
            "assert n = n proof deffunc local(target be object) -> object equals target(n); thus target(n) = n; end; return target(n);",
            vec![false, true, true],
        ),
        (
            "assert n = n proof defpred local(target be object) means target(n) = n; thus target(n) = n; end; return target(n);",
            vec![false, true, true],
        ),
        (
            "assert n = n proof deffunc local(target be object) -> Family[target(n)] equals n; thus target(n) = n; end; return target(n);",
            vec![false, true, true],
        ),
        (
            "assert n = n proof defpred local(target be object, x be Family[target(n)]) means target(n) = n; thus target(n) = n; end; return target(n);",
            vec![false, false, true, true],
        ),
        (
            "assert n = n proof deffunc local(x be Family[target(n)], target be object) -> Family[target(n)] equals target(n); thus target(n) = n; end; return target(n);",
            vec![true, false, false, true, true],
        ),
        (
            "assert n = n proof thus target(n) = n; now let target be Family[target(n)]; thus target(n) = n; end; thus target(n) = n; end; return target(n);",
            vec![true, true, false, true, true],
        ),
        (
            "return target(n) proof now let target be object; thus target(n) = n; end; end; return target(n);",
            vec![true, false, true],
        ),
    ] {
        cases.push((
            format!("definition let n be object; mode FamilyDef: Family of n is object; algorithm caller(n) -> object do {body} end; end;"),
            expected,
        ));
    }
    for (statement, calls) in [
        ("var local := n; local := target(n);", 3),
        ("ghost var local := n; ghost local := target(n);", 3),
        ("assert n = n proof thus thesis; end;", 2),
    ] {
        cases.push((
            format!("definition let n be object; algorithm caller(n) -> object do return target(n); {statement} return target(n); end; end;"),
            vec![true; calls],
        ));
    }
    for (tail, expected) in cases {
        let text = format!(
            "definition let n be object; algorithm target(n) -> object do return n; end; end; {tail}"
        );
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let (rows, candidates) =
            crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
        assert_eq!(rows.len(), 2, "{tail}");
        assert_eq!(rows[1].calls().len(), expected.len(), "{tail}");
        assert_eq!(candidates.len(), expected.len(), "{tail}");
        let caller_start = text.find("algorithm caller(").unwrap();
        assert_eq!(
            text[caller_start..].match_indices("target(").count(),
            expected.len(),
            "{tail}"
        );
        for ((call, supported), (offset, _)) in rows[1]
            .calls()
            .iter()
            .zip(expected)
            .zip(text[caller_start..].match_indices("target("))
        {
            let start = caller_start + offset;
            let application = &text[start..start + text[start..].find(')').unwrap() + 1];
            assert_eq!(
                call.application(),
                algorithm_inventory_node_at(
                    &ast,
                    start,
                    application,
                    SurfaceNodeKind::ApplicationTerm
                ),
                "{tail}"
            );
            let entries = &candidates[&call.application()];
            assert_eq!(entries.len(), usize::from(supported), "{tail}");
            if supported {
                assert!(std::ptr::eq(entries[0], rows[0].owner()), "{tail}");
            }
        }
    }
    for (declaration, body, expected) in [
        (
            "func Target: target(n) -> object equals n;",
            "match target(n) do case target(local) do return target(n); end; case local do return target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![true; 6],
        ),
        (
            "func Target: target(n) -> object equals n;",
            "match target(n) do case target(target) do return target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![false; 5],
        ),
        (
            "pred Target: target means n = n;",
            "match n do case not target do return target(n); end; otherwise return target(n); end; end; return target(n);",
            vec![true; 3],
        ),
    ] {
        let text = format!(
            "definition let n be object; {declaration} algorithm caller(n) -> object do {body} end; end;"
        );
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let (rows, candidates) =
            crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
        assert_eq!(rows.len(), 1, "{declaration}");
        assert_eq!(rows[0].calls().len(), expected.len(), "{declaration}");
        assert_eq!(candidates.len(), expected.len(), "{declaration}");
        let symbol = env
            .symbols()
            .iter()
            .find(|entry| {
                source_range_from_anchor(entry.origin().anchor())
                    .is_some_and(|range| range.start == text.find(declaration).unwrap())
            })
            .unwrap();
        let caller_start = text.find("algorithm caller(").unwrap();
        for ((call, supported), (offset, _)) in rows[0]
            .calls()
            .iter()
            .zip(expected)
            .zip(text[caller_start..].match_indices("target("))
        {
            let start = caller_start + offset;
            let application = &text[start..start + text[start..].find(')').unwrap() + 1];
            assert_eq!(
                call.application(),
                algorithm_inventory_node_at(
                    &ast,
                    start,
                    application,
                    SurfaceNodeKind::ApplicationTerm
                )
            );
            let entries = &candidates[&call.application()];
            assert_eq!(entries.len(), usize::from(supported), "{declaration}");
            if supported {
                assert!(std::ptr::eq(entries[0], symbol), "{declaration}");
            }
        }
    }
    for (prelude, declaration, body, expected) in [
        (
            "",
            "func Target: target(n) -> object equals n;",
            "return main.target(n);",
            vec![("main.target(n)", true)],
        ),
        (
            "",
            "func Target: target(n) -> object equals n;",
            "return pkg.main.target(n);",
            vec![("pkg.main.target(n)", false)],
        ),
        (
            "",
            "func Target: target(n) -> object equals n;",
            "return Unknown.target(n);",
            vec![("Unknown.target(n)", false)],
        ),
        (
            "import external.library as Alias;",
            "func Target: target(n) -> object equals n;",
            "return Alias.target(n);",
            vec![("Alias.target(n)", false)],
        ),
        (
            "import external.library as main;",
            "func Target: target(n) -> object equals n;",
            "return main.target(n);",
            vec![("main.target(n)", false)],
        ),
        (
            "",
            "func Target: target(n) -> object equals n;",
            "var main := n; return main.target(n);",
            vec![("main.target(n)", false)],
        ),
        (
            "",
            "func Target: target(n) -> object equals n;",
            "if n = n do var main := n; return main.target(n); end; return main.target(n);",
            vec![("main.target(n)", false), ("main.target(n)", true)],
        ),
        (
            "",
            "let T be type; func Target: target[T](n) -> object equals n;",
            "return target[set](target(n));",
            vec![("target[set](target(n))", true), ("target(n)", true)],
        ),
        (
            "",
            "func Target: target(n) -> object equals n;",
            "return [target(n),n];",
            vec![("[target(n),n]", false), ("target(n)", true)],
        ),
        ("", "", "return [n,n];", vec![("[n,n]", false)]),
        (
            "import external.library;",
            "",
            "return imported(n);",
            vec![("imported(n)", false)],
        ),
        ("", "", "return unknown(n);", vec![("unknown(n)", false)]),
    ] {
        let text = format!(
            "{prelude} definition let n,m be object; {declaration} algorithm caller(n) -> object do {body} end; end;"
        );
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture_with_unresolved_imports(
            &text,
            usize::from(!prelude.is_empty()),
        );
        let (rows, candidates) =
            crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
        assert_eq!(rows.len(), 1, "{text}");
        assert_eq!(rows[0].calls().len(), expected.len(), "{text}");
        assert_eq!(candidates.len(), expected.len(), "{text}");
        let symbol = (!declaration.is_empty()).then(|| {
            env.symbols()
                .iter()
                .find(|entry| {
                    source_range_from_anchor(entry.origin().anchor())
                        .is_some_and(|range| range.start == text.find("func Target:").unwrap())
                })
                .unwrap()
        });
        let body_start = text.find(" do ").unwrap() + 4;
        let mut occurrences = std::collections::BTreeMap::new();
        for (call, (application, supported)) in rows[0].calls().iter().zip(expected) {
            let occurrence = occurrences.entry(application).or_insert(0);
            let start = body_start
                + text[body_start..]
                    .match_indices(application)
                    .nth(*occurrence)
                    .unwrap()
                    .0;
            *occurrence += 1;
            assert_eq!(
                call.application(),
                algorithm_inventory_node_at(
                    &ast,
                    start,
                    application,
                    SurfaceNodeKind::ApplicationTerm
                ),
                "{text}"
            );
            let entries = &candidates[&call.application()];
            assert_eq!(
                entries.len(),
                usize::from(supported),
                "{application}: {text}"
            );
            if supported {
                assert!(std::ptr::eq(entries[0], symbol.unwrap()), "{text}");
            }
        }
    }
    let text = "definition let n be object; func Target: target(n) -> object equals ignored(n); synonym alias(n) for ignored(n); algorithm caller(n) -> object do return Ns.target([n,n],unknown(n),target(n)); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let (rows, candidates) =
        crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].calls().len(), 4);
    assert_eq!(candidates.len(), 4);
    for call in &rows[0].calls()[..3] {
        assert!(candidates[&call.application()].is_empty());
    }
    let target = env
        .symbols()
        .iter()
        .find(|entry| {
            source_range_from_anchor(entry.origin().anchor())
                .is_some_and(|range| range.start == text.find("func Target:").unwrap())
        })
        .unwrap();
    let supported = &candidates[&rows[0].calls()[3].application()];
    assert_eq!(supported.len(), 1);
    assert!(std::ptr::eq(supported[0], target));
    let ignored = algorithm_inventory_node_at(
        &ast,
        text.find("ignored(n)").unwrap(),
        "ignored(n)",
        SurfaceNodeKind::ApplicationTerm,
    );
    assert!(!candidates.contains_key(&ignored));
    let synonym_target = algorithm_inventory_node_at(
        &ast,
        text.rfind("ignored(n)").unwrap(),
        "ignored(n)",
        SurfaceNodeKind::NotationPattern,
    );
    assert!(!candidates.contains_key(&synonym_target));
}

#[test]
fn algorithm_call_candidates_refuse_unauthenticated_inputs_atomically() {
    let text = "definition let n be object; algorithm first(n) -> object do return second(n); end; algorithm second(n) -> object do return first(n); end; end;";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let (_, genuine) = crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    assert_eq!(genuine.len(), 2);
    assert!(genuine.values().all(|entries| entries.len() == 1));
    let (_, _, _, stale, _) = parsed_private_theorem_fixture(
        &text.replace("algorithm second(n)", "algorithm changed(n)"),
    );
    let (_, _, _, augmented, _) =
        parsed_private_theorem_fixture(&format!("{text} theorem Added: 0 = 0;"));
    let foreign = SurfaceResolvedArena::lower(&ast, &module_id("pkg", "foreign")).unwrap();
    for (source, symbols) in [(&arena, &stale), (&arena, &augmented), (&foreign, &env)] {
        let before = (source.clone(), symbols.clone());
        assert!(crate::symbols::source_algorithm_call_candidates(source, symbols).is_err());
        assert_eq!((source.clone(), symbols.clone()), before);
    }
    let mut builder = SurfaceAstBuilder::new(ast.source_id);
    let mut rebuilt = Vec::new();
    let recovered_start = text.rfind("first(n)").unwrap();
    for node in ast.node_views() {
        let children = node
            .children()
            .iter()
            .map(|id| rebuilt[id.index()])
            .collect::<Vec<_>>();
        let next = match node.kind() {
            SurfaceNodeKind::Token(token) if node.range().start == recovered_start => {
                builder.add_recovered_token(token.kind, token.text.clone(), node.range())
            }
            SurfaceNodeKind::Token(token) => {
                builder.add_token(token.kind, token.text.clone(), node.range())
            }
            kind => builder.add_node(kind.clone(), node.range(), children),
        };
        rebuilt.push(next);
    }
    let recovered = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
    let shells = crate::declarations::DeclarationShellCollector::new(&recovered, &module).collect();
    let collected =
        crate::symbols::SignatureProjectionExtractor::new(&recovered, &shells, namespace)
            .collect(&module);
    let recovered_arena = SurfaceResolvedArena::lower(&recovered, &module).unwrap();
    for symbols in [&env, collected.env()] {
        let before = (recovered_arena.clone(), symbols.clone());
        assert!(
            crate::symbols::source_algorithm_call_candidates(&recovered_arena, symbols).is_err()
        );
        assert_eq!((recovered_arena.clone(), symbols.clone()), before);
    }
}

fn definiens_symbol_at<'a>(env: &'a SymbolEnv, text: &str, declaration: &str) -> &'a SymbolEntry {
    let start = text.find(declaration).unwrap();
    let matches = env
        .symbols()
        .iter()
        .filter(|entry| {
            source_range_from_anchor(entry.origin().anchor())
                .is_some_and(|range| range.start == start)
        })
        .collect::<Vec<_>>();
    assert_eq!(matches.len(), 1, "{declaration}");
    matches[0]
}

fn definiens_selections(
    ast: &SurfaceAst,
    sites: &[(usize, &str, SurfaceNodeKind, &SymbolEntry)],
) -> BTreeMap<SurfaceNodeId, crate::resolved_ast::SymbolRef> {
    sites
        .iter()
        .map(|(start, spelling, kind, symbol)| {
            let id = algorithm_inventory_node_at(ast, *start, spelling, kind.clone());
            (
                id,
                crate::resolved_ast::SymbolRef::new(
                    symbol.symbol().clone(),
                    ast.node_view(id).unwrap().range(),
                ),
            )
        })
        .collect()
}

fn assert_definiens_edges(
    dependencies: &crate::env::DeclarationDependencyIndex,
    expected: &[(
        &SymbolEntry,
        &SymbolEntry,
        SourceContributionId,
        SourceRange,
    )],
) {
    assert_eq!(dependencies.len(), expected.len());
    for (owner, target, contribution, range) in expected {
        assert_eq!(
            dependencies
                .iter()
                .filter(|edge| {
                    edge.source() == &crate::env::DependencyEndpoint::Symbol(owner.symbol().clone())
                        && edge.target()
                            == &crate::env::DependencyEndpoint::Symbol(target.symbol().clone())
                        && edge.contribution() == *contribution
                        && edge.anchor() == &SourceAnchor::Range(*range)
                        && edge.kind() == crate::env::DeclarationDependencyKind::DefiniensMention
                })
                .count(),
            1,
            "{range:?}"
        );
    }
}

#[test]
fn source_definiens_dependencies_empty_and_unselected_preserve_source_inventory() {
    for text in [
        "",
        "theorem Plain: 0 = 0;",
        "definition let n be object; func Quiet: quiet(n) -> object equals n; algorithm still(n) -> object do return n; end; end;",
        "definition let n be object; func Target: target(n) -> object equals n; func Caller: caller(n) -> object equals target(n); algorithm run(n) -> object do return target(n); end; end;",
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let inventory = format!(
            "{:?}",
            crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap()
        );
        let dependencies = crate::symbols::source_definiens_dependencies(
            &arena,
            &env,
            &BTreeMap::new(),
            &BTreeMap::new(),
        )
        .unwrap();
        assert!(dependencies.is_empty());
        assert_eq!(
            format!(
                "{:?}",
                crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap()
            ),
            inventory
        );
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn source_definiens_dependencies_cover_all_bodies_and_conditional_branches() {
    let text = "definition let n be object; func Target: target(n) -> object equals n; pred Guard: guard n means thesis; attr Marked: n is marked means thesis; mode Radix: Radix is object; func Cases: choose(n) -> object equals target(n) if (guard n), target(n) if (guard n) otherwise target(n); func Means: meansfun(n) -> object means guard target(n) if (guard n), guard n if (guard n) otherwise guard n; pred Pred: predicate n means guard n if (guard n), guard n if (guard n) otherwise guard n; attr Attr: n is decorated means guard n if (guard n), guard n if (guard n) otherwise guard n; mode Expanded: Expanded is marked Radix; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let target = definiens_symbol_at(&env, text, "func Target:");
    let guard = definiens_symbol_at(&env, text, "pred Guard:");
    let marked = definiens_symbol_at(&env, text, "attr Marked:");
    let radix = definiens_symbol_at(&env, text, "mode Radix:");
    let mut selections = BTreeMap::new();
    let mut expected = Vec::new();
    for (declaration, body, sites) in [
        (
            "func Cases:",
            "equals",
            vec![
                ("target", SurfaceNodeKind::TermReference, target),
                ("guard", SurfaceNodeKind::PredicateHead, guard),
            ],
        ),
        (
            "func Means:",
            "means",
            vec![
                ("target", SurfaceNodeKind::TermReference, target),
                ("guard", SurfaceNodeKind::PredicateHead, guard),
            ],
        ),
        (
            "pred Pred:",
            "means",
            vec![("guard", SurfaceNodeKind::PredicateHead, guard)],
        ),
        (
            "attr Attr:",
            "means",
            vec![("guard", SurfaceNodeKind::PredicateHead, guard)],
        ),
        (
            "mode Expanded:",
            "is",
            vec![
                ("marked", SurfaceNodeKind::AttributeRef, marked),
                ("Radix", SurfaceNodeKind::TypeHead, radix),
            ],
        ),
    ] {
        let owner = definiens_symbol_at(&env, text, declaration);
        let declaration_start = text.find(declaration).unwrap();
        let body_start =
            declaration_start + text[declaration_start..].find(body).unwrap() + body.len();
        let body_end = body_start + text[body_start..].find(';').unwrap();
        for (spelling, kind, selected) in sites {
            for (offset, _) in text[body_start..body_end].match_indices(spelling) {
                let site = definiens_selections(
                    &ast,
                    &[(body_start + offset, spelling, kind.clone(), selected)],
                );
                let reference = site.values().next().unwrap();
                expected.push((owner, selected, owner.contribution(), reference.range()));
                selections.extend(site);
            }
        }
    }
    assert_eq!(expected.len(), 23);
    let dependencies =
        crate::symbols::source_definiens_dependencies(&arena, &env, &selections, &BTreeMap::new())
            .unwrap();
    assert_definiens_edges(&dependencies, &expected);
    assert!(
        crate::symbols::source_algorithm_call_inventory(&arena, &env)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn source_definiens_dependencies_preserve_nested_repeated_self_and_algorithm_anchors() {
    let text = "definition let n be object; func Target: target(n) -> object equals n; algorithm run(n) -> object do return n; end; func Caller: caller(n) -> object equals target(target(n)) if target(n) = n otherwise run(caller(n)); end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let target = definiens_symbol_at(&env, text, "func Target:");
    let algorithm = definiens_symbol_at(&env, text, "algorithm run");
    let caller = definiens_symbol_at(&env, text, "func Caller:");
    let start = text.find("equals target").unwrap() + "equals ".len();
    let mut selections = BTreeMap::new();
    let mut expected = Vec::new();
    for (spelling, selected) in [("target", target), ("run", algorithm), ("caller", caller)] {
        for (offset, _) in text[start..].match_indices(spelling) {
            let site = definiens_selections(
                &ast,
                &[(
                    start + offset,
                    spelling,
                    SurfaceNodeKind::TermReference,
                    selected,
                )],
            );
            expected.push((
                caller,
                selected,
                caller.contribution(),
                site.values().next().unwrap().range(),
            ));
            selections.extend(site);
        }
    }
    let dependencies =
        crate::symbols::source_definiens_dependencies(&arena, &env, &selections, &BTreeMap::new())
            .unwrap();
    assert_definiens_edges(&dependencies, &expected);
    assert_eq!(dependencies.len(), 5);
    let rows = crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].calls().is_empty());
}

#[test]
fn source_definiens_dependencies_use_original_redefinitions_and_algorithm_synonym_chains() {
    let text = "definition let n be object; func Target: target(n) -> object equals n; pred Guard: guard n means thesis; func BaseF: f(n) -> object equals n; pred BaseP: p n means thesis; attr BaseA: n is marked means thesis; algorithm run(n) -> object do return n; end; redefine func RF: f(n) -> object equals target(n); coherence by Proof; redefine pred RP: p n means guard n; coherence by Proof; redefine attr RA: n is marked means guard n; coherence by Proof; synonym alias(n) for run(n); synonym chain(n) for alias(n); func Caller: caller(n) -> object equals chain(n); end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let target = definiens_symbol_at(&env, text, "func Target:");
    let guard = definiens_symbol_at(&env, text, "pred Guard:");
    let algorithm = definiens_symbol_at(&env, text, "algorithm run");
    let mut originals = BTreeMap::new();
    for (relation, kind, original) in [
        (
            "redefine func RF:",
            SurfaceNodeKind::FunctorRedefinition,
            "func BaseF:",
        ),
        (
            "redefine pred RP:",
            SurfaceNodeKind::PredicateRedefinition,
            "pred BaseP:",
        ),
        (
            "redefine attr RA:",
            SurfaceNodeKind::AttributeRedefinition,
            "attr BaseA:",
        ),
        (
            "synonym alias",
            SurfaceNodeKind::NotationAlias,
            "algorithm run",
        ),
        (
            "synonym chain",
            SurfaceNodeKind::NotationAlias,
            "synonym alias",
        ),
    ] {
        let node = ast
            .node_views()
            .find(|node| node.kind() == &kind && node.range().start == text.find(relation).unwrap())
            .unwrap();
        originals.insert(
            node.id(),
            crate::resolved_ast::SymbolRef::new(
                definiens_symbol_at(&env, text, original).symbol().clone(),
                node.range(),
            ),
        );
    }
    assert!(
        crate::symbols::source_definiens_dependencies(&arena, &env, &BTreeMap::new(), &originals)
            .unwrap()
            .is_empty()
    );
    let mut selections = BTreeMap::new();
    let mut expected = Vec::new();
    for (relation, original, spelling, kind, selected, canonical_target) in [
        (
            "redefine func RF:",
            "func BaseF:",
            "target",
            SurfaceNodeKind::TermReference,
            target,
            target,
        ),
        (
            "redefine pred RP:",
            "pred BaseP:",
            "guard",
            SurfaceNodeKind::PredicateHead,
            guard,
            guard,
        ),
        (
            "redefine attr RA:",
            "attr BaseA:",
            "guard",
            SurfaceNodeKind::PredicateHead,
            guard,
            guard,
        ),
        (
            "func Caller:",
            "func Caller:",
            "chain",
            SurfaceNodeKind::TermReference,
            definiens_symbol_at(&env, text, "synonym chain"),
            algorithm,
        ),
    ] {
        let relation_start = text.find(relation).unwrap();
        let body_start = relation_start
            + text[relation_start..]
                .find(
                    if relation.starts_with("func") || relation.starts_with("redefine func") {
                        "equals"
                    } else {
                        "means"
                    },
                )
                .unwrap();
        let start = body_start + text[body_start..].find(spelling).unwrap();
        let site = definiens_selections(&ast, &[(start, spelling, kind, selected)]);
        expected.push((
            definiens_symbol_at(&env, text, original),
            canonical_target,
            definiens_symbol_at(&env, text, relation).contribution(),
            site.values().next().unwrap().range(),
        ));
        selections.extend(site);
    }
    let dependencies =
        crate::symbols::source_definiens_dependencies(&arena, &env, &selections, &originals)
            .unwrap();
    assert_definiens_edges(&dependencies, &expected);
    for relation in originals.keys() {
        let mut missing = originals.clone();
        missing.remove(relation);
        assert!(
            crate::symbols::source_definiens_dependencies(&arena, &env, &selections, &missing)
                .is_err()
        );
    }
}

#[test]
fn source_definiens_dependencies_respect_overload_selection_and_exclude_non_body_sites() {
    let text = "definition let n,m be object; mode Family: Family of n is object; func First: target(n) -> object equals n; func Second: target(n,m) -> object equals n; func Caller: caller(n) -> Family of target(n) means it = target(n); coherence proof thus target(n) = n; end; algorithm run(n) -> object do return target(n); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let first = definiens_symbol_at(&env, text, "func First:");
    let second = definiens_symbol_at(&env, text, "func Second:");
    let caller = definiens_symbol_at(&env, text, "func Caller:");
    let (_, candidates) = crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates.values().next().unwrap().len(), 2);
    assert!(
        candidates
            .values()
            .next()
            .unwrap()
            .iter()
            .any(|entry| std::ptr::eq(*entry, first))
    );
    assert!(
        candidates
            .values()
            .next()
            .unwrap()
            .iter()
            .any(|entry| std::ptr::eq(*entry, second))
    );
    let body = text.find("means it = target").unwrap() + "means it = ".len();
    for selected in [first, second] {
        let selections = definiens_selections(
            &ast,
            &[(body, "target", SurfaceNodeKind::TermReference, selected)],
        );
        let dependencies = crate::symbols::source_definiens_dependencies(
            &arena,
            &env,
            &selections,
            &BTreeMap::new(),
        )
        .unwrap();
        assert_definiens_edges(
            &dependencies,
            &[(
                caller,
                selected,
                caller.contribution(),
                selections.values().next().unwrap().range(),
            )],
        );
        for (start, spelling, kind) in [
            (
                text.find("Family of target").unwrap() + "Family of ".len(),
                "target",
                SurfaceNodeKind::TermReference,
            ),
            (
                text.find("thus target").unwrap() + "thus ".len(),
                "target",
                SurfaceNodeKind::TermReference,
            ),
            (
                text.find("means it").unwrap() + "means ".len(),
                "it",
                SurfaceNodeKind::ItTerm,
            ),
        ] {
            let mut invalid = selections.clone();
            invalid.extend(definiens_selections(
                &ast,
                &[(start, spelling, kind, selected)],
            ));
            assert!(
                crate::symbols::source_definiens_dependencies(
                    &arena,
                    &env,
                    &invalid,
                    &BTreeMap::new()
                )
                .is_err()
            );
        }
    }
    let (_, unchanged) = crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap();
    assert_eq!(candidates, unchanged);
}

#[test]
fn source_definiens_dependencies_refuse_invalid_inputs_and_relation_associations_atomically() {
    use crate::resolved_ast::{ImportResolution, ResolvedImport, ResolvedImports, SymbolRef};
    let text = "definition let n be object; func Target: target(n) -> object equals n; pred Guard: guard n means thesis; func Caller: caller(n) -> object equals target(n); end;";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let target = definiens_symbol_at(&env, text, "func Target:");
    let guard = definiens_symbol_at(&env, text, "pred Guard:");
    let start = text.rfind("target(n)").unwrap();
    let selected = definiens_selections(
        &ast,
        &[(start, "target", SurfaceNodeKind::TermReference, target)],
    );
    let (&site, reference) = selected.first_key_value().unwrap();
    assert_eq!(
        crate::symbols::source_definiens_dependencies(&arena, &env, &selected, &BTreeMap::new())
            .unwrap()
            .len(),
        1
    );
    let (_, _, _, stale, _) =
        parsed_private_theorem_fixture(&text.replace("func Target:", "func Changed:"));
    let (larger, _, _, augmented, _) =
        parsed_private_theorem_fixture(&format!("{text} theorem Added: 0 = 0;"));
    let foreign = SurfaceResolvedArena::lower(&ast, &module_id("pkg", "foreign")).unwrap();
    for (source, symbols) in [(&arena, &stale), (&arena, &augmented), (&foreign, &env)] {
        let before = (source.clone(), symbols.clone(), selected.clone());
        assert!(
            crate::symbols::source_definiens_dependencies(
                source,
                symbols,
                &selected,
                &BTreeMap::new()
            )
            .is_err()
        );
        assert_eq!((source.clone(), symbols.clone(), selected.clone()), before);
    }
    let mut imports = ResolvedImports::new();
    let import = imports.push_import(ResolvedImport::new(
        arena.resolved_node_for(ast.root().unwrap()).unwrap(),
        reference.range(),
        "external",
        None,
        ImportResolution::Resolved(module_id("pkg", "external")),
        target.origin().clone(),
    ));
    let unknown = SymbolId::new(
        module_id("pkg", "foreign"),
        LocalSymbolId::new("missing"),
        FullyQualifiedName::new("foreign.missing"),
    );
    let mut bad_range = reference.range();
    bad_range.end += 1;
    let mut foreign_range = reference.range();
    foreign_range.source_id = distinct_source_ids().1;
    for (node, invalid_reference) in [
        (ast.root().unwrap(), reference.clone()),
        (larger.root().unwrap(), reference.clone()),
        (site, SymbolRef::new(unknown, reference.range())),
        (
            site,
            SymbolRef::new(guard.symbol().clone(), reference.range()),
        ),
        (site, SymbolRef::new(target.symbol().clone(), bad_range)),
        (site, SymbolRef::new(target.symbol().clone(), foreign_range)),
        (site, reference.clone().with_import(import)),
    ] {
        let mut invalid = selected.clone();
        invalid.insert(node, invalid_reference);
        let before = (arena.clone(), env.clone(), invalid.clone());
        assert!(
            crate::symbols::source_definiens_dependencies(&arena, &env, &invalid, &BTreeMap::new())
                .is_err()
        );
        assert_eq!((arena.clone(), env.clone(), invalid), before);
    }
    let mut builder = SurfaceAstBuilder::new(ast.source_id);
    let mut rebuilt = Vec::new();
    for node in ast.node_views() {
        let children = node
            .children()
            .iter()
            .map(|id| rebuilt[id.index()])
            .collect::<Vec<_>>();
        let next = match node.kind() {
            SurfaceNodeKind::Token(token) if node.range().start == start => {
                builder.add_recovered_token(token.kind, token.text.clone(), node.range())
            }
            SurfaceNodeKind::Token(token) => {
                builder.add_token(token.kind, token.text.clone(), node.range())
            }
            kind => builder.add_node(kind.clone(), node.range(), children),
        };
        rebuilt.push(next);
    }
    let recovered = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
    let shells = crate::declarations::DeclarationShellCollector::new(&recovered, &module).collect();
    let collected =
        crate::symbols::SignatureProjectionExtractor::new(&recovered, &shells, namespace)
            .collect(&module);
    let recovered_arena = SurfaceResolvedArena::lower(&recovered, &module).unwrap();
    for symbols in [&env, collected.env()] {
        let before = (recovered_arena.clone(), symbols.clone());
        assert!(
            crate::symbols::source_definiens_dependencies(
                &recovered_arena,
                symbols,
                &selected,
                &BTreeMap::new()
            )
            .is_err()
        );
        assert_eq!((recovered_arena.clone(), symbols.clone()), before);
    }
    let text = "definition let n be object; func Base: f(n) -> object equals n; pred Guard: guard n means thesis; redefine func Changed: f(n) -> object equals f(n); coherence by Proof; algorithm run(n) -> object do return n; end; synonym alias(n) for run(n); synonym chain(n) for alias(n); func Caller: caller(n) -> object equals chain(n); end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let base = definiens_symbol_at(&env, text, "func Base:");
    let guard = definiens_symbol_at(&env, text, "pred Guard:");
    let algorithm = definiens_symbol_at(&env, text, "algorithm run");
    let alias = definiens_symbol_at(&env, text, "synonym alias");
    let chain = definiens_symbol_at(&env, text, "synonym chain");
    let mut originals = BTreeMap::new();
    for (marker, kind, target) in [
        (
            "redefine func Changed:",
            SurfaceNodeKind::FunctorRedefinition,
            base,
        ),
        ("synonym alias", SurfaceNodeKind::NotationAlias, algorithm),
        ("synonym chain", SurfaceNodeKind::NotationAlias, alias),
    ] {
        let node = ast
            .node_views()
            .find(|node| node.kind() == &kind && node.range().start == text.find(marker).unwrap())
            .unwrap();
        originals.insert(
            node.id(),
            SymbolRef::new(target.symbol().clone(), node.range()),
        );
    }
    let selected = definiens_selections(
        &ast,
        &[
            (
                text.find("equals f(n)").unwrap() + "equals ".len(),
                "f",
                SurfaceNodeKind::TermReference,
                base,
            ),
            (
                text.rfind("chain(n)").unwrap(),
                "chain",
                SurfaceNodeKind::TermReference,
                chain,
            ),
        ],
    );
    assert_eq!(
        crate::symbols::source_definiens_dependencies(&arena, &env, &selected, &originals)
            .unwrap()
            .len(),
        2
    );
    let relation = *originals
        .keys()
        .find(|id| ast.node_view(**id).unwrap().kind() == &SurfaceNodeKind::FunctorRedefinition)
        .unwrap();
    let alias_node = *originals
        .keys()
        .find(|id| {
            ast.node_view(**id).unwrap().range().start == text.find("synonym alias").unwrap()
        })
        .unwrap();
    let mut invalid_maps = Vec::new();
    let mut missing = originals.clone();
    missing.remove(&relation);
    invalid_maps.push(missing);
    for target in [
        guard,
        algorithm,
        chain,
        definiens_symbol_at(&env, text, "func Caller:"),
    ] {
        let mut invalid = originals.clone();
        invalid.insert(
            relation,
            SymbolRef::new(
                target.symbol().clone(),
                ast.node_view(relation).unwrap().range(),
            ),
        );
        invalid_maps.push(invalid);
    }
    let mut wrong_range = originals.clone();
    wrong_range.insert(
        relation,
        SymbolRef::new(
            base.symbol().clone(),
            source_range_from_anchor(base.origin().anchor()).unwrap(),
        ),
    );
    invalid_maps.push(wrong_range);
    let mut cycle = originals.clone();
    cycle.insert(
        alias_node,
        SymbolRef::new(
            chain.symbol().clone(),
            ast.node_view(alias_node).unwrap().range(),
        ),
    );
    invalid_maps.push(cycle);
    let mut bogus_site = originals.clone();
    bogus_site.insert(
        ast.root().unwrap(),
        SymbolRef::new(
            base.symbol().clone(),
            ast.node_view(ast.root().unwrap()).unwrap().range(),
        ),
    );
    invalid_maps.push(bogus_site);
    for invalid in invalid_maps {
        let before = (
            arena.clone(),
            env.clone(),
            selected.clone(),
            invalid.clone(),
        );
        assert!(
            crate::symbols::source_definiens_dependencies(&arena, &env, &selected, &invalid)
                .is_err()
        );
        assert_eq!(
            (arena.clone(), env.clone(), selected.clone(), invalid),
            before
        );
    }
}

#[test]
fn source_algorithm_recursive_groups_require_explicit_complete_selections_and_preserve_inputs() {
    for text in [
        "",
        "theorem Plain: 0 = 0;",
        "definition let n be object; algorithm quiet(n) -> object do return n; end; end;",
        "definition let n be object; algorithm quiet(n) -> object do return quiet(n); end; end;",
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let inventory = format!(
            "{:?}",
            crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap()
        );
        let candidates = format!(
            "{:?}",
            crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap()
        );
        let dependencies = crate::symbols::source_definiens_dependencies(
            &arena,
            &env,
            &BTreeMap::new(),
            &BTreeMap::new(),
        )
        .unwrap();
        let result = crate::symbols::source_algorithm_recursive_groups(
            &arena,
            &env,
            &BTreeMap::new(),
            &BTreeMap::new(),
        )
        .unwrap();
        if text.contains("return quiet(n)") {
            assert_eq!(result, None);
            let owner = definiens_symbol_at(&env, text, "algorithm quiet");
            let selected = definiens_selections(
                &ast,
                &[(
                    text.rfind("quiet(n)").unwrap(),
                    "quiet(n)",
                    SurfaceNodeKind::ApplicationTerm,
                    owner,
                )],
            );
            let groups = crate::symbols::source_algorithm_recursive_groups(
                &arena,
                &env,
                &selected,
                &BTreeMap::new(),
            )
            .unwrap()
            .unwrap();
            assert_eq!(groups, vec![vec![owner]]);
            assert!(std::ptr::eq(groups[0][0], owner));
        } else {
            assert_eq!(result, Some(Vec::new()));
        }
        assert_eq!(
            format!(
                "{:?}",
                crate::symbols::source_algorithm_call_inventory(&arena, &env).unwrap()
            ),
            inventory
        );
        assert_eq!(
            format!(
                "{:?}",
                crate::symbols::source_algorithm_call_candidates(&arena, &env).unwrap()
            ),
            candidates
        );
        assert_eq!(
            crate::symbols::source_definiens_dependencies(
                &arena,
                &env,
                &BTreeMap::new(),
                &BTreeMap::new()
            )
            .unwrap(),
            dependencies
        );
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn source_algorithm_recursive_groups_cover_partial_terminating_and_all_body_occurrences() {
    let text = "definition let n be object; mode FamilyDef: Family of n is object; algorithm recur(n) -> Family[shape(n)] requires allowed(n) = n ensures result = promised(n) decreasing measure(n) do var x := recur(recur(n)); x := recur(n); assert n = n by computation(recur(n)); return recur(n); end; terminating algorithm total(n) -> object decreasing n do return total(n); end; algorithm headers(n) -> object requires headers(n) = n do return n; end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let recur = definiens_symbol_at(&env, text, "algorithm recur");
    let total = definiens_symbol_at(&env, text, "terminating algorithm total");
    let mut selected = BTreeMap::new();
    for (marker, application, owner) in [
        ("var x := recur(recur(n))", "recur(recur(n))", recur),
        ("recur(recur(n))", "recur(n)", recur),
        ("x := recur(n)", "recur(n)", recur),
        ("computation(recur(n))", "recur(n)", recur),
        ("return recur(n)", "recur(n)", recur),
        ("return total(n)", "total(n)", total),
    ] {
        let start = text.find(marker).unwrap() + marker.find(application).unwrap();
        selected.extend(definiens_selections(
            &ast,
            &[(start, application, SurfaceNodeKind::ApplicationTerm, owner)],
        ));
    }
    assert_eq!(selected.len(), 6);
    let before = (ast.clone(), env.clone(), arena.clone(), selected.clone());
    assert_eq!(
        crate::symbols::source_algorithm_recursive_groups(
            &arena,
            &env,
            &selected,
            &BTreeMap::new()
        )
        .unwrap(),
        Some(vec![vec![recur], vec![total]])
    );
    for site in selected.keys() {
        let mut missing = selected.clone();
        missing.remove(site);
        assert_eq!(
            crate::symbols::source_algorithm_recursive_groups(
                &arena,
                &env,
                &missing,
                &BTreeMap::new()
            )
            .unwrap(),
            None
        );
    }
    for application in [
        "shape(n)",
        "allowed(n)",
        "promised(n)",
        "measure(n)",
        "headers(n)",
    ] {
        let start = if application == "headers(n)" {
            text.rfind(application).unwrap()
        } else {
            text.find(application).unwrap()
        };
        let mut invalid = selected.clone();
        invalid.extend(definiens_selections(
            &ast,
            &[(start, application, SurfaceNodeKind::ApplicationTerm, recur)],
        ));
        assert!(
            crate::symbols::source_algorithm_recursive_groups(
                &arena,
                &env,
                &invalid,
                &BTreeMap::new()
            )
            .is_err()
        );
    }
    assert_eq!((ast, env, arena, selected), before);
}

#[test]
fn source_algorithm_recursive_groups_are_maximal_and_ordered_with_tails_and_disjoint_components() {
    let text = "definition let n be object; algorithm tail(n) -> object do return alpha(n); end; algorithm alpha(n) -> object do return gamma(n); end; algorithm pairone(n) -> object do return pairtwo(n); end; algorithm gamma(n) -> object do return beta(n); end; algorithm pairtwo(n) -> object do return pairone(n); end; algorithm beta(n) -> object do return alpha(n); end; algorithm sink(n) -> object do return n; end; algorithm acyclic(n) -> object do return sink(n); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let mut selected = BTreeMap::new();
    for (caller, callee) in [
        ("tail", "alpha"),
        ("alpha", "gamma"),
        ("pairone", "pairtwo"),
        ("gamma", "beta"),
        ("pairtwo", "pairone"),
        ("beta", "alpha"),
        ("acyclic", "sink"),
    ] {
        let marker = format!("algorithm {caller}(n) -> object do return ");
        let application = format!("{callee}(n)");
        let target = definiens_symbol_at(&env, text, &format!("algorithm {callee}"));
        selected.extend(definiens_selections(
            &ast,
            &[(
                text.find(&marker).unwrap() + marker.len(),
                &application,
                SurfaceNodeKind::ApplicationTerm,
                target,
            )],
        ));
    }
    let expected = vec![
        vec![
            definiens_symbol_at(&env, text, "algorithm alpha"),
            definiens_symbol_at(&env, text, "algorithm gamma"),
            definiens_symbol_at(&env, text, "algorithm beta"),
        ],
        vec![
            definiens_symbol_at(&env, text, "algorithm pairone"),
            definiens_symbol_at(&env, text, "algorithm pairtwo"),
        ],
    ];
    assert_eq!(
        crate::symbols::source_algorithm_recursive_groups(
            &arena,
            &env,
            &selected,
            &BTreeMap::new()
        )
        .unwrap(),
        Some(expected)
    );
}

#[test]
fn source_algorithm_recursive_groups_do_not_connect_blocks_or_logical_definiens_paths() {
    let text = "definition let n be object; func Bridge: bridge(n) -> object equals mixed(n); algorithm first(n) -> object do return second(n); end; algorithm mixed(n) -> object do return bridge(n); end; end; definition let n be object; algorithm second(n) -> object do return first(n); end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let first = definiens_symbol_at(&env, text, "algorithm first");
    let second = definiens_symbol_at(&env, text, "algorithm second");
    let mixed = definiens_symbol_at(&env, text, "algorithm mixed");
    let bridge = definiens_symbol_at(&env, text, "func Bridge:");
    let mut selected = BTreeMap::new();
    for (application, target) in [
        ("second(n)", second),
        ("bridge(n)", bridge),
        ("first(n)", first),
    ] {
        selected.extend(definiens_selections(
            &ast,
            &[(
                text.find(&format!("return {application}")).unwrap() + 7,
                application,
                SurfaceNodeKind::ApplicationTerm,
                target,
            )],
        ));
    }
    assert_eq!(
        crate::symbols::source_algorithm_recursive_groups(
            &arena,
            &env,
            &selected,
            &BTreeMap::new()
        )
        .unwrap(),
        Some(Vec::new())
    );
    let logical = definiens_selections(
        &ast,
        &[(
            text.find("equals mixed(n)").unwrap() + 7,
            "mixed",
            SurfaceNodeKind::TermReference,
            mixed,
        )],
    );
    assert_eq!(
        crate::symbols::source_definiens_dependencies(&arena, &env, &logical, &BTreeMap::new())
            .unwrap()
            .len(),
        1
    );
    selected.extend(logical);
    assert!(
        crate::symbols::source_algorithm_recursive_groups(
            &arena,
            &env,
            &selected,
            &BTreeMap::new()
        )
        .is_err()
    );
}

#[test]
fn source_algorithm_recursive_groups_follow_original_synonyms_and_explicit_overload_choices() {
    use crate::resolved_ast::SymbolRef;
    let text = "definition let n be object; algorithm run(n) -> object do return chain(n); end; synonym alias(n) for run(n); synonym chain(n) for alias(n); algorithm shared(n) -> object do return shared(n); end; func Shared: shared(n) -> object equals n; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let run = definiens_symbol_at(&env, text, "algorithm run");
    let shared = definiens_symbol_at(&env, text, "algorithm shared");
    let logical = definiens_symbol_at(&env, text, "func Shared:");
    let alias = definiens_symbol_at(&env, text, "synonym alias");
    let chain = definiens_symbol_at(&env, text, "synonym chain");
    let mut originals = BTreeMap::new();
    for (marker, target) in [("synonym alias", run), ("synonym chain", alias)] {
        let node = ast
            .node_views()
            .find(|node| {
                node.kind() == &SurfaceNodeKind::NotationAlias
                    && node.range().start == text.find(marker).unwrap()
            })
            .unwrap();
        originals.insert(
            node.id(),
            SymbolRef::new(target.symbol().clone(), node.range()),
        );
    }
    let mut selected = definiens_selections(
        &ast,
        &[(
            text.find("return chain(n)").unwrap() + 7,
            "chain(n)",
            SurfaceNodeKind::ApplicationTerm,
            chain,
        )],
    );
    for (target, expected) in [
        (logical, vec![vec![run]]),
        (shared, vec![vec![run], vec![shared]]),
    ] {
        selected.extend(definiens_selections(
            &ast,
            &[(
                text.find("return shared(n)").unwrap() + 7,
                "shared(n)",
                SurfaceNodeKind::ApplicationTerm,
                target,
            )],
        ));
        assert_eq!(
            crate::symbols::source_algorithm_recursive_groups(&arena, &env, &selected, &originals)
                .unwrap(),
            Some(expected)
        );
    }
    let text = "definition let n be object; func Base: f(n) -> object equals n; redefine func Changed: f(n) -> object equals n; coherence by Proof; algorithm run(n) -> object do return n; end; synonym alias(n) for run(n); end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let mut originals = BTreeMap::new();
    for (marker, kind, target) in [
        (
            "redefine func Changed:",
            SurfaceNodeKind::FunctorRedefinition,
            "func Base:",
        ),
        (
            "synonym alias",
            SurfaceNodeKind::NotationAlias,
            "algorithm run",
        ),
    ] {
        let node = ast
            .node_views()
            .find(|node| node.kind() == &kind && node.range().start == text.find(marker).unwrap())
            .unwrap();
        originals.insert(
            node.id(),
            SymbolRef::new(
                definiens_symbol_at(&env, text, target).symbol().clone(),
                node.range(),
            ),
        );
    }
    assert_eq!(
        crate::symbols::source_algorithm_recursive_groups(
            &arena,
            &env,
            &BTreeMap::new(),
            &originals
        )
        .unwrap(),
        Some(Vec::new())
    );
}

#[test]
fn source_algorithm_recursive_groups_refuse_invalid_associations_atomically_even_when_incomplete() {
    use crate::resolved_ast::{ImportResolution, ResolvedImport, ResolvedImports, SymbolRef};
    let text = "definition let n be object; pred Guard: guard n means thesis; algorithm run(n) -> object do return chain(run(n)); end; synonym alias(n) for run(n); synonym chain(n) for alias(n); end;";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let run = definiens_symbol_at(&env, text, "algorithm run");
    let guard = definiens_symbol_at(&env, text, "pred Guard:");
    let alias = definiens_symbol_at(&env, text, "synonym alias");
    let chain = definiens_symbol_at(&env, text, "synonym chain");
    let start = text.find("chain(run(n))").unwrap();
    let selected = definiens_selections(
        &ast,
        &[
            (
                start,
                "chain(run(n))",
                SurfaceNodeKind::ApplicationTerm,
                chain,
            ),
            (start + 6, "run(n)", SurfaceNodeKind::ApplicationTerm, run),
        ],
    );
    let mut originals = BTreeMap::new();
    for (marker, target) in [("synonym alias", run), ("synonym chain", alias)] {
        let node = ast
            .node_views()
            .find(|node| {
                node.kind() == &SurfaceNodeKind::NotationAlias
                    && node.range().start == text.find(marker).unwrap()
            })
            .unwrap();
        originals.insert(
            node.id(),
            SymbolRef::new(target.symbol().clone(), node.range()),
        );
    }
    assert_eq!(
        crate::symbols::source_algorithm_recursive_groups(&arena, &env, &selected, &originals)
            .unwrap(),
        Some(vec![vec![run]])
    );
    let (_, _, _, stale, _) =
        parsed_private_theorem_fixture(&text.replace("pred Guard:", "pred Other:"));
    let (_, _, _, augmented, _) =
        parsed_private_theorem_fixture(&format!("{text} theorem Added: 0 = 0;"));
    let foreign = SurfaceResolvedArena::lower(&ast, &module_id("pkg", "foreign")).unwrap();
    for (source, symbols) in [(&arena, &stale), (&arena, &augmented), (&foreign, &env)] {
        let before = (source.clone(), symbols.clone());
        assert!(
            crate::symbols::source_algorithm_recursive_groups(
                source, symbols, &selected, &originals
            )
            .is_err()
        );
        assert_eq!((source.clone(), symbols.clone()), before);
    }
    let site = algorithm_inventory_node_at(
        &ast,
        start,
        "chain(run(n))",
        SurfaceNodeKind::ApplicationTerm,
    );
    let reference = &selected[&site];
    let mut imports = ResolvedImports::new();
    let import = imports.push_import(ResolvedImport::new(
        arena.resolved_node_for(ast.root().unwrap()).unwrap(),
        reference.range(),
        "external",
        None,
        ImportResolution::Resolved(module_id("pkg", "external")),
        run.origin().clone(),
    ));
    let mut wrong_range = reference.range();
    wrong_range.end += 1;
    let mut foreign_range = reference.range();
    foreign_range.source_id = distinct_source_ids().1;
    let unknown = SymbolId::new(
        module_id("pkg", "foreign"),
        LocalSymbolId::new("missing"),
        FullyQualifiedName::new("foreign.missing"),
    );
    for (node, invalid_reference) in [
        (ast.root().unwrap(), reference.clone()),
        (
            algorithm_inventory_node_at(&ast, start, "chain", SurfaceNodeKind::TermReference),
            reference.clone(),
        ),
        (site, SymbolRef::new(unknown, reference.range())),
        (
            site,
            SymbolRef::new(guard.symbol().clone(), reference.range()),
        ),
        (site, SymbolRef::new(run.symbol().clone(), wrong_range)),
        (site, SymbolRef::new(run.symbol().clone(), foreign_range)),
        (site, reference.clone().with_import(import)),
    ] {
        // Deliberately leave the nested application missing: invalid data wins over incompleteness.
        let invalid = BTreeMap::from([(node, invalid_reference)]);
        let before = (
            arena.clone(),
            env.clone(),
            invalid.clone(),
            originals.clone(),
        );
        assert!(
            crate::symbols::source_algorithm_recursive_groups(&arena, &env, &invalid, &originals)
                .is_err()
        );
        assert_eq!(
            (arena.clone(), env.clone(), invalid, originals.clone()),
            before
        );
    }
    let alias_node = *originals
        .keys()
        .find(|id| {
            ast.node_view(**id).unwrap().range().start == text.find("synonym alias").unwrap()
        })
        .unwrap();
    let mut invalid_originals = Vec::new();
    for relation in originals.keys() {
        let mut missing = originals.clone();
        missing.remove(relation);
        invalid_originals.push(missing);
    }
    let range = ast.node_view(alias_node).unwrap().range();
    for target in [guard, chain] {
        let mut invalid = originals.clone();
        invalid.insert(alias_node, SymbolRef::new(target.symbol().clone(), range));
        invalid_originals.push(invalid);
    }
    let mut invalid = originals.clone();
    invalid.insert(
        alias_node,
        SymbolRef::new(run.symbol().clone(), reference.range()),
    );
    invalid_originals.push(invalid);
    let mut invalid = originals.clone();
    invalid.insert(ast.root().unwrap(), reference.clone());
    invalid_originals.push(invalid);
    for invalid in invalid_originals {
        let before = (selected.clone(), invalid.clone());
        assert!(
            crate::symbols::source_algorithm_recursive_groups(&arena, &env, &selected, &invalid)
                .is_err()
        );
        assert_eq!((selected.clone(), invalid), before);
    }
    let mut builder = SurfaceAstBuilder::new(ast.source_id);
    let mut rebuilt = Vec::new();
    for node in ast.node_views() {
        let children = node
            .children()
            .iter()
            .map(|id| rebuilt[id.index()])
            .collect::<Vec<_>>();
        let next = match node.kind() {
            SurfaceNodeKind::Token(token) if node.range().start == start => {
                builder.add_recovered_token(token.kind, token.text.clone(), node.range())
            }
            SurfaceNodeKind::Token(token) => {
                builder.add_token(token.kind, token.text.clone(), node.range())
            }
            kind => builder.add_node(kind.clone(), node.range(), children),
        };
        rebuilt.push(next);
    }
    let recovered = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
    let shells = crate::declarations::DeclarationShellCollector::new(&recovered, &module).collect();
    let collected =
        crate::symbols::SignatureProjectionExtractor::new(&recovered, &shells, namespace)
            .collect(&module);
    let recovered_arena = SurfaceResolvedArena::lower(&recovered, &module).unwrap();
    for symbols in [&env, collected.env()] {
        assert!(
            crate::symbols::source_algorithm_recursive_groups(
                &recovered_arena,
                symbols,
                &selected,
                &originals
            )
            .is_err()
        );
    }
}

#[test]
fn algorithm_definition_labels_preserve_borrowed_owners_and_original_tokens() {
    let text =
        include_str!("../../../../tests/miz/pass/parser/pass_parser_terminating_labels_001.miz");
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let before = (ast.clone(), env.clone(), arena.clone());
    let rows = crate::symbols::source_algorithm_definition_labels(&arena, &env).unwrap();
    assert_eq!(rows.len(), 4);
    for ((owner, label), (spelling, name, visibility)) in rows.iter().zip([
        ("PublicDef", "public_alg", Visibility::Public),
        ("PrivateDef", "hidden", Visibility::Private),
        ("DefaultDef", "default_alg", Visibility::Public),
        ("TemplateDef", "templated", Visibility::Public),
    ]) {
        let start = text.find(&format!("{spelling}:")).unwrap();
        let token = ast.node_view(*label).unwrap();
        assert_eq!(
            token.range(),
            range(ast.source_id, start, start + spelling.len())
        );
        assert_eq!(token.as_token().unwrap().kind, SurfaceTokenKind::Identifier);
        assert_eq!(token.as_token().unwrap().text.as_ref(), spelling);
        let expected = env
            .symbols()
            .iter()
            .find(|entry| entry.primary_spelling() == name)
            .unwrap();
        assert!(std::ptr::eq(*owner, expected));
        assert_eq!(owner.kind(), SymbolKind::Algorithm);
        assert_eq!(owner.visibility(), visibility);
        assert_eq!(owner.origin().source_id(), ast.source_id);
        let declaration = source_range_from_anchor(owner.origin().anchor()).unwrap();
        assert!(declaration.start <= start && start + spelling.len() <= declaration.end);
        assert!(arena.resolved_node_for(*label).is_some());
    }
    assert_eq!(
        crate::symbols::source_algorithm_definition_labels(&arena, &env).unwrap(),
        rows
    );
    assert_eq!((ast, env, arena), before);
}

#[test]
fn algorithm_definition_labels_skip_empty_nonalgorithm_and_unlabelled_sources() {
    for text in [
        "",
        "theorem Unrelated: 0 = 0;",
        "definition let n be object; func OtherDef: other(n) -> object equals n; pred GuardDef: guard n means n = n; end;",
        "definition terminating algorithm total() -> object do end; algorithm partial() -> object do end; end;",
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
        let before = (ast.clone(), env.clone(), arena.clone());
        assert!(
            crate::symbols::source_algorithm_definition_labels(&arena, &env)
                .unwrap()
                .is_empty(),
            "{text}"
        );
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn algorithm_definition_labels_join_repeated_spellings_by_declaration_identity() {
    let text = "definition let n be object; terminating algorithm Repeated: same(n) -> object do return n; end; terminating algorithm Other: other() -> object do end; end; definition terminating algorithm Repeated: later() -> object do end; terminating algorithm Other: last() -> object do end; end;";
    let (ast, _, _, env, arena) = parsed_private_theorem_fixture(text);
    let rows = crate::symbols::source_algorithm_definition_labels(&arena, &env).unwrap();
    let prefixes = [
        "terminating algorithm Repeated: same(n)",
        "terminating algorithm Other: other()",
        "terminating algorithm Repeated: later()",
        "terminating algorithm Other: last()",
    ];
    assert_eq!(rows.len(), prefixes.len());
    for ((owner, token), prefix) in rows.iter().zip(prefixes) {
        let expected = definiens_symbol_at(&env, text, prefix);
        assert!(std::ptr::eq(*owner, expected));
        let start = text.find(prefix).unwrap() + "terminating algorithm ".len();
        assert_eq!(ast.node_view(*token).unwrap().range().start, start);
    }
    assert_ne!(rows[0].0.symbol(), rows[2].0.symbol());
    assert_ne!(rows[0].1, rows[2].1);
    // Repeated algorithm names in a different genuine source do not transfer ownership.
    let (_, _, _, relocated_env, relocated_arena) =
        parsed_private_theorem_fixture(&format!(":: relocated\n{text}"));
    assert_eq!(
        crate::symbols::source_algorithm_definition_labels(&relocated_arena, &relocated_env)
            .unwrap()
            .len(),
        rows.len()
    );
    for (source, symbols) in [(&arena, &relocated_env), (&relocated_arena, &env)] {
        let upstream = crate::symbols::validated_source_symbol_ast(source, symbols).unwrap_err();
        assert_eq!(
            crate::symbols::source_algorithm_definition_labels(source, symbols).unwrap_err(),
            upstream
        );
    }
}

#[test]
fn algorithm_definition_labels_follow_genuine_relocation_trivia_and_body_edits() {
    let fixture =
        include_str!("../../../../tests/miz/pass/parser/pass_parser_terminating_labels_001.miz");
    for text in [
        format!(":: λ relocation\n{fixture}"),
        fixture.replace("PublicDef:", "PublicDef :: label trivia\n :"),
        fixture.replace("return x;", "var y := x; return y;"),
    ] {
        let (ast, _, _, env, arena) = parsed_private_theorem_fixture(&text);
        let before = (ast.clone(), env.clone(), arena.clone());
        let rows = crate::symbols::source_algorithm_definition_labels(&arena, &env).unwrap();
        assert_eq!(rows.len(), 4);
        for ((owner, token), spelling) in
            rows.iter()
                .zip(["PublicDef", "PrivateDef", "DefaultDef", "TemplateDef"])
        {
            let node = ast.node_view(*token).unwrap();
            let start = text.find(spelling).unwrap();
            assert_eq!(
                node.range(),
                range(ast.source_id, start, start + spelling.len())
            );
            let owners = env
                .symbols()
                .iter()
                .filter(|entry| {
                    source_range_from_anchor(entry.origin().anchor())
                        .is_some_and(|range| range.start <= start && start < range.end)
                })
                .collect::<Vec<_>>();
            assert_eq!(owners.len(), 1);
            assert!(std::ptr::eq(*owner, owners[0]));
        }
        assert_eq!(
            crate::symbols::source_algorithm_definition_labels(&arena, &env).unwrap(),
            rows
        );
        assert_eq!((ast, env, arena), before);
    }
}

#[test]
fn algorithm_definition_labels_refuse_foreign_recovered_and_malformed_inputs_atomically() {
    use mizar_frontend::{
        orchestration::Frontend, parsing::MizarParserSeam, source::FrontendSourceLoader,
    };
    use mizar_session::{
        DiskSourceLoader, Edition, SourceInput, SourceOriginInput, normalize_path,
    };
    let text = "definition terminating algorithm First: first() -> object do end; terminating algorithm Last: last() -> object do end; end;";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    assert_eq!(
        crate::symbols::source_algorithm_definition_labels(&arena, &env)
            .unwrap()
            .len(),
        2
    );
    let (_, _, _, foreign_env, _) =
        parsed_private_theorem_fixture(&text.replace("last()", "other()"));
    let (_, _, _, augmented, _) =
        parsed_private_theorem_fixture(&format!("{text} theorem Added: 0 = 0;"));
    let foreign = SurfaceResolvedArena::lower(&ast, &module_id("pkg", "foreign")).unwrap();
    for (source, symbols) in [
        (&arena, &foreign_env),
        (&arena, &augmented),
        (&foreign, &env),
    ] {
        let before = (source.clone(), symbols.clone());
        let upstream = crate::symbols::validated_source_symbol_ast(source, symbols).unwrap_err();
        assert_eq!(
            crate::symbols::source_algorithm_definition_labels(source, symbols).unwrap_err(),
            upstream
        );
        assert_eq!((source.clone(), symbols.clone()), before);
    }
    // Frozen scope: refuse malformed labelled prefixes, including source/range/order.
    for mutation in 0..6 {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut rebuilt = Vec::new();
        for node in ast.node_views() {
            let children = node
                .children()
                .iter()
                .map(|id| rebuilt[id.index()])
                .collect();
            let mut token_range = node.range();
            let next = match node.kind() {
                SurfaceNodeKind::Token(token) => {
                    let mut kind = token.kind;
                    let mut spelling = token.text.to_string();
                    if token_range.start == text.find("Last:").unwrap() {
                        match mutation {
                            0 => kind = SurfaceTokenKind::Numeral,
                            1 => token_range.end = token_range.start,
                            2 => token_range.source_id = distinct_source_ids().1,
                            3 => token_range.end = text.len() + 1,
                            5 => token_range.start -= "algorithm ".len(),
                            _ => {}
                        }
                    }
                    if mutation == 4 && token_range.start == text.find("Last:").unwrap() + 4 {
                        spelling = ".".to_owned();
                    }
                    builder.add_token(kind, spelling, token_range)
                }
                kind => builder.add_node(kind.clone(), token_range, children),
            };
            rebuilt.push(next);
        }
        let changed = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&changed, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&changed, &shells, namespace.clone())
                .collect(&module);
        let changed_arena = SurfaceResolvedArena::lower(&changed, &module).unwrap();
        let before = (changed.clone(), collected.clone(), changed_arena.clone());
        let error =
            crate::symbols::source_algorithm_definition_labels(&changed_arena, collected.env())
                .unwrap_err();
        let upstream = crate::symbols::validated_source_symbol_ast(&changed_arena, collected.env());
        if mutation == 5 {
            assert!(
                upstream.is_ok(),
                "prefix-order mutation must reach the producer"
            );
        }
        match upstream {
            Err(upstream) => assert_eq!(error, upstream),
            Ok(_) => assert_eq!(error, "invalid source algorithm definition labels"),
        }
        assert_eq!((changed, collected, changed_arena), before);
    }
    let root = std::env::temp_dir().join(format!(
        "mizar-algorithm-label-recovery-{}",
        std::process::id()
    ));
    let path = root.join("src/main.miz");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, format!("{text} theorem Broken: 0 = ;")).unwrap();
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImportedSummaries,
        MizarParserSeam,
    )
    .run(
        mizar_frontend::source::SourceUnitRequest {
            snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                "mizar-session-build-snapshot-v1:{}",
                "31".repeat(Hash::BYTE_LEN)
            ))
            .unwrap(),
            input: SourceInput {
                package_id: PackageId::new("pkg"),
                module_path: ModulePath::new("main"),
                normalized_path: normalize_path(&root, &path).unwrap(),
                edition: Edition::new("2025"),
                origin: SourceOriginInput::Disk { path },
            },
        },
        &InMemorySessionIdAllocator::new(),
    )
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert!(!frontend.diagnostics.is_empty());
    let recovered = frontend.ast.as_ref().unwrap();
    assert!(recovered.node_views().any(
        |node| node.is_recovered() || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_))
    ));
    let shells = crate::declarations::DeclarationShellCollector::new(recovered, &module).collect();
    let collected =
        crate::symbols::SignatureProjectionExtractor::new(recovered, &shells, namespace)
            .collect(&module);
    let recovered_arena = SurfaceResolvedArena::lower(recovered, &module).unwrap();
    let before = (frontend.clone(), collected.clone(), recovered_arena.clone());
    let upstream =
        crate::symbols::validated_source_symbol_ast(&recovered_arena, collected.env()).unwrap_err();
    assert_eq!(
        crate::symbols::source_algorithm_definition_labels(&recovered_arena, collected.env())
            .unwrap_err(),
        upstream
    );
    assert_eq!((frontend, collected, recovered_arena), before);
}

#[test]
fn algorithm_definition_labels_leave_collector_profiles_and_citations_unchanged() {
    // §16.5.1: identity alone grants neither a definition-label nor name citation.
    let text = "definition let n be object; terminating algorithm AlgoDef: run(n) -> object do var x := run(n); if x = n do assert n = n; end; return x; end; end; theorem Use: 0 = 0 proof thus 0 = 0 by AlgoDef, run; end;";
    let (ast, module, namespace, env, arena) = parsed_private_theorem_fixture(text);
    let owner = env
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "Use")
        .unwrap();
    let collector = ProofLabelSourceCollector::new(
        &ast,
        &module,
        namespace.clone(),
        owner.contribution(),
        &arena,
    )
    .unwrap();
    let before = [
        collector.collect().unwrap(),
        collector.collect_with_let_conditions().unwrap(),
        collector.collect_with_proof_organization().unwrap(),
        collector.collect_with_theorem_owners(&env).unwrap(),
        collector
            .collect_with_native_proof_organization(&env)
            .unwrap(),
    ];
    let rows = crate::symbols::source_algorithm_definition_labels(&arena, &env).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0.primary_spelling(), "run");
    let after = [
        collector.collect().unwrap(),
        collector.collect_with_let_conditions().unwrap(),
        collector.collect_with_proof_organization().unwrap(),
        collector.collect_with_theorem_owners(&env).unwrap(),
        collector
            .collect_with_native_proof_organization(&env)
            .unwrap(),
    ];
    assert_eq!(before, after);
    for collection in after {
        assert!(
            !collection
                .projections()
                .iter()
                .any(|row| ["AlgoDef", "run"].contains(&row.primary_spelling()))
        );
        assert_eq!(
            collection
                .references()
                .iter()
                .map(|reference| reference.site().spelling())
                .collect::<Vec<_>>(),
            ["AlgoDef", "run"]
        );
        let result = LabelResolver::new(collection.projections()).resolve(
            &module,
            &namespace,
            collection.references(),
        );
        assert!(result.has_unresolved());
        assert_eq!(result.ids().len(), 2);
        assert!(result.ids().iter().all(|id| matches!(
            result.table().get(*id).unwrap().resolution(),
            LabelResolution::Unresolved(_)
        )));
    }
}

const COMPUTATION_SCOPE_SOURCE: &str = "definition let p be expr of boolean; algorithm inspect(p) -> expr of boolean do return p; end; end; theorem Bad: for x being object holds x = x by computation(inspect(x = x));";

#[test]
fn computation_scope_evidence_real_fixture_and_exact_sites() {
    use crate::symbols::{
        source_computation_scope_evidence, validate_source_computation_scope_evidence,
    };
    let text = format!(
        "{COMPUTATION_SCOPE_SOURCE} theorem Other: for x being object holds x = x by computation(inspect(x = x));"
    );
    let (ast, _, _, env, source) = parsed_private_theorem_fixture(&text);
    let before = (ast.clone(), env.clone(), source.clone());
    let records = source_computation_scope_evidence(&ast, &source, &env).unwrap();
    assert_eq!(records.len(), 4);
    assert_eq!(
        records,
        source_computation_scope_evidence(&ast, &source, &env).unwrap()
    );
    validate_source_computation_scope_evidence(&ast, &source, &env, &records).unwrap();
    let first = &records[0];
    let algorithm = env
        .symbols()
        .iter()
        .find(|entry| entry.kind() == crate::env::SymbolKind::Algorithm)
        .unwrap();
    assert_eq!(first.algorithm(), algorithm.symbol());
    assert_eq!(first.source_id(), ast.source_id);
    for (site, expected, start) in [
        (
            first.statement(),
            "theorem Bad: for x being object holds x = x by computation(inspect(x = x));",
            text.find("theorem Bad").unwrap(),
        ),
        (
            first.insertion(),
            "by computation(inspect(x = x))",
            text.find("by computation").unwrap(),
        ),
        (
            first.call(),
            "inspect(x = x)",
            text.find("inspect(x = x)").unwrap(),
        ),
        (
            first.callee(),
            "inspect",
            text.find("inspect(x = x)").unwrap(),
        ),
        (
            first.algorithm_declaration(),
            "algorithm inspect(p) -> expr of boolean do return p; end;",
            text.find("algorithm inspect").unwrap(),
        ),
        (
            first.argument(),
            "x = x",
            text.find("inspect(x = x)").unwrap() + "inspect(".len(),
        ),
        (
            first.formal(),
            "p",
            text.find("inspect(p)").unwrap() + "inspect(".len(),
        ),
        (
            first.formal_declaration(),
            "let p be expr of boolean;",
            text.find("let p").unwrap(),
        ),
        (
            first.formal_type(),
            "expr of boolean",
            text.find("expr of boolean").unwrap(),
        ),
        (
            first.use_site(),
            "x",
            text.find("inspect(x = x)").unwrap() + "inspect(".len(),
        ),
        (
            first.unavailable_declaration(),
            "x",
            text.find("for x").unwrap() + "for ".len(),
        ),
    ] {
        assert_eq!(site.1, range(ast.source_id, start, start + expected.len()));
        assert_eq!(ast.node_view(site.0).unwrap().range(), site.1);
        assert_eq!(&text[site.1.start..site.1.end], expected);
    }
    assert_ne!(records[0].use_site(), records[1].use_site());
    assert_eq!(
        records[0].unavailable_declaration(),
        records[1].unavailable_declaration()
    );
    assert_ne!(
        records[0].unavailable_declaration(),
        records[2].unavailable_declaration()
    );
    assert_eq!(
        records[2].unavailable_declaration(),
        records[3].unavailable_declaration()
    );
    assert_eq!((ast, env, source), before);
}

#[test]
fn computation_scope_evidence_visible_outer_bindings_win() {
    use crate::symbols::source_computation_scope_evidence;
    for text in [
        format!("reserve x for object; {COMPUTATION_SCOPE_SOURCE}"),
        COMPUTATION_SCOPE_SOURCE
            .replace(
                "theorem Bad: for",
                "theorem Bad: thesis proof let x be object; thus for",
            )
            .replace("inspect(x = x));", "inspect(x = x)); end;"),
    ] {
        let (ast, _, _, env, source) = parsed_private_theorem_fixture(&text);
        assert_eq!(
            source_computation_scope_evidence(&ast, &source, &env),
            Ok(Vec::new()),
            "{text}"
        );
    }
}

#[test]
fn computation_scope_evidence_unknown_names_are_not_unavailable() {
    use crate::symbols::source_computation_scope_evidence;
    for (argument, count) in [("y = y", 0), ("x = y", 1), ("y = x", 1)] {
        let text =
            COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", &format!("inspect({argument})"));
        let (ast, _, _, env, source) = parsed_private_theorem_fixture(&text);
        let records = source_computation_scope_evidence(&ast, &source, &env).unwrap();
        assert_eq!(records.len(), count, "{argument}");
        for row in records {
            assert_eq!(&text[row.use_site().1.start..row.use_site().1.end], "x");
        }
    }
    let text = COMPUTATION_SCOPE_SOURCE.replace("for x being object holds ", "");
    let (ast, _, _, env, source) = parsed_private_theorem_fixture(&text);
    assert_eq!(
        source_computation_scope_evidence(&ast, &source, &env),
        Ok(Vec::new())
    );
}

#[test]
fn computation_scope_evidence_requires_real_unary_boolean_formal_and_callee() {
    use crate::symbols::source_computation_scope_evidence;
    let declaration = "definition let p be expr of boolean; algorithm inspect(p) -> expr of boolean do return p; end; end; ";
    for text in [
        COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "absent(x = x)"),
        format!(
            "theorem Earlier: thesis; {}",
            COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "Earlier(x = x)")
        ),
        COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "Ns.inspect(x = x)"),
        COMPUTATION_SCOPE_SOURCE.replace(declaration, ""),
        COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "inspect()"),
        COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "inspect(x = x, x = x)"),
        COMPUTATION_SCOPE_SOURCE.replace("algorithm inspect(p)", "algorithm inspect()"),
        COMPUTATION_SCOPE_SOURCE.replace("algorithm inspect(p)", "algorithm inspect(q)"),
        COMPUTATION_SCOPE_SOURCE.replace("expr of boolean", "object"),
        COMPUTATION_SCOPE_SOURCE.replace("expr of boolean", "expr of object"),
        COMPUTATION_SCOPE_SOURCE.replace("let p be expr of boolean; ", ""),
        COMPUTATION_SCOPE_SOURCE.replace("let p be expr of boolean;", "let q be expr of boolean;"),
        COMPUTATION_SCOPE_SOURCE
            .replace(
                "let p be expr of boolean;",
                "let p be expr of boolean; let q be object;",
            )
            .replace("algorithm inspect(p)", "algorithm inspect(q)"),
        format!("reserve inspect for object; {COMPUTATION_SCOPE_SOURCE}"),
    ] {
        let (ast, _, _, env, source) = parsed_private_theorem_fixture(&text);
        assert!(
            source_computation_scope_evidence(&ast, &source, &env).is_err(),
            "{text}"
        );
    }
    // Duplicate declarations are rejected by Frontend itself. Recollect a
    // coherent duplicate projection from genuine, initially distinct nodes.
    for (text, needle, replacement) in [
        (
            COMPUTATION_SCOPE_SOURCE.replace(
                "let p be expr of boolean;",
                "let p be expr of boolean; let q be expr of boolean;",
            ),
            "let q",
            "p",
        ),
        (
            format!(
                "{} {COMPUTATION_SCOPE_SOURCE}",
                declaration.replace("inspect", "another")
            ),
            "algorithm another",
            "inspect",
        ),
    ] {
        let (ast, module, namespace, _, _) = parsed_private_theorem_fixture(&text);
        let target = text.find(needle).unwrap() + needle.rfind(' ').unwrap() + 1;
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut rebuilt = Vec::new();
        for node in ast.node_views() {
            let children = node
                .children()
                .iter()
                .map(|id| rebuilt[id.index()])
                .collect();
            let id = match node.kind() {
                SurfaceNodeKind::Token(token) => builder.add_token(
                    token.kind,
                    if node.range().start == target {
                        replacement
                    } else {
                        token.text.as_ref()
                    },
                    node.range(),
                ),
                kind => builder.add_node(kind.clone(), node.range(), children),
            };
            rebuilt.push(id);
        }
        let duplicate = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&duplicate, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&duplicate, &shells, namespace)
                .collect(&module);
        let arena = SurfaceResolvedArena::lower(&duplicate, &module).unwrap();
        assert!(source_computation_scope_evidence(&duplicate, &arena, collected.env()).is_err());
    }
}

#[test]
fn computation_scope_evidence_authenticates_originals_and_rejects_stale_replay() {
    use crate::symbols::{
        source_computation_scope_evidence, validate_source_computation_scope_evidence,
    };
    let text = COMPUTATION_SCOPE_SOURCE;
    let (ast, module, namespace, env, source) = parsed_private_theorem_fixture(text);
    let records = source_computation_scope_evidence(&ast, &source, &env).unwrap();
    let foreign = SurfaceResolvedArena::lower(&ast, &module_id("pkg", "foreign")).unwrap();
    let mut foreign_ast = ast.clone();
    foreign_ast.source_id = distinct_source_ids().1;
    let (_, _, _, augmented, _) =
        parsed_private_theorem_fixture(&format!("{text} theorem Added: thesis;"));
    for (original, arena, symbols) in [
        (&foreign_ast, &source, &env),
        (&ast, &foreign, &env),
        (&ast, &source, &augmented),
    ] {
        assert!(source_computation_scope_evidence(original, arena, symbols).is_err());
        assert!(
            validate_source_computation_scope_evidence(original, arena, symbols, &records).is_err()
        );
    }
    for recovered in [false, true] {
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut rebuilt = Vec::new();
        for node in ast.node_views() {
            let children = node
                .children()
                .iter()
                .map(|id| rebuilt[id.index()])
                .collect();
            let id = match node.kind() {
                SurfaceNodeKind::Token(token)
                    if node.range().start == text.find("return p").unwrap() + "return ".len() =>
                {
                    if recovered {
                        builder.add_recovered_token(token.kind, "q", node.range())
                    } else {
                        builder.add_token(token.kind, "q", node.range())
                    }
                }
                SurfaceNodeKind::Token(token) => {
                    builder.add_token(token.kind, token.text.clone(), node.range())
                }
                kind => builder.add_node(kind.clone(), node.range(), children),
            };
            rebuilt.push(id);
        }
        let changed = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
        let shells =
            crate::declarations::DeclarationShellCollector::new(&changed, &module).collect();
        let collected =
            crate::symbols::SignatureProjectionExtractor::new(&changed, &shells, namespace.clone())
                .collect(&module);
        let arena = SurfaceResolvedArena::lower(&changed, &module).unwrap();
        assert!(source_computation_scope_evidence(&changed, &source, &env).is_err());
        assert!(
            validate_source_computation_scope_evidence(&changed, &arena, collected.env(), &records)
                .is_err()
        );
        if !recovered {
            assert_ne!(
                collected.env(),
                &env,
                "coherent original uses its regenerated symbol projection"
            );
            let fresh =
                source_computation_scope_evidence(&changed, &arena, collected.env()).unwrap();
            assert_eq!(fresh.len(), records.len());
            assert_ne!(
                fresh, records,
                "coherent body edit must invalidate old evidence"
            );
            validate_source_computation_scope_evidence(&changed, &arena, collected.env(), &fresh)
                .unwrap();
        } else {
            assert!(source_computation_scope_evidence(&changed, &arena, collected.env()).is_err());
        }
    }
    validate_source_computation_scope_evidence(&ast, &source, &env, &records).unwrap();
    assert!(
        validate_source_computation_scope_evidence(&ast, &source, &env, &records[..1]).is_err()
    );
}

#[test]
fn computation_scope_evidence_refuses_unsupported_shapes_wholly_and_preserves_legacy() {
    use crate::symbols::source_computation_scope_evidence;
    for text in [
        format!(
            "definition func Global: g -> object equals 0; end; {}",
            COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "inspect(g = x)")
        ),
        COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "inspect(not x = x)"),
        COMPUTATION_SCOPE_SOURCE
            .replace("inspect(x = x)", "inspect(for y being object holds y = x)"),
        COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "inspect(f(x) = x)"),
        COMPUTATION_SCOPE_SOURCE.replace("inspect(x = x)", "inspect(x)"),
        COMPUTATION_SCOPE_SOURCE.replace(
            "by computation(inspect(x = x))",
            "by computation(inspect(x = x), inspect(x = x))",
        ),
        format!(
            "{COMPUTATION_SCOPE_SOURCE} theorem Unsupported: for y being object holds y = y by computation(inspect(not y = y));"
        ),
        COMPUTATION_SCOPE_SOURCE
            .replace("theorem Bad: for", "theorem Bad: thesis proof now thus for")
            .replace("inspect(x = x));", "inspect(x = x)); end; end;"),
    ] {
        let (ast, _, _, env, source) = parsed_private_theorem_fixture(&text);
        assert!(
            source_computation_scope_evidence(&ast, &source, &env).is_err(),
            "{text}"
        );
    }
    let imported = format!("import external.library; {COMPUTATION_SCOPE_SOURCE}");
    let (ast, _, _, env, source) =
        parsed_private_theorem_fixture_with_unresolved_imports(&imported, 1);
    assert!(source_computation_scope_evidence(&ast, &source, &env).is_err());
    let (ast, module, _, env, source) = parsed_private_theorem_fixture(COMPUTATION_SCOPE_SOURCE);
    let before = crate::names::SourceVariableScopeResolver::resolve_proof_bindings(
        crate::names::SourceVariableScopeInput::new(&ast, &module, &env),
    );
    assert!(
        before.is_err(),
        "legacy profile still refuses the computation application"
    );
    assert_eq!(
        source_computation_scope_evidence(&ast, &source, &env)
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        before,
        crate::names::SourceVariableScopeResolver::resolve_proof_bindings(
            crate::names::SourceVariableScopeInput::new(&ast, &module, &env)
        )
    );
}

mod variable_label_namespace_positive {
    use super::*;
    use crate::names::{
        SourceVariableBindingKind, SourceVariableScopeInput, SourceVariableScopeResolver,
    };

    #[test]
    fn real_source_keeps_variable_and_label_roles_independent() {
        let cases: &[(&str, &[usize], &str)] = &[
            (
                "theorem T: for A being object holds A = A proof let A be object; assume A: A = A; thus A = A by A; end;",
                &[0, 0, 1, 1, 1, 1],
                "assume A:",
            ),
            (
                "theorem T: for A being object holds A = A implies A = A proof let A be object; assume A: A = A; thus A = A by A; end;",
                &[0, 0, 0, 0, 1, 1, 1, 1],
                "assume A:",
            ),
            (
                "theorem A: 0 = 0; theorem T: for A being object holds A = A proof let A be object; thus A = A by A; end;",
                &[0, 0, 1, 1],
                "theorem A:",
            ),
            (
                "lemma A: 0 = 0; theorem T: for A being object holds A = A proof let A be object; thus A = A by A; end;",
                &[0, 0, 1, 1],
                "lemma A:",
            ),
            (
                "theorem T: for A being object holds A = A proof let A be object; assume A: A = A; now let A be object; thus A = A by A; end; thus A = A by A; end;",
                &[0, 0, 1, 1, 2, 2, 1, 1],
                "assume A:",
            ),
        ];
        for &(text, expected_bindings, label_marker) in cases {
            let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(text);
            let rebuilt = crate::symbols::validated_source_symbol_ast(&native, &symbols).unwrap();
            let variables = SourceVariableScopeResolver::resolve_proof_occurrences(
                SourceVariableScopeInput::new(&ast, &module, &symbols),
            )
            .unwrap();
            let bindings = variables
                .bindings()
                .iter()
                .filter(|binding| binding.spelling() == "A")
                .collect::<Vec<_>>();
            assert_eq!(bindings.len(), expected_bindings.iter().max().unwrap() + 1);
            assert_eq!(bindings[0].kind(), SourceVariableBindingKind::Quantifier);
            assert!(
                bindings[1..]
                    .iter()
                    .all(|binding| binding.kind() == SourceVariableBindingKind::Let)
            );
            let references = variables
                .references()
                .iter()
                .filter(|reference| reference.spelling() == "A")
                .collect::<Vec<_>>();
            assert_eq!(
                references
                    .iter()
                    .map(|reference| reference.binding())
                    .collect::<Vec<_>>(),
                expected_bindings
                    .iter()
                    .map(|&index| bindings[index].id())
                    .collect::<Vec<_>>(),
                "{text}"
            );
            for node in ast.node_views() {
                if let Some(token) = node.as_token().filter(|token| token.text.as_ref() == "A") {
                    assert_eq!(token.kind, SurfaceTokenKind::Identifier);
                }
            }
            let owner = symbols
                .symbols()
                .iter()
                .find(|entry| entry.primary_spelling() == "T")
                .unwrap();
            let collection = ProofLabelSourceCollector::new(
                &rebuilt,
                &module,
                namespace.clone(),
                owner.contribution(),
                &native,
            )
            .unwrap()
            .collect_with_native_proof_organization(&symbols)
            .unwrap();
            let target = collection
                .projections()
                .iter()
                .find(|projection| projection.primary_spelling() == "A")
                .unwrap();
            let label_start = text.find(label_marker).unwrap() + label_marker.find("A:").unwrap();
            let label_node = ast
                .node_views()
                .find(|node| {
                    node.as_token()
                        .is_some_and(|token| token.text.as_ref() == "A")
                        && node.range().start == label_start
                })
                .unwrap();
            assert_eq!(target.declaration_range(), label_node.range());
            let expected_anchor = symbols
                .symbols()
                .iter()
                .find(|entry| entry.primary_spelling() == "A")
                .map_or(SourceAnchor::Range(label_node.range()), |entry| {
                    entry.origin().anchor().clone()
                });
            assert_eq!(target.origin().anchor(), &expected_anchor);
            let resolved = LabelResolver::new(collection.projections()).resolve(
                &module,
                &namespace,
                collection.references(),
            );
            assert!(resolved.diagnostics().is_empty());
            assert_eq!(collection.references().len(), text.matches("by A").count());
            for (index, citation) in collection.references().iter().enumerate() {
                let reference_node = ast
                    .node_views()
                    .find(|node| {
                        node.kind() == &SurfaceNodeKind::Reference
                            && node.range() == citation.site().range()
                    })
                    .unwrap();
                assert_eq!(
                    native.resolved_node_for(reference_node.id()),
                    Some(citation.site().node())
                );
                assert_eq!(
                    citation.origin().anchor(),
                    &SourceAnchor::Range(reference_node.range())
                );
                assert!(
                    !references
                        .iter()
                        .any(
                            |reference| citation.site().range().start <= reference.range().start
                                && reference.range().end <= citation.site().range().end
                        )
                );
                assert_resolved_label(&resolved, index, target.origin_path().as_str());
            }
        }
    }
}

mod variable_label_namespace_negative {
    use super::*;
    use crate::names::{
        SourceVariableScopeError, SourceVariableScopeInput, SourceVariableScopeResolver,
    };

    #[test]
    fn citations_and_terms_do_not_fall_back_to_the_other_namespace() {
        for (text, missing_variable, missing_label) in [
            (
                "theorem T: for A being object holds A = A proof let A be object; thus A = A by A; assume A: A = A; end;",
                false,
                false,
            ),
            (
                "theorem T: for A being object holds A = A proof let A be object; A: A = A by A; thus A = A; end;",
                false,
                false,
            ),
            (
                "theorem T: for A being object holds A = A proof let A be object; thus A = A by A; end;",
                false,
                true,
            ),
            (
                "theorem A: 0 = 0; theorem T: 0 = 0 proof thus A = A by A; end;",
                true,
                false,
            ),
        ] {
            let (ast, module, namespace, symbols, native) = parsed_private_theorem_fixture(text);
            let rebuilt = crate::symbols::validated_source_symbol_ast(&native, &symbols).unwrap();
            let owner = symbols
                .symbols()
                .iter()
                .find(|entry| entry.primary_spelling() == "T")
                .unwrap();
            let collection = ProofLabelSourceCollector::new(
                &rebuilt,
                &module,
                namespace.clone(),
                owner.contribution(),
                &native,
            )
            .unwrap()
            .collect_with_native_proof_organization(&symbols)
            .unwrap();
            assert_eq!(collection.references().len(), 1, "{text}");
            let citation = &collection.references()[0];
            assert_eq!(citation.site().spelling(), "A");
            assert_eq!(
                collection
                    .projections()
                    .iter()
                    .filter(|projection| projection.primary_spelling() == "A")
                    .count(),
                usize::from(!missing_label),
                "{text}"
            );
            let labels = LabelResolver::new(collection.projections()).resolve(
                &module,
                &namespace,
                collection.references(),
            );
            assert!(labels.diagnostics().is_empty(), "{text}");
            let variables = SourceVariableScopeResolver::resolve_proof_occurrences(
                SourceVariableScopeInput::new(&ast, &module, &symbols),
            );
            if missing_variable {
                assert_eq!(
                    variables,
                    Err(SourceVariableScopeError::UnresolvedReference)
                );
                let target = collection
                    .projections()
                    .iter()
                    .find(|projection| projection.primary_spelling() == "A")
                    .unwrap();
                assert_resolved_label(&labels, 0, target.origin_path().as_str());
            } else {
                let variables = variables.unwrap();
                assert!(!variables.references().is_empty());
                assert!(variables.references().iter().all(|reference| {
                    reference.spelling() == "A"
                        && !(citation.site().range().start <= reference.range().start
                            && reference.range().end <= citation.site().range().end)
                }));
                assert_unresolved_label(&labels, 0, citation.expectation(), "A");
            }
        }
    }
}
