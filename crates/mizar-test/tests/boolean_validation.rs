use mizar_checker::typed_ast::{TypedArena, TypedNode, TypedNodeId};
use mizar_frontend::{
    lexical_env::{
        FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
        ResolvedImports,
    },
    orchestration::Frontend,
    parsing::MizarParserSeam,
    source::{FrontendSourceLoader, SourceUnitRequest},
};
use mizar_resolve::{
    declarations::DeclarationShellCollector,
    env::{NamespacePath, SymbolEnv},
    resolved_ast::SurfaceResolvedArena,
    symbols::SignatureProjectionExtractor,
};
use mizar_session::{
    BuildSnapshotId, DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath,
    SourceInput, SourceOriginInput, normalize_path,
};
use std::path::{Path, PathBuf};

struct NoImports;
impl LexicalSummaryProvider for NoImports {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        let text = std::fs::read_to_string(
            root().join("tests/fixtures/x-base2026/foundation/src/boolean.miz"),
        )
        .unwrap();
        let module = mizar_lexer::ModuleId::new("base.boolean");
        let local = mizar_lexer::collect_local_lexical_declarations(
            &mizar_lexer::scan_raw(&text).unwrap(),
            module.clone(),
        );
        let summary = mizar_lexer::ModuleLexicalSummary::from_exported_symbols(
            module.clone(),
            local
                .user_symbols
                .into_iter()
                .map(|s| mizar_lexer::ExportedSymbolShape {
                    spelling: s.spelling,
                    symbol_id: s.symbol_id,
                    source_module: s.source_module,
                    export_rank: s.export_rank,
                    kind: s.kind,
                    arity: s.arity,
                    operator: s.operator,
                })
                .collect(),
        )
        .unwrap();
        Ok(ResolvedImports {
            imports: request
                .import_stubs
                .iter()
                .enumerate()
                .map(
                    |(stub_ordinal, s)| mizar_frontend::lexical_env::ResolvedImportEntry {
                        stub_ordinal,
                        stub_span: s.span,
                        import: mizar_lexer::ResolvedImport {
                            module_id: module.clone(),
                        },
                    },
                )
                .collect(),
            summaries: vec![summary],
            diagnostics: vec![],
        })
    }
}
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
fn inputs(
    relative: &str,
    package: &str,
    module: &str,
    base_dependency: Option<&Path>,
) -> Result<
    (SurfaceResolvedArena, TypedArena, SymbolEnv),
    Vec<mizar_frontend::orchestration::FrontendDiagnostic>,
> {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static IDS: std::sync::OnceLock<InMemorySessionIdAllocator> = std::sync::OnceLock::new();
    let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let module = module.replace('-', "_");
    let original = root().join(relative);
    let (root, package_id) = if package == "base" {
        let workspace = root().join("tests/fixtures/x-base2026");
        let packages = mizar_build::planner::read_cargo_workspace(
            &mizar_session::WorkspaceRoot::new(workspace.to_str().unwrap()),
            &"0.1.0".parse().unwrap(),
        )
        .unwrap();
        let (key, package) = packages.first_key_value().unwrap();
        assert_eq!(key.name, "base");
        (package.root.clone(), package.package_id.clone())
    } else {
        let temporary = std::env::temp_dir().join(format!(
            "mizar-boolean-{}-{serial}-{module}",
            std::process::id()
        ));
        std::fs::create_dir_all(temporary.join("src")).unwrap();
        std::fs::write(temporary.join("src/lib.rs"), "").unwrap();
        let name = if module == "boolean" {
            "base"
        } else {
            "bool_client"
        };
        let dependency = if name == "base" {
            String::new()
        } else {
            let original_base = root().join("tests/fixtures/x-base2026/foundation");
            format!(
                r#"
[dependencies]
base = {{ path = {:?} }}
"#,
                base_dependency.unwrap_or(&original_base).to_str().unwrap()
            )
        };
        std::fs::write(
            temporary.join("Cargo.toml"),
            format!(
                r#"[workspace]
[package]
name = {name:?}
version = "0.1.0"
edition = "2024"
[package.metadata.mizar]
edition = "2026"
toolchain = "=0.1.0"
{dependency}"#
            ),
        )
        .unwrap();
        // The actual source file must exist before package.files is derived.
        std::fs::copy(&original, temporary.join(format!("src/{module}.miz"))).unwrap();
        let output = std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(&temporary)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let packages = mizar_build::planner::read_cargo_workspace(
            &mizar_session::WorkspaceRoot::new(temporary.to_str().unwrap()),
            &"0.1.0".parse().unwrap(),
        )
        .unwrap();
        let selected = packages.values().find(|p| p.workspace_member).unwrap();
        (temporary, selected.package_id.clone())
    };
    std::fs::create_dir_all(root.join("src")).unwrap();
    let path = root.join(format!("src/{module}.miz"));
    if original != path {
        std::fs::copy(original, &path).unwrap();
    }
    let frontend = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        NoImports,
        MizarParserSeam,
    );
    let output = frontend
        .run(
            SourceUnitRequest {
                snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                    "mizar-session-build-snapshot-v1:{}",
                    "ab".repeat(32)
                ))
                .unwrap(),
                input: SourceInput {
                    package_id,
                    module_path: ModulePath::new(&module),
                    normalized_path: normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Disk { path },
                },
            },
            IDS.get_or_init(InMemorySessionIdAllocator::new),
        )
        .unwrap();
    let (output, witness) = frontend
        .run_loaded_with_comment_metadata(
            output.source.clone(),
            &std::fs::read_to_string(&output.source.file_path).unwrap(),
        )
        .unwrap();
    if !output.diagnostics.is_empty() {
        return Err(output.diagnostics);
    }
    let source = SurfaceResolvedArena::lower_edition_bound_frontend(
        &output,
        Some(&output.source),
        witness.as_ref(),
    )
    .unwrap();
    let ast = output.ast.as_ref().unwrap();
    let shells = DeclarationShellCollector::new(ast, source.module()).collect();
    let collected = SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new(&module))
        .collect(source.module());
    assert!(
        collected.diagnostics().is_empty(),
        "{:?}",
        collected.diagnostics()
    );
    let typed = project(&source);
    Ok((source, typed, collected.into_env()))
}

fn project(source: &SurfaceResolvedArena) -> TypedArena {
    TypedArena::try_new(
        Some(TypedNodeId::new(source.arena().root().index())),
        source
            .arena()
            .iter()
            .map(|(id, n)| {
                TypedNode::new(format!("{:?}", n.kind()), n.origin().anchor().clone())
                    .with_resolved_node(id)
                    .with_children(
                        n.children()
                            .iter()
                            .map(|id| TypedNodeId::new(id.index()))
                            .collect(),
                    )
            })
            .collect(),
    )
    .unwrap()
}
#[test]
fn genuine_identity_and_library_setup() {
    let (source, typed, symbols) = inputs(
        "tests/fixtures/a-bool/identity.miz",
        "bool-client",
        "identity",
        None,
    )
    .unwrap();
    assert_eq!(source.arena().len(), typed.len());
    assert!(
        mizar_checker::type_checker::check_source_algorithm_types(&source, &typed, &symbols)
            .is_err()
    );
    let (library, typed, symbols) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    assert_eq!(library.arena().len(), typed.len());
    assert!(
        symbols
            .symbols()
            .iter()
            .any(|s| s.primary_spelling() == "Boolean")
    );
}

#[test]
fn boolean_source_matrix() {
    let (_, _, library) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let mode = library
        .symbols()
        .iter()
        .find(|s| s.primary_spelling() == "Boolean")
        .unwrap()
        .symbol();
    for name in [
        "identity",
        "renamed",
        "branch",
        "wrong-literal",
        "bare",
        "void",
        "fallthrough",
        "pick",
        "branch-gap",
        "unsupported-numeral",
    ] {
        let input = inputs(
            &format!("tests/fixtures/a-bool/{name}.miz"),
            "bool-client",
            name,
            None,
        );
        let (source, typed, symbols) = if matches!(name, "bare" | "void") {
            let diagnostics = input.unwrap_err();
            assert_eq!(diagnostics.len(), 1, "{name}: {diagnostics:?}");
            assert_eq!(
                diagnostics[0].message.as_ref(),
                if name == "bare" {
                    "expected algorithm return value"
                } else {
                    "expected `->` and algorithm return type"
                }
            );
            eprintln!("AC1 {name}: first stop=frontend; {diagnostics:?}");
            // Preserve the independent Checker rejection on explicit synthetic input.
            // Start with a valid source shape; remove only the forbidden components.
            let (valid, _, symbols) = inputs(
                "tests/fixtures/a-bool/identity.miz",
                "bool-client",
                "identity",
                None,
            )
            .unwrap();
            use mizar_syntax::{SurfaceAstBuilder, SurfaceNodeKind as K};
            let mut builder = SurfaceAstBuilder::new(valid.source_id());
            let mut mapped = Vec::new();
            for (_, node) in valid.arena().iter() {
                let mizar_session::SourceAnchor::Range(range) = node.origin().anchor() else {
                    panic!("source range")
                };
                let children = node
                    .children()
                    .iter()
                    .filter(|id| {
                        let kind = valid.arena().node(**id).unwrap().kind();
                        !(name == "bare"
                            && node.kind() == &K::ReturnStatement
                            && !matches!(kind, K::Token(_))
                            || name == "void"
                                && node.kind() == &K::AlgorithmDefinition
                                && (matches!(kind, K::TypeExpression | K::AlgorithmEnsuresClause)
                                    || matches!(kind, K::Token(t) if t.text.as_ref() == "->")))
                    })
                    .map(|id| mapped[id.index()])
                    .collect();
                mapped.push(match node.kind() {
                    K::Token(token) => builder.add_token(token.kind, token.text.clone(), *range),
                    kind => builder.add_node(kind.clone(), *range, children),
                });
            }
            let ast = builder.finish(Some(mapped[valid.arena().root().index()]), None);
            let source = SurfaceResolvedArena::lower(&ast, valid.module()).unwrap();
            let typed = project(&source);
            (source, typed, symbols)
        } else {
            input.unwrap()
        };
        let checked = mizar_checker::type_checker::check_source_boolean_algorithm_types(
            &source, &typed, &symbols, &library, mode,
        );
        assert_eq!(
            checked.is_ok(),
            matches!(name, "identity" | "renamed" | "branch" | "wrong-literal"),
            "{name}: {checked:?}"
        );
    }
}

#[test]
fn foundation_and_algorithm_validation() {
    use mizar_core::{control_flow::build_control_flow_ir, elaborator::lower_source_algorithms};
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
    let (source, typed, symbols) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation =
        check_source_boolean_foundation(&source, &typed, &symbols, source.module(), member)
            .unwrap();
    for name in ["identity", "renamed", "branch", "wrong-literal"] {
        let (source, typed, symbols) = inputs(
            &format!("tests/fixtures/a-bool/{name}.miz"),
            "bool-client",
            name,
            None,
        )
        .unwrap();
        let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
            &source,
            &typed,
            &symbols,
            foundation.symbols(),
            foundation.mode(),
        )
        .unwrap();
        let core = lower_source_algorithms(&check).unwrap();
        let flow = build_control_flow_ir(&core);
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "ab".repeat(32)
        ))
        .unwrap();
        let result = check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &core,
            &flow,
            snapshot,
        );
        if name == "wrong-literal" {
            assert!(result.unwrap_err().contains("e2"));
        } else {
            let result = result.unwrap();
            assert_eq!(result.results(), [Some(0), Some(1)]);
            assert!(result.matches(&source, &core, &flow, snapshot, result.vcs()));
            let replay = check_source_boolean_algorithm(
                &source,
                &typed,
                &symbols,
                &foundation,
                &core,
                &flow,
                snapshot,
            )
            .unwrap();
            assert_eq!(result.vcs(), replay.vcs());
            assert_eq!(result.vcs().debug_text(), replay.vcs().debug_text());
            use mizar_vc::vc_ir::{
                ContextEntryKind, QuantifierKind, SeedVcMapping, VcFormulaRef,
                VcGeneratedFormulaShape as Shape, VcKind, VcSet, VcSetParts, VcStatus,
            };
            let requests = result.vcs();
            let (algorithm, row) = core.algorithms().iter().next().unwrap();
            let parameter = &row.params[0];
            let declared = row.result.as_ref().unwrap();
            let input_guard = parameter.ty_guard.unwrap();
            let result_guard = declared.ty_guard.unwrap();
            let flow_id = *flow.flow_map.get(&algorithm).unwrap();
            let shape = |formula| match formula {
                VcFormulaRef::Generated(id) => &requests.generated_formula(id).unwrap().shape,
                _ => panic!("generated request"),
            };
            for vc in requests.vcs() {
                assert_eq!(vc.status, VcStatus::Open);
                assert!(requests.canonical_vc_fingerprint(vc.id).is_none());
                assert_eq!(
                    vc.local_context.entries()[0].formula,
                    Some(VcFormulaRef::Core(input_guard))
                );
                if vc.kind == VcKind::AlgorithmPostcondition {
                    let Shape::Quantified {
                        kind: QuantifierKind::Forall,
                        binders,
                        body,
                    } = shape(vc.goal)
                    else {
                        panic!("E2 quantifies every actual result")
                    };
                    assert_eq!(binders.len(), 1);
                    assert!(
                        matches!(vc.local_context.entries()[binders[0].index()].kind,ContextEntryKind::BinderDeclaration {var,..} if var==declared.var)
                    );
                    let Shape::Implies {
                        premise,
                        conclusion,
                    } = shape(*body)
                    else {
                        panic!("normal-return conditional")
                    };
                    assert!(
                        matches!(shape(*premise),Shape::AlgorithmReturns {algorithm:a,flow:f,input,result,..} if *a==algorithm && *f==flow_id && input.var==parameter.var && result.var==declared.var)
                    );
                    assert_eq!(
                        shape(*conclusion),
                        &Shape::And(vec![
                            VcFormulaRef::Core(result_guard),
                            VcFormulaRef::Core(row.contracts.ensures[0])
                        ])
                    );
                }
            }
            let totals = requests
                .vcs()
                .iter()
                .filter(|vc| vc.kind == VcKind::AlgorithmE4NormalReturn)
                .collect::<Vec<_>>();
            let [total] = totals.as_slice() else {
                panic!("one full E4 request")
            };
            assert!(
                matches!(shape(total.goal),Shape::BooleanTotalReturn {algorithm:a,flow:f,input,input_guard:g,result_guard:r} if *a==algorithm && *f==flow_id && input.var==parameter.var && *g==input_guard && *r==result_guard)
            );
            let handoff = mizar_core::control_flow::build_obligation_seed_handoff(&core, &flow);
            let termination = handoff.entries.get(total.seed.handoff).unwrap();
            assert_eq!(
                termination.seed.kind,
                mizar_core::core_ir::ObligationSeedKind::AlgorithmTermination
            );
            assert_eq!(total.source.primary, termination.seed.source);
            assert!(
                matches!(requests.seed_accounting_for(total.seed.handoff).unwrap().mapping,SeedVcMapping::One {vc} if vc==total.id)
            );
            let generic = mizar_vc::discharge::try_discharge(mizar_vc::discharge::DischargeInput {
                vc_set: requests,
                policy: &mizar_vc::discharge::DischargePolicy::default(),
            })
            .unwrap();
            assert!(generic.evidence_records().is_empty());
            assert!(!matches!(
                generic.vc_set().vc(total.id).unwrap().status,
                VcStatus::Discharged { .. }
            ));
            for edit in 0..3 {
                let mut vcs = requests.vcs().to_vec();
                let mut generated = requests.generated_formulas().to_vec();
                match edit {
                    0 => vcs[0].goal = VcFormulaRef::Core(input_guard),
                    1 => {
                        let VcFormulaRef::Generated(id) = total.goal else {
                            unreachable!()
                        };
                        let Shape::BooleanTotalReturn {
                            result_guard: guard,
                            ..
                        } = &mut generated[id.index()].shape
                        else {
                            unreachable!()
                        };
                        *guard = input_guard;
                    }
                    2 => {
                        let mut entries = vcs[0].local_context.entries().to_vec();
                        entries[0].formula = Some(VcFormulaRef::Core(result_guard));
                        vcs[0].local_context = mizar_vc::vc_ir::LocalContext::try_new(
                            entries,
                            vcs[0].local_context.policy_inputs().to_vec(),
                        )
                        .unwrap();
                    }
                    _ => unreachable!(),
                }
                let tampered = VcSet::try_new(VcSetParts {
                    schema_version: requests.schema_version().clone(),
                    snapshot: requests.snapshot(),
                    source: requests.source(),
                    module: requests.module().clone(),
                    generated_formulas: generated,
                    vcs,
                    seed_accounting: requests.seed_accounting().to_vec(),
                })
                .unwrap();
                assert!(
                    !result.matches(&source, &core, &flow, snapshot, &tampered),
                    "request mutation {edit}"
                );
            }
        }
    }
}

#[test]
fn foundation_refuses_foreign_source_and_typed_projection() {
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::check_source_boolean_foundation;
    let (source, typed, symbols) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    assert!(
        check_source_boolean_foundation(&source, &typed, &symbols, source.module(), member).is_ok()
    );
    let (foreign, foreign_typed, foreign_symbols) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "foreign-base",
        "boolean",
        None,
    )
    .unwrap();
    assert!(
        check_source_boolean_foundation(
            &foreign,
            &foreign_typed,
            &foreign_symbols,
            source.module(),
            member
        )
        .is_err()
    );
    assert!(
        check_source_boolean_foundation(&source, &foreign_typed, &symbols, source.module(), member)
            .is_err()
    );
    assert!(
        check_source_boolean_foundation(&source, &typed, &foreign_symbols, source.module(), member)
            .is_err()
    );
    let mut nodes = typed.iter().map(|(_, n)| n.clone()).collect::<Vec<_>>();
    nodes[0].kind = "Token(SurfaceToken { kind: ReservedWord, text: \"object\" })".into();
    let altered = TypedArena::try_new(typed.root(), nodes).unwrap();
    assert!(
        check_source_boolean_foundation(&source, &altered, &symbols, source.module(), member)
            .is_err()
    );
    let object = TgDeclarationIdentity::from_builtin("2026", digest, "core", "object").unwrap();
    assert!(
        check_source_boolean_foundation(&source, &typed, &symbols, source.module(), object)
            .is_err()
    );
}

#[test]
fn algorithm_refuses_foreign_and_stale_associations() {
    use mizar_core::{control_flow::build_control_flow_ir, elaborator::lower_source_algorithms};
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
    let (library, lib_typed, lib_symbols) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation = check_source_boolean_foundation(
        &library,
        &lib_typed,
        &lib_symbols,
        library.module(),
        member,
    )
    .unwrap();
    let (source, typed, symbols) = inputs(
        "tests/fixtures/a-bool/identity.miz",
        "bool-client",
        "identity",
        None,
    )
    .unwrap();
    let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
        &source,
        &typed,
        &symbols,
        foundation.symbols(),
        foundation.mode(),
    )
    .unwrap();
    let core = lower_source_algorithms(&check).unwrap();
    let flow = build_control_flow_ir(&core);
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "ab".repeat(32)
    ))
    .unwrap();
    let verified = check_source_boolean_algorithm(
        &source,
        &typed,
        &symbols,
        &foundation,
        &core,
        &flow,
        snapshot,
    )
    .unwrap();
    let other_snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "ac".repeat(32)
    ))
    .unwrap();
    assert!(!verified.matches(&source, &core, &flow, other_snapshot, verified.vcs()));
    let (foreign, foreign_typed, foreign_symbols) = inputs(
        "tests/fixtures/a-bool/renamed.miz",
        "bool-client",
        "renamed",
        None,
    )
    .unwrap();
    assert!(!verified.matches(&foreign, &core, &flow, snapshot, verified.vcs()));
    for (s, t, e) in [
        (&foreign, &typed, &symbols),
        (&source, &foreign_typed, &symbols),
        (&source, &typed, &foreign_symbols),
    ] {
        assert!(
            check_source_boolean_algorithm(s, t, e, &foundation, &core, &flow, snapshot).is_err()
        );
    }
    let other = mizar_checker::type_checker::check_source_boolean_algorithm_types(
        &foreign,
        &foreign_typed,
        &foreign_symbols,
        foundation.symbols(),
        foundation.mode(),
    )
    .unwrap();
    let other_core = lower_source_algorithms(&other).unwrap();
    let other_flow = build_control_flow_ir(&other_core);
    assert!(
        check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &other_core,
            &flow,
            snapshot
        )
        .is_err()
    );
    assert!(
        check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &core,
            &other_flow,
            snapshot
        )
        .is_err()
    );
    assert!(!verified.matches(&source, &other_core, &flow, snapshot, verified.vcs()));
    assert!(!verified.matches(&source, &core, &other_flow, snapshot, verified.vcs()));
    // A changed backing file is refused at intake while the original fixture stays intact.
    let path = &source.source_context().unwrap().file_path;
    let original = std::fs::read(path).unwrap();
    std::fs::write(path, "definition end;\n").unwrap();
    assert!(
        check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &core,
            &flow,
            snapshot
        )
        .is_err()
    );
    std::fs::write(path, original).unwrap();
}

#[test]
fn foundation_refuses_changed_body_guards_citation_and_order() {
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::check_source_boolean_foundation;
    let (genuine, _, _) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let original = std::fs::read_to_string(
        root().join("tests/fixtures/x-base2026/foundation/src/boolean.miz"),
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let blocks = original.split("\n\n").collect::<Vec<_>>();
    for (index, text) in [
        original.replace("x = 0 or x = 1", "x = 0 or x = 0"),
        original.replace("x = 0 or x = 1", "x = 1 or x = 0"),
        original.replace("let x be object", "let x be set"),
        original.replace("by TruthValueDef", "by BooleanDef"),
        original.replace("Boolean is truth_value object", "Boolean is object"),
        original.replace("x = 0 or x = 1", "x is truth_value"),
        format!("{}\n\n{}\n\n{}", blocks[1], blocks[0], blocks[2]),
    ]
    .into_iter()
    .enumerate()
    {
        let path = std::env::temp_dir().join(format!(
            "mizar-boolean-mutation-{}-{index}.miz",
            std::process::id()
        ));
        std::fs::write(&path, text).unwrap();
        let setup = inputs(
            path.to_str().unwrap(),
            genuine.module().package().as_str(),
            "boolean",
            None,
        );
        if index >= 5 {
            assert!(
                setup.is_err(),
                "circular or reordered declaration must be refused by the frontend"
            );
            std::fs::remove_file(path).unwrap();
            continue;
        }
        let (source, typed, symbols) = setup.unwrap();
        assert!(
            check_source_boolean_foundation(&source, &typed, &symbols, source.module(), member)
                .is_err(),
            "mutation {index}"
        );
        std::fs::remove_file(path).unwrap();
    }
}

fn core_parts(core: &mizar_core::core_ir::CoreIr) -> mizar_core::core_ir::CoreIrParts {
    mizar_core::core_ir::CoreIrParts {
        source_id: core.source_id(),
        module_id: core.module_id().clone(),
        items: core.items().clone(),
        terms: core.terms().clone(),
        formulas: core.formulas().clone(),
        definitions: core.definitions().clone(),
        proofs: core.proofs().clone(),
        proof_nodes: core.proof_nodes().clone(),
        algorithms: core.algorithms().clone(),
        algorithm_statements: core.algorithm_statements().clone(),
        generated: core.generated().clone(),
        obligation_seeds: core.obligation_seeds().clone(),
        source_map: core.source_map().clone(),
        diagnostics: core.diagnostics().clone(),
    }
}

#[test]
fn kernel_rejects_changed_guards_returns_and_cfg() {
    use mizar_core::{
        control_flow::{ControlFlowTerminator, build_control_flow_ir},
        core_ir::*,
        elaborator::lower_source_algorithms,
    };
    use mizar_resolve::resolved_ast::builtin_tg_interface;
    let (_, _, library) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let mode = library
        .symbols()
        .iter()
        .find(|s| s.primary_spelling() == "Boolean")
        .unwrap()
        .symbol();
    let (_, digest) = builtin_tg_interface().unwrap();
    let ordinals = mizar_kernel::checker::check_tg_finite_ordinals(digest).unwrap();
    assert_eq!(ordinals.interface_digest(), digest);
    let mode_predicate = format!("mode:{mode:?}");
    for name in ["identity", "branch"] {
        let (source, typed, symbols) = inputs(
            &format!("tests/fixtures/a-bool/{name}.miz"),
            "bool-client",
            name,
            None,
        )
        .unwrap();
        let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
            &source, &typed, &symbols, &library, mode,
        )
        .unwrap();
        let core = lower_source_algorithms(&check).unwrap();
        let flow = build_control_flow_ir(&core);
        assert_eq!(
            mizar_kernel::checker::check_boolean_algorithm(
                &core,
                &flow,
                &mode_predicate,
                &ordinals
            ),
            Some([0, 1])
        );
        assert!(
            mizar_kernel::checker::check_boolean_algorithm(
                &core,
                &flow,
                &format!("{mode_predicate}:foreign"),
                &ordinals
            )
            .is_none()
        );
        let (id, algorithm) = core.algorithms().iter().next().unwrap();
        for edit in 0..7 {
            let mut parts = core_parts(&core);
            let row = parts.algorithms.get_mut(id).unwrap();
            match edit {
                0 => row.params[0].ty_guard = None,
                1 => row.result.as_mut().unwrap().ty_guard = None,
                2 => {
                    parts
                        .formulas
                        .get_mut(row.params[0].ty_guard.unwrap())
                        .unwrap()
                        .kind = CoreFormulaKind::True
                }
                3 => row.contracts.requires.push(row.params[0].ty_guard.unwrap()),
                4 => {
                    let returned = core
                        .algorithm_statements()
                        .iter()
                        .find(|(_, s)| matches!(s.kind, CoreAlgorithmStmtKind::Return(_)))
                        .unwrap()
                        .0;
                    parts.algorithm_statements.get_mut(returned).unwrap().kind =
                        CoreAlgorithmStmtKind::Return(None);
                }
                5 => row.declared_terminating = false,
                6 => {
                    if let CoreAlgorithmStmtKind::If { else_body, .. } = &mut parts
                        .algorithm_statements
                        .get_mut(algorithm.statements[0])
                        .unwrap()
                        .kind
                    {
                        else_body.clear();
                    } else {
                        row.statements.clear();
                    }
                }
                _ => unreachable!(),
            }
            let changed = CoreIr::try_new(parts).unwrap();
            let changed_flow = build_control_flow_ir(&changed);
            assert!(
                mizar_kernel::checker::check_boolean_algorithm(
                    &changed,
                    &changed_flow,
                    &mode_predicate,
                    &ordinals
                )
                .is_none(),
                "{name} edit {edit}"
            );
        }
        let mut altered_flow = flow.clone();
        let (_, row) = altered_flow.flows.iter().next().unwrap();
        let entry = row.entry;
        let flow_id = *altered_flow.flow_map.get(&id).unwrap();
        altered_flow
            .flows
            .get_mut(flow_id)
            .unwrap()
            .blocks
            .get_mut(entry)
            .unwrap()
            .terminator = ControlFlowTerminator::Fail;
        assert!(
            mizar_kernel::checker::check_boolean_algorithm(
                &core,
                &altered_flow,
                &mode_predicate,
                &ordinals
            )
            .is_none()
        );
    }
}

#[test]
fn stale_foundation_and_same_spelling_foreign_mode_refuse() {
    use mizar_core::{control_flow::build_control_flow_ir, elaborator::lower_source_algorithms};
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
    let (genuine, _, _) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (copied, lib_typed, library) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        genuine.module().package().as_str(),
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation =
        check_source_boolean_foundation(&copied, &lib_typed, &library, copied.module(), member)
            .unwrap();
    let (source, typed, symbols) = inputs(
        "tests/fixtures/a-bool/identity.miz",
        "bool-client",
        "identity",
        Some(
            copied
                .source_context()
                .unwrap()
                .file_path
                .parent()
                .unwrap()
                .parent()
                .unwrap(),
        ),
    )
    .unwrap();
    let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
        &source,
        &typed,
        &symbols,
        foundation.symbols(),
        foundation.mode(),
    )
    .unwrap();
    let core = lower_source_algorithms(&check).unwrap();
    let flow = build_control_flow_ir(&core);
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "ab".repeat(32)
    ))
    .unwrap();
    let verified = check_source_boolean_algorithm(
        &source,
        &typed,
        &symbols,
        &foundation,
        &core,
        &flow,
        snapshot,
    )
    .unwrap();
    let (foreign_source, foreign_typed, foreign) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "foreign-base",
        "boolean",
        None,
    )
    .unwrap();
    let foreign_foundation = check_source_boolean_foundation(
        &foreign_source,
        &foreign_typed,
        &foreign,
        foreign_source.module(),
        member,
    )
    .unwrap();
    assert_ne!(copied.module(), foreign_source.module());
    let foreign_mode = foreign
        .symbols()
        .iter()
        .find(|s| s.primary_spelling() == "Boolean")
        .unwrap()
        .symbol();
    let provisional = mizar_checker::type_checker::check_source_boolean_algorithm_types(
        &source,
        &typed,
        &symbols,
        &foreign,
        foreign_mode,
    )
    .unwrap();
    let foreign_core = lower_source_algorithms(&provisional).unwrap();
    // Even a complete independently authenticated base cannot replace the
    // different base package selected by this client's actual locked dependency.
    assert!(
        check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foreign_foundation,
            &foreign_core,
            &build_control_flow_ir(&foreign_core),
            snapshot
        )
        .is_err()
    );
    assert!(
        check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &foreign_core,
            &build_control_flow_ir(&foreign_core),
            snapshot
        )
        .is_err()
    );
    // A structurally valid request from a different source cannot reuse the seal.
    let (other, other_typed, other_symbols) = inputs(
        "tests/fixtures/a-bool/renamed.miz",
        "bool-client",
        "renamed",
        Some(
            copied
                .source_context()
                .unwrap()
                .file_path
                .parent()
                .unwrap()
                .parent()
                .unwrap(),
        ),
    )
    .unwrap();
    let other_check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
        &other,
        &other_typed,
        &other_symbols,
        foundation.symbols(),
        foundation.mode(),
    )
    .unwrap();
    let other_core = lower_source_algorithms(&other_check).unwrap();
    let other_flow = build_control_flow_ir(&other_core);
    let other_verified = check_source_boolean_algorithm(
        &other,
        &other_typed,
        &other_symbols,
        &foundation,
        &other_core,
        &other_flow,
        snapshot,
    )
    .unwrap();
    assert!(!verified.matches(&source, &core, &flow, snapshot, other_verified.vcs()));
    let path = &copied.source_context().unwrap().file_path;
    std::fs::write(path, "definition end;\n").unwrap();
    assert!(
        check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &core,
            &flow,
            snapshot
        )
        .is_err()
    );
}

#[test]
fn compiled_boolean_exports_and_validated_runs() {
    use mizar_build::cancel::CancellationSignal;
    use mizar_driver::runtime::{BooleanRuntime, ExecutionError::InvalidArtifact};
    use mizar_proof::policy::VerifierPolicy;
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
    use std::{fs, process::Command};

    let (base, typed, env) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation =
        check_source_boolean_foundation(&base, &typed, &env, base.module(), member).unwrap();
    let policy = VerifierPolicy::development();
    let cancel = CancellationSignal::default();
    let mut previous: Option<BooleanRuntime> = None;
    for (module, name) in [
        ("labeled", "identity_bool"),
        ("identity", "boolean_identity"),
        ("renamed", "renamed_identity"),
        ("branch", "boolean_branch"),
    ] {
        let (source, typed, symbols) = inputs(
            &format!("tests/fixtures/a-bool/{module}.miz"),
            "bool-client",
            module,
            None,
        )
        .unwrap();
        let unit = source.source_context().unwrap();
        let package = unit.file_path.parent().unwrap().parent().unwrap();
        let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
            &source,
            &typed,
            &symbols,
            foundation.symbols(),
            foundation.mode(),
        )
        .unwrap();
        let core = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
        let cfg = mizar_core::control_flow::build_control_flow_ir(&core);
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "ab".repeat(32)
        ))
        .unwrap();
        let checked = check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &core,
            &cfg,
            snapshot,
        )
        .unwrap();
        // Neither package build.rs nor local Cargo configuration may enter staging.
        fs::write(
            package.join("build.rs"),
            r#"fn main(){std::fs::write("ran", "bad").unwrap(); panic!()}"#,
        )
        .unwrap();
        fs::create_dir_all(package.join(".cargo")).unwrap();
        fs::write(
            package.join(".cargo/config.toml"),
            "[build]\nrustc-wrapper = 'forbidden-wrapper'\n",
        )
        .unwrap();
        let runtime = BooleanRuntime::stage(&checked, &policy, package, &cancel).unwrap();
        assert!(!package.join("ran").exists());
        let (rust, map) = runtime.export();
        assert!(!rust.contains("IdentityBool"));
        let lines = rust.lines().collect::<Vec<_>>();
        let mapped = map
            .iter()
            .map(|(line, bytes)| (lines[*line - 1].trim(), &unit.source_text[bytes.clone()]))
            .collect::<Vec<_>>();
        assert!(mapped[0].0.contains(&format!("fn r#{name}(")) && mapped[0].1.contains(name));
        if module == "branch" {
            let copy =
                BooleanRuntime::stage(&checked, &policy, &package.join("src"), &cancel).unwrap();
            assert_eq!(runtime.export(), copy.export());
            fs::remove_file(copy.path()).unwrap();
            assert!(
                mapped
                    .iter()
                    .any(|(r, m)| r.contains("if *input == false") && m.contains("if a = false"))
            );
            for statement in ["return false;", "return true;"] {
                assert!(
                    mapped
                        .iter()
                        .any(|(r, m)| *r == statement && *m == statement),
                    "{mapped:?}"
                );
            }
        } else {
            assert!(
                mapped
                    .iter()
                    .any(|(r, m)| *r == "return *input;" && m.starts_with("return "))
            );
        }
        let host = format!(
            "{rust}\nfn main() {{ let f: fn(&bool) -> bool = {module}::{name}; assert!(!f(&false)); assert!(f(&true)); }}"
        );
        fs::write(package.join("host.rs"), host).unwrap();
        let compiled = Command::new("rustc")
            .current_dir(package)
            .args(["--edition=2024", "host.rs"])
            .output()
            .unwrap();
        assert!(
            compiled.status.success(),
            "{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        assert!(
            Command::new(package.join("host"))
                .status()
                .unwrap()
                .success()
        );
        for input in [false, true] {
            assert_eq!(
                runtime.run(&checked, &policy, input, None, None, &cancel),
                Ok(input)
            );
        }
        assert_eq!(
            runtime.run(&checked, &policy, true, Some(0), Some(1), &cancel),
            Ok(true)
        );
        assert_eq!(
            runtime.run(
                &checked,
                &policy.clone().with_optional_checks(Some(true)),
                true,
                None,
                None,
                &cancel
            ),
            Err(InvalidArtifact)
        );
        if let Some(other) = previous.take() {
            assert_eq!(
                other.run(&checked, &policy, false, None, None, &cancel),
                Err(InvalidArtifact)
            );
            fs::remove_file(other.path()).unwrap();
        }
        let refused = || {
            assert_eq!(
                runtime.run(&checked, &policy, false, None, None, &cancel),
                Err(InvalidArtifact)
            )
        };
        let path = runtime.path();
        let bytes = fs::read(&path).unwrap();
        for index in [0, bytes.len() - 1] {
            let mut tampered = bytes.clone();
            tampered[index] ^= 1;
            fs::write(&path, tampered).unwrap();
            refused();
        }
        fs::remove_file(&path).unwrap();
        refused();
        assert!(
            Command::new("mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        refused();
        let stopped = CancellationSignal::default();
        stopped.request(mizar_build::cancel::CancellationReason::ExplicitRequest);
        assert_eq!(
            runtime.run(&checked, &policy, true, None, None, &stopped),
            Err(mizar_driver::runtime::ExecutionError::Cancelled)
        );
        fs::remove_file(&path).unwrap();
        fs::write(&path, bytes).unwrap();
        for path in [
            unit.file_path.clone(),
            package.join("Cargo.lock"),
            package.join("Cargo.toml"),
        ] {
            let original = fs::read(&path).unwrap();
            fs::write(&path, b"changed").unwrap();
            refused();
            fs::write(&path, original).unwrap();
        }
        assert_eq!(
            runtime.run(&checked, &policy, false, Some(0), Some(0), &cancel),
            Ok(false)
        );
        fs::remove_file(package.join("host")).unwrap();
        fs::remove_file(package.join(".cargo/config.toml")).unwrap();
        let manifest = package.join("Cargo.toml");
        let original = fs::read_to_string(&manifest).unwrap();
        let (client, _) = checked.runtime_context().unwrap();
        // A valid manifest edit between Cargo metadata and fingerprinting
        // must never produce a fresh binding for the old selection.
        for scope in ["package", "workspace"] {
            let table = format!("[{scope}.metadata.mizar]");
            let changed = if original.contains(&table) {
                original.replace(&table, &format!("{table}\nproof_evidence=true"))
            } else {
                format!("{original}\n{table}\nproof_evidence=true\n")
            };
            fs::write(&manifest, changed).unwrap();
            assert!(mizar_build::planner::default_runtime_hash(package, None).is_some());
            assert!(mizar_build::planner::default_runtime_hash(package, Some(client)).is_none());
            refused();
        }
        for field in ["representation", "binding", "export"] {
            fs::write(
                &manifest,
                format!("{original}\n[[package.metadata.mizar.{field}]]\n"),
            )
            .unwrap();
            assert!(mizar_build::planner::default_runtime_hash(package, Some(client)).is_none());
        }
        fs::write(manifest, original).unwrap();
        previous = Some(runtime);
    }
    fs::remove_file(previous.unwrap().path()).unwrap();
}

#[test]
fn boolean_computation_claims() {
    use mizar_artifact::{
        claim::{CLAIM_CLOSURE_SCHEMA_FAMILY, read_claim_closure},
        store::{
            PublishedArtifactReadOptions, SchemaVersion, artifact_hash_domain,
            read_published_artifact,
        },
    };
    use mizar_build::cancel::CancellationSignal;
    use mizar_driver::runtime::BooleanRuntime;
    use mizar_proof::{
        claim::{evaluate_boolean_claims, source_claim_identity},
        policy::VerifierPolicy,
    };
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
    let (base, typed, env) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation =
        check_source_boolean_foundation(&base, &typed, &env, base.module(), member).unwrap();
    let (source, typed, symbols) = inputs(
        "tests/fixtures/a-bool/computation.miz",
        "bool-client",
        "computation_case",
        None,
    )
    .unwrap();
    let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
        &source,
        &typed,
        &symbols,
        foundation.symbols(),
        foundation.mode(),
    )
    .unwrap();
    let core = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
    let cfg = mizar_core::control_flow::build_control_flow_ir(&core);
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "ab".repeat(32)
    ))
    .unwrap();
    let checked = check_source_boolean_algorithm(
        &source,
        &typed,
        &symbols,
        &foundation,
        &core,
        &cfg,
        snapshot,
    )
    .unwrap();
    assert_eq!(checked.results(), [Some(0), Some(1)]);
    let proof = checked.boolean_theorems();
    let calls = proof.iter().flat_map(|t| &t.calls).collect::<Vec<_>>();
    assert_eq!(
        calls
            .iter()
            .map(|c| (c.input, c.timeout_ms, c.nest, c.evidence))
            .collect::<Vec<_>>(),
        [
            (true, None, None, true),
            (false, None, None, true),
            (true, None, None, true),
            (true, Some(0), Some(1), false),
            (false, Some(0), Some(1), false),
            (false, Some(30000), Some(0), false),
            (true, None, None, false),
            (false, None, None, true),
        ]
    );
    let package = source
        .source_context()
        .unwrap()
        .file_path
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let policy = VerifierPolicy::development().with_profile_id("publish");
    let cancel = CancellationSignal::default();
    let runtime = BooleanRuntime::stage(&checked, &policy, package, &cancel).unwrap();
    let stopped = CancellationSignal::default();
    stopped.request(mizar_build::cancel::CancellationReason::ExplicitRequest);
    assert_eq!(
        runtime
            .publish_computations(&checked, &policy, &stopped)
            .unwrap_err(),
        "computation.execution.Cancelled"
    );
    assert!(!package.join("claims").exists());
    let written = runtime
        .publish_computations(&checked, &policy, &cancel)
        .unwrap();
    let domain = artifact_hash_domain(CLAIM_CLOSURE_SCHEMA_FAMILY, SchemaVersion::new(1, 0));
    let stored = read_published_artifact(
        package,
        &written.path,
        PublishedArtifactReadOptions {
            artifact_hash_domain: Some(&domain),
            expected_artifact_hash: Some(written.artifact_hash),
            ..Default::default()
        },
    )
    .unwrap();
    let closure = read_claim_closure(&stored.value).unwrap();
    assert!(closure.proof_evidence);
    assert_eq!(closure.profile, "publish");
    assert_eq!(closure.targets.len(), proof.len());
    let mut records = Vec::new();
    let fresh = evaluate_boolean_claims(&checked, &policy, |c| {
        let result = runtime
            .run(&checked, &policy, c.input, c.timeout_ms, c.nest, &cancel)
            .unwrap();
        let record = checked.derivation(c, result)?;
        records.push(record.clone());
        Ok(record)
    })
    .unwrap();
    fresh.validate_stored(&closure).unwrap();
    assert_eq!(records.len(), calls.len());
    let algorithm = core.algorithms().iter().next().unwrap().1;
    let owner = source_claim_identity(&algorithm.symbol);
    let e5 = |n: usize| format!("e5:{owner}:{}..{}", calls[n].site.start, calls[n].site.end);
    let clause = |n: usize| {
        format!(
            "clause:{owner}:{}..{}",
            calls[n].site.start, calls[n].site.end
        )
    };
    let mode = source_claim_identity(foundation.mode());
    let target = |i: usize| source_claim_identity(&proof[i].symbol);
    let get = |id: &str| closure.records.iter().find(|r| r.identity == id).unwrap();
    for (i, used) in [(0, 0), (1, 1), (2, 2), (3, 4), (5, 7)] {
        let decision = closure
            .decisions
            .iter()
            .find(|d| d.target == target(i))
            .unwrap();
        assert_eq!(decision.disposition, "independent");
        assert_eq!(
            decision.paths,
            [
                vec![target(i)],
                vec![target(i), clause(used)],
                vec![target(i), clause(used), format!("e2:{owner}")],
                vec![target(i), clause(used), format!("e2:{owner}"), mode.clone()],
                vec![target(i), clause(used), e5(used)],
                vec![target(i), clause(used), e5(used), mode.clone()],
            ]
        );
        let import = get(&clause(used));
        assert_eq!(get(&target(i)).dependencies, [clause(used)]);
        assert_eq!(import.dependencies, [format!("e2:{owner}"), e5(used)]);
        let payload: serde_json::Value =
            serde_json::from_str(import.evidence_target.as_ref().unwrap()).unwrap();
        assert_eq!(payload[6], serde_json::json!(proof[i].goal));
        assert_eq!(
            payload[5],
            serde_json::json!([
                [
                    algorithm.params[0].var.index().to_string(),
                    calls[used].input
                ],
                [
                    algorithm.result.as_ref().unwrap().var.index().to_string(),
                    records[used].result
                ]
            ])
        );
        assert_eq!(
            payload[4],
            serde_json::json!([
                algorithm.params[0].ty_guard.unwrap().index().to_string(),
                algorithm
                    .result
                    .as_ref()
                    .unwrap()
                    .ty_guard
                    .unwrap()
                    .index()
                    .to_string(),
                algorithm.contracts.ensures[0].index().to_string()
            ])
        );
    }
    assert_eq!(get(&target(4)).dependencies, [target(0)]);
    assert_ne!(get(&e5(0)).evidence_hash, get(&e5(2)).evidence_hash);
    let mut forged = closure.clone();
    forged
        .records
        .iter_mut()
        .find(|r| r.identity == target(0))
        .unwrap()
        .dependencies = vec![clause(2)];
    assert_eq!(
        fresh.validate_stored(&forged).unwrap_err(),
        "claim closure differs from current source, evidence or policy"
    );
    let replay = |candidate: &[mizar_kernel::computation::BooleanDerivation],
                  consumer: &VerifierPolicy| {
        let mut iter = candidate.iter();
        evaluate_boolean_claims(&checked, consumer, |_| Ok(iter.next().unwrap().clone()))
    };
    let dev = replay(&records, &VerifierPolicy::development()).unwrap();
    assert!(!dev.record().proof_evidence);
    assert_eq!(
        dev.validate_stored(&closure).unwrap_err(),
        "claim closure differs from current source, evidence or policy"
    );
    assert_eq!(
        replay(&records, &policy.clone().with_kernel_evidence_formats([])).unwrap_err(),
        "computation.evidence_policy"
    );
    for reason in [
        "input",
        "rule",
        "context",
        "occurrence",
        "transition",
        "result",
    ] {
        let mut bad = records.clone();
        match reason {
            "input" => bad[0].input = false,
            "rule" => bad[0].rule += 1,
            "context" => bad[0].context = mizar_session::hash_text("foreign snapshot"),
            "occurrence" => bad.swap(0, 2),
            "transition" => {
                bad[0].path.pop().unwrap();
            }
            "result" => bad[0].result = false,
            _ => unreachable!(),
        }
        assert_eq!(replay(&bad, &policy).unwrap_err(), format!("e5.{reason}"));
    }
    // The earlier Yes citation already proves Mixed. This unused false call
    // must still be attempted and accepted before any closure can be returned.
    for failure in ["SemanticFailure", "Timeout"] {
        let mut prior = records.iter();
        let error = evaluate_boolean_claims(&checked, &policy, |call| {
            if call.site == calls[5].site {
                return Err(format!("computation.execution.{failure}"));
            }
            Ok(prior.next().unwrap().clone())
        })
        .unwrap_err();
        assert_eq!(error, format!("computation.execution.{failure}"));
        assert_eq!(prior.len(), 3);
    }
    let mut bad = records.clone();
    bad[5].result = true;
    assert_eq!(replay(&bad, &policy).unwrap_err(), "e5.result");
    let stale = source.source_context().unwrap();
    std::fs::write(&stale.file_path, format!("{}\n", stale.source_text)).unwrap();
    assert_eq!(replay(&records, &policy).unwrap_err(), "e5.stale_source");
}

#[test]
fn boolean_computation_source_refusals_and_branches() {
    use mizar_build::cancel::CancellationSignal;
    use mizar_checker::type_checker::check_source_boolean_algorithm_types;
    use mizar_driver::runtime::BooleanRuntime;
    use mizar_frontend::orchestration::DiagnosticCode;
    use mizar_proof::{claim::evaluate_boolean_claims, policy::VerifierPolicy};
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
    let (base, typed, env) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation =
        check_source_boolean_foundation(&base, &typed, &env, base.module(), member).unwrap();
    let path = std::env::temp_dir().join(format!("mizar-e5-{}.miz", std::process::id()));
    let load = |text: String| {
        std::fs::write(&path, text).unwrap();
        inputs(
            path.to_str().unwrap(),
            "bool-client",
            "computation_cases",
            None,
        )
    };
    let prefix = std::fs::read_to_string(root().join("tests/fixtures/a-bool/labeled.miz")).unwrap();
    let single =
        |payload: &str| format!("{prefix}theorem Goal: true = true by computation({payload});\n");
    for (option, reason) in [
        ("replay: true", "expected computation option"),
        ("run: mandatory", "expected computation option"),
        (
            "evidence: 1",
            "expected `true` or `false` after computation option `:`",
        ),
        (
            "timeout: true",
            "expected numeral after computation option `:`",
        ),
    ] {
        let diagnostics = load(single(&format!("identity_bool(true), {option}"))).unwrap_err();
        assert!(diagnostics.iter().any(|d| matches!(&d.code,DiagnosticCode::Syntax(s) if s.as_ref()=="malformed_justification") && d.message.as_ref()==reason),"{option}: {diagnostics:?}");
    }
    for (payload, reason) in [
        ("IdentityBool(true)", "unresolved_algorithm"),
        ("unknown(true)", "unresolved_algorithm"),
        ("identity_bool(0)", "expected_literal"),
        ("identity_bool(true,false)", "application_arity"),
        ("identity_bool(true), steps: 8", "retired_option"),
        (
            "identity_bool(true), timeout: 1, timeout: 0",
            "invalid_option",
        ),
        (
            "identity_bool(true), evidence: true, evidence: false",
            "invalid_option",
        ),
        ("identity_bool(true), nest: 4294967296", "invalid_limit"),
        ("nest: 2, identity_bool(false)", "application_after_option"),
        (
            "identity_bool(true), evidence: true, identity_bool(false)",
            "application_after_option",
        ),
    ] {
        let (source, typed, symbols) = load(single(payload)).unwrap();
        assert_eq!(
            check_source_boolean_algorithm_types(
                &source,
                &typed,
                &symbols,
                foundation.symbols(),
                foundation.mode()
            )
            .unwrap_err(),
            format!("boolean.{reason}"),
            "{payload}"
        );
    }
    // Bare and options-only references use the checked ordinal basis alone.
    for (goal, valid) in [("true = true", true), ("true = false", false)] {
        let (source, typed, symbols) = load(format!(
            "{prefix}theorem Primitive: {goal} by computation(evidence: true);\n\
             theorem Bare: false = false by computation;\n"
        ))
        .unwrap();
        let input = check_source_boolean_algorithm_types(
            &source,
            &typed,
            &symbols,
            foundation.symbols(),
            foundation.mode(),
        )
        .unwrap();
        let core = mizar_core::elaborator::lower_source_algorithms(&input).unwrap();
        let cfg = mizar_core::control_flow::build_control_flow_ir(&core);
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "ab".repeat(32)
        ))
        .unwrap();
        let checked = check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &core,
            &cfg,
            snapshot,
        )
        .unwrap();
        let claims = evaluate_boolean_claims(&checked, &VerifierPolicy::development(), |_| {
            panic!("implicit Algorithm call")
        });
        if valid {
            let closure = claims.unwrap();
            assert_eq!(closure.record().targets.len(), 2);
            assert!(
                closure
                    .record()
                    .records
                    .iter()
                    .all(|r| !r.identity.starts_with("e2:") && !r.identity.starts_with("e5:"))
            );
            for decision in &closure.record().decisions {
                assert_eq!(decision.disposition, "independent");
                assert!(decision.paths[1][1].starts_with("primitive:"));
            }
        } else {
            assert_eq!(claims.unwrap_err(), "computation.primitive_equality");
        }
    }
    let branch = std::fs::read_to_string(root().join("tests/fixtures/a-bool/branch.miz")).unwrap();
    let branch = format!(
        "{branch}theorem L: false = false by computation(boolean_branch(false));
theorem R: true = true by computation(boolean_branch(true));\n"
    );
    let policy = VerifierPolicy::development().with_require_kernel_certificates(true);
    for (text, wrong) in [(single("identity_bool(false)"), true), (branch, false)] {
        let (source, typed, symbols) = load(text).unwrap();
        let check = check_source_boolean_algorithm_types(
            &source,
            &typed,
            &symbols,
            foundation.symbols(),
            foundation.mode(),
        )
        .unwrap();
        let core = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
        let cfg = mizar_core::control_flow::build_control_flow_ir(&core);
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "ab".repeat(32)
        ))
        .unwrap();
        let checked = check_source_boolean_algorithm(
            &source,
            &typed,
            &symbols,
            &foundation,
            &core,
            &cfg,
            snapshot,
        )
        .unwrap();
        let cancel = CancellationSignal::default();
        let package = source
            .source_context()
            .unwrap()
            .file_path
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let runtime = BooleanRuntime::stage(&checked, &policy, package, &cancel).unwrap();
        let result = runtime.publish_computations(&checked, &policy, &cancel);
        if wrong {
            assert_eq!(result.unwrap_err(), "computation.unproved_goal");
            assert!(!package.join("claims").exists());
            continue;
        }
        result.unwrap();
        let mut records = Vec::new();
        let claims = evaluate_boolean_claims(&checked, &policy, |call| {
            let record = checked.derivation(
                call,
                runtime
                    .run(
                        &checked,
                        &policy,
                        call.input,
                        call.timeout_ms,
                        call.nest,
                        &cancel,
                    )
                    .unwrap(),
            )?;
            records.push(record.clone());
            Ok(record)
        })
        .unwrap();
        assert!(claims.record().proof_evidence);
        assert_ne!(records[0].path, records[1].path);
        records[0].path = records[1].path.clone();
        assert_eq!(
            checked
                .import_boolean_clause(0, 0, &records[0])
                .unwrap_err(),
            "e5.transition"
        );
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn tuple_writes_retain_checked_target_sites() {
    use mizar_checker::type_checker::{TermReference, check_source_boolean_algorithm_types};
    use mizar_core::core_ir::{
        CoreAlgorithmStmtKind, CoreProvenance, CoreProvenancePhase, CoreSourceRef,
    };

    let (_, _, library) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let mode = library
        .symbols()
        .iter()
        .find(|s| s.primary_spelling() == "Boolean")
        .unwrap()
        .symbol();
    let text = "import base.boolean;
definition
  let a be Boolean;
  algorithm reorder(a) -> Boolean
  do
    var first := a;
    var second := false;
    (second, first) := {{first},{first,second}};
    return second;
  end;
end;
";
    let path = std::env::temp_dir().join(format!("mizar-tuple-sites-{}.miz", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let (source, typed, symbols) =
        inputs(path.to_str().unwrap(), "bool-client", "client", None).unwrap();
    std::fs::remove_file(path).unwrap();
    let check =
        check_source_boolean_algorithm_types(&source, &typed, &symbols, &library, mode).unwrap();
    let core = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
    let (statement, node) = typed
        .iter()
        .find(|(_, n)| n.kind.as_str() == "AssignmentStatement")
        .unwrap();
    let mizar_session::SourceAnchor::Range(span) = node.anchor else {
        panic!("missing tuple span");
    };
    let writes: Vec<_> = core
        .algorithm_statements()
        .iter()
        .filter_map(|(id, row)| {
            if let CoreAlgorithmStmtKind::AssignLocal { target, .. } = row.kind {
                Some((id, target, &row.source))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(writes.len(), 2);
    for ((id, target, site), lvalue) in writes.into_iter().zip([node.children[1], node.children[3]])
    {
        let (_, term) = check
            .inference()
            .terms()
            .iter()
            .find(|(_, t)| t.site.node() == lvalue)
            .unwrap();
        let Some(TermReference::Binding(binding)) = term.reference else {
            panic!("missing checked destination");
        };
        assert_eq!(target.index(), binding.index());
        let expected = CoreSourceRef::direct(span).with_provenance(
            [statement, lvalue]
                .map(|node| {
                    CoreProvenance::new(
                        CoreProvenancePhase::Checker,
                        format!("algorithm/source-node#{}", node.index()),
                    )
                })
                .to_vec(),
        );
        assert_eq!(site, &expected);
        assert_eq!(core.source_map().algorithm_sources[&id], expected);
    }
}

#[test]
fn field_initializers_retain_checked_argument_sites() {
    use mizar_checker::type_checker::check_source_boolean_algorithm_types;
    use mizar_core::core_ir::{
        CoreAlgorithmStmtKind, CoreProvenance, CoreProvenancePhase, CoreSourceRef,
    };

    let (_, _, library) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let mode = library
        .symbols()
        .iter()
        .find(|s| s.primary_spelling() == "Boolean")
        .unwrap()
        .symbol();
    let text = "import base.boolean;
definition
  struct Flags where
    field low -> Boolean;
    field high -> Boolean;
  end;
end;
definition
  let a be Boolean;
  algorithm duplicate(a) -> Boolean
  do
    var pair := Flags(high: a, low: a);
    return pair.low;
  end;
end;
";
    let path = std::env::temp_dir().join(format!("mizar-field-sites-{}.miz", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let (source, typed, symbols) =
        inputs(path.to_str().unwrap(), "bool-client", "client", None).unwrap();
    std::fs::remove_file(path).unwrap();
    let check =
        check_source_boolean_algorithm_types(&source, &typed, &symbols, &library, mode).unwrap();
    let core = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
    let (declaration, node) = typed
        .iter()
        .find(|(_, n)| n.kind.as_str() == "VariableDeclaration")
        .unwrap();
    let mizar_session::SourceAnchor::Range(span) = node.anchor else {
        panic!("missing declaration span");
    };
    let (_, constructor) = typed
        .iter()
        .find(|(_, n)| n.kind.as_str() == "StructureConstructor")
        .unwrap();
    let [_, _, first, _, second, _] = constructor.children.as_slice() else {
        panic!("expected two field arguments");
    };
    let mut lets = core.algorithm_statements().iter().filter_map(|(id, row)| {
        let CoreAlgorithmStmtKind::Let { binder, .. } = &row.kind else {
            return None;
        };
        Some((id, binder, &row.source))
    });
    let provenance = |id: TypedNodeId| {
        CoreProvenance::new(
            CoreProvenancePhase::Checker,
            format!("algorithm/source-node#{}", id.index()),
        )
    };
    for (argument, index) in [(*first, 1), (*second, 0)] {
        assert_eq!(check.field_index(argument), Some(index));
        let (id, binder, site) = lets.next().unwrap();
        let guard = core.formulas().get(binder.ty_guard.unwrap()).unwrap();
        assert_eq!(guard.source.provenance, [provenance(argument)]);
        let expected = CoreSourceRef::direct(span)
            .with_provenance(vec![provenance(declaration), provenance(argument)]);
        assert_eq!(site, &expected);
        assert_eq!(core.source_map().algorithm_sources[&id], expected);
    }
    assert!(lets.next().is_none());
}

#[test]
fn boolean_state_outcomes() {
    use mizar_build::cancel::CancellationSignal;
    use mizar_driver::runtime::BooleanRuntime;
    use mizar_proof::policy::VerifierPolicy;
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    use mizar_vc::generator::{check_source_boolean_algorithm, check_source_boolean_foundation};
    let (base, typed, env) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation =
        check_source_boolean_foundation(&base, &typed, &env, base.module(), member).unwrap();
    let policy = VerifierPolicy::development();
    let cancel = CancellationSignal::default();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "ab".repeat(32)
    ))
    .unwrap();
    use mizar_driver::runtime::ExecutionError::{Precondition, SemanticFailure};
    use mizar_frontend::orchestration::DiagnosticCode;
    use mizar_vc::vc_ir::{VcFormulaRef, VcGeneratedFormulaShape as Shape, VcKind};
    let input = |name| {
        std::fs::read_to_string(root().join(format!("tests/fixtures/a-bool/{name}.miz"))).unwrap()
    };
    let negation = input("negation") + "theorem Neg: true = true by computation(invert(false));\n";
    let state = input("state");
    let partial = input("partial");
    let restricted = partial
        .replace("algorithm positive", "terminating algorithm positive")
        .replace(
            "ensures",
            "requires a = a\n    requires a = true\n    ensures",
        );
    let unsafe_source = partial
        .replace(
            "algorithm positive",
            "unsafe terminating algorithm positive",
        )
        .replace("ensures", "unsafe ensures result = false\n    ensures")
        + "theorem Unproved: true = true by computation(positive(true));\n";
    let scratch = std::env::temp_dir().join(format!("mizar-state-{}.miz", std::process::id()));
    let load = |text: &str| {
        std::fs::write(&scratch, text).unwrap();
        inputs(scratch.to_str().unwrap(), "bool-client", "client", None)
    };
    for (text, expected, total, count) in [
        (negation.clone(), [Ok(true), Ok(false)], true, 2),
        (state.clone(), [Ok(true), Ok(false)], true, 2),
        (partial.clone(), [Err(SemanticFailure), Ok(true)], false, 1),
        (restricted, [Err(Precondition), Ok(true)], true, 1),
        (
            unsafe_source.clone(),
            [Err(SemanticFailure), Ok(true)],
            false,
            1,
        ),
    ] {
        let (source, typed, symbols) = load(&text).unwrap();
        let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
            &source,
            &typed,
            &symbols,
            foundation.symbols(),
            foundation.mode(),
        )
        .unwrap();
        let core = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
        let cfg = mizar_core::control_flow::build_control_flow_ir(&core);
        let verify = |cfg| {
            check_source_boolean_algorithm(
                &source,
                &typed,
                &symbols,
                &foundation,
                &core,
                cfg,
                snapshot,
            )
        };
        let checked = verify(&cfg).unwrap();
        assert_eq!(checked.results(), expected.map(|r| r.ok().map(u8::from)));
        let requests = checked.vcs();
        assert_eq!(requests, verify(&cfg).unwrap().vcs());
        let vcs = requests.vcs();
        assert_eq!(
            vcs.iter()
                .filter(|vc| vc.kind == VcKind::AlgorithmE4NormalReturn)
                .count(),
            usize::from(total)
        );
        assert_eq!(
            vcs.iter()
                .filter(|vc| vc.kind == VcKind::AlgorithmPostcondition)
                .count(),
            count
        );
        let (_, row) = core.algorithms().iter().next().unwrap();
        let clauses = &row.contracts.requires;
        assert_eq!(
            clauses.len(),
            if expected[0] == Err(Precondition) {
                2
            } else {
                0
            }
        );
        if !clauses.is_empty() {
            let domain: Vec<_> = std::iter::once(row.params[0].ty_guard.unwrap())
                .chain(clauses.iter().copied())
                .map(VcFormulaRef::Core)
                .collect();
            for vc in vcs
                .iter()
                .filter(|vc| vc.kind != VcKind::AlgorithmPrecondition)
            {
                let Some(VcFormulaRef::Generated(id)) = vc.local_context.entries()[0].formula
                else {
                    panic!("missing domain")
                };
                assert_eq!(
                    requests.generated_formula(id).unwrap().shape,
                    Shape::And(domain.clone())
                );
            }
        }
        if text == unsafe_source {
            assert_eq!(
                checked
                    .assumptions()
                    .iter()
                    .map(|r| &text[r.start..r.end])
                    .collect::<Vec<_>>(),
                ["unsafe terminating", "unsafe ensures result = false"]
            );
        } else {
            assert!(checked.assumptions().is_empty());
        }
        if text == unsafe_source || text == negation {
            let call = &checked.boolean_theorems()[0].calls[0];
            let record = checked.derivation(call, true).unwrap();
            assert_eq!(
                checked.import_boolean_clause(0, 0, &record).unwrap_err(),
                if text == unsafe_source {
                    "e5.assumption"
                } else {
                    "e5.profile"
                }
            );
        }
        if text == state {
            // Remove one conditional write only from the joined context.
            let mut damaged = cfg.clone();
            let (_, flow) = damaged.flows.iter_mut().next().unwrap();
            let join = flow.blocks.iter().find(|(_, b)| {
                b.statements.first().is_some_and(|id| matches!(&core.algorithm_statements().get(*id).unwrap().kind,
                    mizar_core::core_ir::CoreAlgorithmStmtKind::Let {binder,..} if binder.source_name.is_none()))
            }).unwrap().1.context_in;
            let effects = &mut flow.contexts.get_mut(join).unwrap().assignment_effects;
            assert_eq!(effects.len(), 4);
            effects.pop();
            assert_eq!(
                check_source_boolean_algorithm(
                    &source,
                    &typed,
                    &symbols,
                    &foundation,
                    &core,
                    &damaged,
                    snapshot
                )
                .unwrap_err(),
                "boolean.frame"
            );
        }
        let package = source
            .source_context()
            .unwrap()
            .file_path
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let runtime = BooleanRuntime::stage(&checked, &policy, package, &cancel).unwrap();
        let (rust, map) = runtime.export();
        if text == negation {
            assert!(rust.contains("return true;") && rust.contains("return false;"));
        } else if text != state {
            assert!(map.iter().any(|(line, span)| {
                &text[span.clone()] == r#"fail("no value");"#
                    && rust
                        .lines()
                        .nth(line - 1)
                        .unwrap()
                        .contains(r#""no value""#)
            }));
        }
        for (input, outcome) in [false, true].into_iter().zip(expected) {
            assert_eq!(
                runtime.run(&checked, &policy, input, None, None, &cancel),
                outcome
            );
        }
        std::fs::remove_file(runtime.path()).unwrap();
    }
    for (replacement, reason) in [
        ("fail;", "expected `(` after `fail`"),
        ("fail(a);", "expected string literal in fail statement"),
        ("fail(\"a\",\"b\");", "expected `)` after fail message"),
    ] {
        let diagnostics = load(&partial.replace("fail(\"no value\");", replacement)).unwrap_err();
        assert!(diagnostics.iter().any(|d| matches!(&d.code, DiagnosticCode::Syntax(s) if s.as_ref()=="malformed_term_expression")
            && d.message.as_ref()==reason), "{replacement}: {diagnostics:?}");
    }
    for (from, to, reason) in [
        ("var x := a;", "ghost var x := a;", "ghost_tuple_target"),
        (
            "var y := false;",
            "ghost const y := false;",
            "immutable_assignment_target",
        ),
        ("(x,y)", "(x,x)", "repeated_tuple_target"),
        ("{{y},{y,x}}", "{{x},{y,x}}", "invalid_tuple_decomposition"),
        ("var x", "const x", "immutable_assignment_target"),
        ("p.lo :=", "p.unknown :=", "unknown_field"),
        ("p.hi := saved", "saved := x", "immutable_assignment_target"),
        ("y := true", "a := true", "immutable_assignment_target"),
        ("y := true", "ghost y := true", "unsupported_ghost_write"),
        (
            "var x := a;",
            "var x := a as Boolean;",
            "obsolete_declaration",
        ),
    ] {
        let (source, typed, symbols) = load(&state.replace(from, to)).unwrap();
        let checked = mizar_checker::type_checker::check_source_boolean_algorithm_types(
            &source,
            &typed,
            &symbols,
            foundation.symbols(),
            foundation.mode(),
        );
        assert_eq!(checked.unwrap_err(), format!("algorithms.{reason}"), "{to}");
    }
    for (text, reason) in [
        (
            partial.replace("algorithm positive", "terminating algorithm positive"),
            "boolean.e4_failure",
        ),
        (state.replace("var p :=", "ghost var p :="), "boolean.frame"),
        (
            state.replace("ensures not result", "ensures result"),
            "boolean.e2_postcondition",
        ),
        (
            state.replace("p.hi := saved;", "p.hi := p.lo;"),
            "boolean.e2_postcondition",
        ),
        (
            unsafe_source.replace("ensures result = true", "ensures result = false"),
            "boolean.e2_postcondition",
        ),
    ] {
        let (source, typed, symbols) = load(&text).unwrap();
        let check = mizar_checker::type_checker::check_source_boolean_algorithm_types(
            &source,
            &typed,
            &symbols,
            foundation.symbols(),
            foundation.mode(),
        )
        .unwrap();
        let core = mizar_core::elaborator::lower_source_algorithms(&check).unwrap();
        let cfg = mizar_core::control_flow::build_control_flow_ir(&core);
        assert_eq!(
            check_source_boolean_algorithm(
                &source,
                &typed,
                &symbols,
                &foundation,
                &core,
                &cfg,
                snapshot
            )
            .unwrap_err(),
            reason
        );
    }
    std::fs::remove_file(scratch).unwrap();
}

use mizar_resolve::{imports::ModuleResolver, resolved_ast::ModuleId};
use mizar_vc::generator::{BooleanFoundation, check_importing_boolean_algorithm as verify};

fn boolean_workspace() -> (ModuleId, PathBuf, BuildSnapshotId, BooleanFoundation) {
    use mizar_resolve::resolved_ast::{TgDeclarationIdentity, builtin_tg_interface};
    let (seed, _, _) = inputs(
        "tests/fixtures/a-bool/identity.miz",
        "bool-client",
        "client",
        None,
    )
    .unwrap();
    let file = &seed.source_context().unwrap().file_path;
    let src = file.parent().unwrap().to_owned();
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "ab".repeat(32)
    ))
    .unwrap();
    let (base, typed, env) = inputs(
        "tests/fixtures/x-base2026/foundation/src/boolean.miz",
        "base",
        "boolean",
        None,
    )
    .unwrap();
    let (_, digest) = builtin_tg_interface().unwrap();
    let member = TgDeclarationIdentity::from_builtin("2026", digest, "core", "in").unwrap();
    let foundation = mizar_vc::generator::check_source_boolean_foundation(
        &base,
        &typed,
        &env,
        base.module(),
        member,
    )
    .unwrap();
    (seed.module().clone(), src, snapshot, foundation)
}

fn load_boolean_module(
    src: &Path,
    snapshot: BuildSnapshotId,
    entry: &ModuleId,
    text: &str,
) -> Result<ModuleResolver, String> {
    use mizar_session::{WorkspaceRoot, hash_text};
    let workspace = WorkspaceRoot::new(src.parent().unwrap().to_str().unwrap());
    std::fs::write(src.join(format!("{}.miz", entry.path().as_str())), text).unwrap();
    ModuleResolver::load(
        &workspace,
        entry,
        hash_text(text),
        snapshot,
        &InMemorySessionIdAllocator::new(),
        &Default::default(),
    )
}

fn lower_boolean_module(
    foundation: &BooleanFoundation,
    resolver: &ModuleResolver,
) -> Result<
    (
        TypedArena,
        mizar_core::core_ir::CoreIr,
        mizar_core::control_flow::ControlFlowOutput,
    ),
    String,
> {
    use mizar_checker::type_checker::check_importing_boolean_algorithm_types;
    use mizar_core::{control_flow::build_control_flow_ir, elaborator::lower_source_algorithms};
    let typed = project(resolver.source(resolver.entry()).unwrap().0);
    let check = check_importing_boolean_algorithm_types(
        resolver,
        &typed,
        foundation.symbols(),
        foundation.mode(),
    )?;
    let core = lower_source_algorithms(&check).unwrap();
    let flow = build_control_flow_ir(&core);
    Ok::<_, String>((typed, core, flow))
}

#[test]
fn published_branch_claim_manifest() {
    use mizar_artifact::{
        claim::{CLAIM_CLOSURE_SCHEMA_FAMILY, read_manifest_claim_closure},
        manifest::{
            ArtifactManifest, DevelopmentArtifactEntry, ManifestProvenance, ManifestTransaction,
            PackageIdentity, current_schema_version,
        },
        module_summary::ModuleSummaryIdentity,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::SchemaVersion,
    };
    use mizar_build::cancel::CancellationSignal;
    use mizar_driver::runtime::BooleanRuntime;
    use mizar_proof::{
        claim::{boolean_policy, evaluate_boolean_claims, source_claim_identity},
        policy::VerifierPolicy,
    };
    use mizar_session::hash_text;

    let (client, src, snapshot, foundation) = boolean_workspace();
    let text = concat!(
        include_str!("../../../tests/fixtures/a-bool/branch.miz"),
        "\ntheorem UpperBranch: true = true by computation(boolean_branch(true), evidence: true);\n",
        "theorem ViaBranch: true = true by UpperBranch;\n",
    );
    let resolver = load_boolean_module(&src, snapshot, &client, text).unwrap();
    let (typed, core, flow) = lower_boolean_module(&foundation, &resolver).unwrap();
    let checked = verify(&resolver, &typed, &foundation, &core, &flow, snapshot, &[]).unwrap();
    assert!(!checked.vcs().vcs().is_empty());
    let [direct, cited] = checked.boolean_theorems() else {
        panic!("expected exactly the two exported branch theorems");
    };
    let targets = [direct, cited].map(|t| source_claim_identity(&t.symbol));
    let policy = VerifierPolicy::release().with_profile_id("publish");
    let fingerprint = boolean_policy(&checked, &policy)
        .unwrap()
        .policy_fingerprint()
        .hash();
    let (package, _) = checked.runtime_context().unwrap();
    let root = package.root.join("build");
    std::fs::create_dir(&root).unwrap();
    let cancel = CancellationSignal::default();
    let runtime = BooleanRuntime::stage(&checked, &policy, &root, &cancel).unwrap();
    let written = runtime
        .publish_computations(&checked, &policy, &cancel)
        .unwrap();

    // Only the claim sidecar travels through this manifest. Proof authenticates it below.
    let lock = hash_text(&std::fs::read_to_string(package.root.join("Cargo.lock")).unwrap());
    let module = ModuleSummaryIdentity {
        package_id: client.package().as_str().into(),
        package_version: Some("0.1.0".into()),
        lockfile_identity: Some(lock.to_lower_hex()),
        module_path: client.path().as_str().into(),
        language_edition: package.edition.as_str().into(),
    };
    let version = SchemaVersion::new(1, 0);
    let manifest = ArtifactManifest {
        schema_version: current_schema_version(),
        package: PackageIdentity {
            package_id: module.package_id.clone(),
            package_version: module.package_version.clone(),
            lockfile_identity: module.lockfile_identity.clone(),
        },
        artifact_root: "build".into(),
        lockfile_hash: ArtifactHashRef::new(
            ArtifactHashClass::Artifact,
            "Cargo.lock",
            version,
            lock,
        ),
        toolchain: concat!("mizar-test/", env!("CARGO_PKG_VERSION")).into(),
        language_edition: module.language_edition.clone(),
        verifier_config_hash: ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/policy",
            version,
            fingerprint,
        ),
        modules: vec![],
        development_artifacts: vec![DevelopmentArtifactEntry {
            kind: CLAIM_CLOSURE_SCHEMA_FAMILY.into(),
            path: written.path.as_str().into(),
            artifact_hash: Some(ArtifactHashRef::new(
                ArtifactHashClass::Artifact,
                CLAIM_CLOSURE_SCHEMA_FAMILY,
                version,
                written.artifact_hash,
            )),
            diagnostic_hash: None,
            related_module: Some(module.clone()),
        }],
        provenance: ManifestProvenance {
            generated_by: "mizar-test".into(),
            manifest_policy: "claim-closure-audit".into(),
            transaction_format: "mizar-artifact/manifest-transaction-v1".into(),
        },
    };
    ManifestTransaction::begin(&root, manifest, None)
        .unwrap()
        .commit(Default::default())
        .unwrap();
    let read = |source, ids: &[String]| {
        read_manifest_claim_closure(&root, &module, source, fingerprint, ids)
    };
    let stored = read(hash_text(text), &targets).unwrap();
    let fresh = evaluate_boolean_claims(&checked, &policy, |call| {
        let result = runtime
            .run(
                &checked,
                &policy,
                call.input,
                call.timeout_ms,
                call.nest,
                &cancel,
            )
            .unwrap();
        checked.derivation(call, result)
    })
    .unwrap();
    fresh.validate_stored(&stored).unwrap();
    assert_eq!(stored.profile, "publish");
    assert!(stored.proof_evidence);
    assert_eq!(stored.decisions.len(), 2);
    for (decision, target) in stored.decisions.iter().zip(&targets) {
        assert_eq!(&decision.target, target);
        assert_eq!(decision.disposition, "independent");
        assert!(decision.assumptions.is_empty() && decision.unfinished.is_empty());
    }
    let owner = source_claim_identity(&core.algorithms().iter().next().unwrap().1.symbol);
    let site = direct.calls[0].site;
    let site = format!("{owner}:{}..{}", site.start, site.end);
    let dependencies = |id: &str| {
        &stored
            .records
            .iter()
            .find(|r| r.identity == id)
            .unwrap()
            .dependencies
    };
    assert_eq!(dependencies(&targets[1]), &targets[..1]);
    assert_eq!(dependencies(&targets[0]), &[format!("clause:{site}")]);
    assert_eq!(
        dependencies(&format!("clause:{site}")),
        &[format!("e2:{owner}"), format!("e5:{site}")]
    );

    // Same goal, proof and package. Isolate the changed theorem identity and
    // source hash separately so neither check can mask the other.
    let edited = text.replace("ViaBranch", "ViaResult");
    let next = load_boolean_module(&src, snapshot, &client, &edited).unwrap();
    let (typed, core, flow) = lower_boolean_module(&foundation, &next).unwrap();
    let current = verify(&next, &typed, &foundation, &core, &flow, snapshot, &[]).unwrap();
    let renamed = current
        .boolean_theorems()
        .iter()
        .map(|t| source_claim_identity(&t.symbol))
        .collect::<Vec<_>>();
    assert_eq!(renamed[0], targets[0]);
    assert_ne!(renamed[1], targets[1]);
    assert!(checked.runtime_context().is_none());
    let mismatch = "claim-closure sidecar does not match the requested current binding";
    assert_eq!(read(hash_text(text), &renamed).unwrap_err(), mismatch);
    assert_eq!(read(hash_text(&edited), &targets).unwrap_err(), mismatch);
}

#[test]
fn imported_boolean_calls() {
    use mizar_build::cancel::{CancellationReason, CancellationSignal};
    use mizar_core::control_flow::build_control_flow_ir;
    use mizar_driver::runtime::{
        BooleanRuntime,
        ExecutionError::{Cancelled, Depth, InvalidArtifact, SemanticFailure},
    };
    use mizar_vc::vc_ir::QuantifierKind;
    use std::{fs, process::Command};
    let (entry_id, src, snapshot, foundation) = boolean_workspace();
    let directory = src.parent().unwrap();
    let helper_id = ModuleId::new(entry_id.package().clone(), ModulePath::new("helper"));
    let helper = include_str!("../../../tests/fixtures/a-bool/negation.miz");
    let caller = include_str!("../../../tests/fixtures/a-bool/caller.miz");
    let policy = mizar_proof::policy::VerifierPolicy::development();
    let cancel = CancellationSignal::default();
    let load = |entry, text: &str| load_boolean_module(&src, snapshot, entry, text);
    let lower = |resolver: &ModuleResolver| lower_boolean_module(&foundation, resolver);
    let label = helper
        .replace("algorithm invert", "algorithm InvertLaw: invert")
        .replace(
            "ensures not",
            "requires a = a\n    ensures result = result\n    ensures not",
        );
    let leaf = load(&helper_id, &label).unwrap();
    let (typed, core, flow) = lower(&leaf).unwrap();
    let child = verify(&leaf, &typed, &foundation, &core, &flow, snapshot, &[]).unwrap();
    assert_eq!(child.results(), [Some(1), Some(0)]);

    let cite = "import base.boolean; import .helper; theorem Via: for x being Boolean st x = x holds ex y being Boolean st y = y & not y = x by InvertLaw;";
    let client = &entry_id;
    let citing = load(client, cite).unwrap();
    let refs = citing.references().unwrap();
    let (_, reference) = refs.iter().next().unwrap();
    let site = reference.site().node();
    let [(q, input, requires), (r, output, ensures)] =
        child.bind_terminating_label(&citing, site).unwrap();
    let row = core.algorithms().iter().next().unwrap().1;
    assert_eq!((q, r), (QuantifierKind::Forall, QuantifierKind::Exists));
    assert_eq!(input, &row.params[0]);
    assert_eq!(Some(output), row.result.as_ref());
    assert!(input.ty_guard.is_some() && output.ty_guard.is_some());
    assert_eq!((requires.len(), ensures.len()), (1, 2));
    assert_eq!(requires, row.contracts.requires);
    assert_eq!(ensures, row.contracts.ensures);
    let wrong = load(client, &cite.replace("InvertLaw", "invert")).unwrap();
    assert_eq!(wrong.references().unwrap_err(), "name.unresolved: invert");
    assert_eq!(
        child.bind_terminating_label(&citing, site).unwrap_err(),
        "boolean.stale_import"
    );

    for (expr, error) in [
        ("absent(b)", "name.unresolved: absent"),
        ("InvertLaw(b)", "name.unresolved: InvertLaw"),
        ("invert(b,b)", "checker.arity"),
    ] {
        let resolver = load(client, &caller.replace("invert(b)", expr)).unwrap();
        assert_eq!(lower(&resolver).unwrap_err(), error);
    }
    let discarded = load(
        client,
        &caller.replace("const saved := invert(b);", "invert(b); const saved := b;"),
    )
    .unwrap_err();
    assert!(
        discarded.starts_with("frontend.") && discarded.contains("expected algorithm statement"),
        "{discarded}"
    );
    fs::write(
        src.join("helper.miz"),
        "import base.boolean; definition let a be Boolean;
        func InvertDef: invert(a) -> Boolean equals a; end;",
    )
    .unwrap();
    let mathematical = load(client, caller).unwrap();
    assert_eq!(lower(&mathematical).unwrap_err(), "boolean.call_target");
    let private = label.replace("terminating algorithm", "private terminating algorithm");
    fs::write(src.join("helper.miz"), private).unwrap();
    assert_eq!(
        load(client, caller).unwrap().references().unwrap_err(),
        "name.private: invert"
    );
    fs::write(src.join("helper.miz"), &label).unwrap();

    let renamed = caller
        .replace(
            "import base.boolean;\nimport .helper;",
            "import .helper as H;  import base.boolean;",
        )
        .replace("invert(b)", "H.invert(b)")
        .replace("saved", "copy");
    let renamed = load(client, &renamed).unwrap();
    let (t, c, f) = lower(&renamed).unwrap();
    let checked = verify(&renamed, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap();
    assert_eq!(checked.results(), child.results());
    let call = renamed
        .references()
        .unwrap()
        .iter()
        .next()
        .unwrap()
        .1
        .site()
        .node();
    assert_eq!(
        child.bind_terminating_label(&renamed, call).unwrap_err(),
        "name.algorithm-label"
    );
    let other = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "ba".repeat(32)
    ))
    .unwrap();
    assert_eq!(
        verify(&renamed, &t, &foundation, &c, &f, other, &[&child]).unwrap_err(),
        "boolean.stale_import"
    );
    let invalid = load(
        client,
        &caller.replace("not result = b", "result = invert(b)"),
    )
    .unwrap();
    assert_eq!(lower(&invalid).unwrap_err(), "boolean.non_executable_call");

    let recursive = caller.replace(
        "const saved := invert(b);",
        "ghost const g := caller(b); const saved := invert(b);",
    );
    let recursive = load(client, &recursive).unwrap();
    assert_eq!(
        recursive.references().unwrap_err(),
        "name.unresolved: caller"
    );

    let relay_id = ModuleId::new(client.package().clone(), ModulePath::new("relay"));
    let relay = load(&relay_id, &caller.replace("caller(", "relay(")).unwrap();
    let (t, c, f) = lower(&relay).unwrap();
    let relay = verify(&relay, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap();
    let nested = caller
        .replace("import .helper;", "import .helper; import .relay;")
        .replace(
            "return saved;",
            "if invert(saved) = true do return relay(invert(saved)); end; return saved;",
        );
    // §§20.1.3, 20.13.5. The same executable roots must see the same
    // arguments in order, independently of the proof state at the join.
    use mizar_core::core_ir::{CoreAlgorithmStmtKind, CoreIr, CoreTermKind};
    let mut projections = Vec::new();
    for (capture, update) in [
        ("ghost var g := b;", "g := relay(invert(g));"),
        (
            "ghost const prior := invert(b); ghost var g := prior;",
            "g := saved;",
        ),
    ] {
        let variant = nested
            .replace("const saved", &format!("{capture} const saved"))
            .replace(
                "if invert",
                &format!("if b = false do {update} end; if invert"),
            );
        let root = load(client, &variant).unwrap();
        let (t, c, f) = lower(&root).unwrap();
        let proof = verify(&root, &t, &foundation, &c, &f, snapshot, &[&child, &relay]).unwrap();
        assert_eq!(proof.results(), [Some(1), Some(0)]);
        let run = BooleanRuntime::stage(&proof, &policy, directory, &cancel).unwrap();
        for b in [false, true] {
            assert_eq!(
                run.run(&proof, &policy, b, None, Some(2), &cancel),
                if b { Err(Depth) } else { Ok(true) }
            );
        }
        assert_eq!(
            run.run(&proof, &policy, true, None, Some(3), &cancel),
            Ok(false)
        );
        let (rust, map) = run.export();
        assert!(
            !map.iter()
                .any(|(_, span)| variant[span.clone()].starts_with("ghost ")
                    || variant[span.clone()].starts_with("g :="))
        );
        projections.push(rust.to_owned());
        fs::remove_file(run.path()).unwrap();
        let mut wrong = f.clone();
        let (_, flow) = wrong.flows.iter_mut().next().unwrap();
        assert!(flow.ghost_effects.ghost_assignment_effects.pop().is_some());
        assert_eq!(
            verify(
                &root,
                &t,
                &foundation,
                &c,
                &wrong,
                snapshot,
                &[&child, &relay]
            )
            .unwrap_err(),
            "boolean.frame"
        );
    }
    assert_eq!(projections[0], projections[1]);
    for sink in [
        "var x := g; return b;",
        "var x := b; x := g; return x;",
        "return g;",
        "return invert(invert(g));",
        "if not invert(g) = true do return b; end; return b;",
        "if b = b do return b; end; if g = b do return b; end; return b;",
    ] {
        let text = caller
            .replace("const saved := invert(b);", "ghost var g := b;")
            .replace("return saved;", sink)
            .replace("not result", "result");
        let root = load(client, &text).unwrap();
        let (t, c, f) = lower(&root).unwrap();
        assert!(f.flows.iter().next().unwrap().1.diagnostics.iter().any(|(_, d)|
            matches!(d.kind, mizar_core::control_flow::ControlFlowDiagnosticKind::GhostIsolationViolation { .. })), "{sink}");
        assert_eq!(
            verify(&root, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap_err(),
            "boolean.frame"
        );
    }
    let entry = load(client, &nested).unwrap();
    let (t, c, f) = lower(&entry).unwrap();
    assert_eq!(
        verify(&entry, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap_err(),
        "boolean.missing_child"
    );
    // A producer cannot erase a required executable call by changing both
    // the declaration and its reconstructed flow.
    let mut erased = core_parts(&c);
    let (_, saved) = erased
        .algorithm_statements
        .iter_mut()
        .find(|(_, s)| matches!(s.kind, CoreAlgorithmStmtKind::Let { .. }))
        .unwrap();
    let CoreAlgorithmStmtKind::Let { ghost, .. } = &mut saved.kind else {
        unreachable!()
    };
    *ghost = true;
    let erased = CoreIr::try_new(erased).unwrap();
    let flow = build_control_flow_ir(&erased);
    assert_eq!(
        verify(
            &entry,
            &t,
            &foundation,
            &erased,
            &flow,
            snapshot,
            &[&child, &relay]
        )
        .unwrap_err(),
        "boolean.invalid_algorithm_association"
    );
    let checked = verify(&entry, &t, &foundation, &c, &f, snapshot, &[&relay, &child]).unwrap();
    assert_eq!(checked.results(), [Some(1), Some(0)]);
    let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
    for (b, depth, expected) in [
        (false, 1, Err(Depth)),
        (false, 2, Ok(true)),
        (true, 2, Err(Depth)),
        (true, 3, Ok(false)),
        (true, 0, Ok(false)),
    ] {
        assert_eq!(
            runtime.run(&checked, &policy, b, None, Some(depth), &cancel),
            expected
        );
    }
    let stopped = CancellationSignal::default();
    stopped.request(CancellationReason::ExplicitRequest);
    assert_eq!(
        runtime.run(&checked, &policy, true, None, None, &stopped),
        Err(Cancelled)
    );
    let again = load(client, &nested).unwrap();
    let (t, c, f) = lower(&again).unwrap();
    let reloaded = verify(&again, &t, &foundation, &c, &f, snapshot, &[&child, &relay]).unwrap();
    assert_eq!(
        reloaded.runtime_context().unwrap().1,
        checked.runtime_context().unwrap().1
    );
    assert_eq!(
        runtime.run(&reloaded, &policy, true, None, None, &cancel),
        Ok(false)
    );
    // Observe the ordinary export independently. Add entry logging only to
    // this host copy. Neither proof nor the isolated runner consumes the log.
    projections.push(runtime.export().0.to_owned());
    for mut rust in projections {
        assert!(!rust.contains("InvertLaw"));
        for i in 0..2 {
            let head = format!("fn child{i}(input: &bool) -> bool {{");
            rust = rust.replace(
                &head,
                &format!(r#"{head} print!("{i}{{}} ", *input as u8);"#),
            );
        }
        rust.push_str(
            "fn main(){ assert!(client::caller(&false)); assert!(!client::caller(&true)); }",
        );
        fs::write(directory.join("host.rs"), rust).unwrap();
        assert!(
            Command::new("rustc")
                .current_dir(directory)
                .args(["--edition=2024", "host.rs"])
                .status()
                .unwrap()
                .success()
        );
        let host = Command::new(directory.join("host")).output().unwrap();
        assert!(host.status.success());
        assert_eq!(host.stdout, b"00 01 01 00 00 11 01 ");
    }
    fs::write(src.join("helper.miz"), helper).unwrap();
    assert_eq!(
        runtime.run(&checked, &policy, true, None, None, &cancel),
        Err(InvalidArtifact)
    );
    assert_eq!(
        verify(&again, &t, &foundation, &c, &f, snapshot, &[&child, &relay]).unwrap_err(),
        "boolean.stale_import"
    );
    fs::remove_file(runtime.path()).unwrap();

    // The caller now sees the current graph. Only the supplied child's
    // source association is obsolete, despite its matching symbol.
    let dep = load(&helper_id, helper).unwrap();
    let (t, c, f) = lower(&dep).unwrap();
    let fresh = verify(&dep, &t, &foundation, &c, &f, snapshot, &[]).unwrap();
    let entry = load(client, caller).unwrap();
    let (t, c, f) = lower(&entry).unwrap();
    assert_eq!(
        verify(&entry, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap_err(),
        "boolean.foreign_child"
    );
    let valid = verify(&entry, &t, &foundation, &c, &f, snapshot, &[&fresh]).unwrap();
    assert_eq!(valid.results(), [Some(1), Some(0)]);

    let assumed = helper.replace("ensures not", "unsafe ensures not");
    let dep = load(&helper_id, &assumed).unwrap();
    let (t, c, f) = lower(&dep).unwrap();
    let untrusted = verify(&dep, &t, &foundation, &c, &f, snapshot, &[]).unwrap();
    let entry = load(client, caller).unwrap();
    let (t, c, f) = lower(&entry).unwrap();
    assert_eq!(
        verify(&entry, &t, &foundation, &c, &f, snapshot, &[&untrusted]).unwrap_err(),
        "boolean.child_assumption"
    );

    let text = caller
        .replace("const saved", "ghost const saved")
        .replace("return saved;", "return b;")
        .replace("not result", "result");
    let entry = load(client, &text).unwrap();
    let (t, c, f) = lower(&entry).unwrap();
    assert_eq!(
        verify(&entry, &t, &foundation, &c, &f, snapshot, &[&untrusted]).unwrap_err(),
        "boolean.child_assumption"
    );

    let partial = include_str!("../../../tests/fixtures/a-bool/partial.miz");
    let dep = load(&helper_id, partial).unwrap();
    let (t, c, f) = lower(&dep).unwrap();
    let positive = verify(&dep, &t, &foundation, &c, &f, snapshot, &[]).unwrap();
    let total = caller
        .replace("invert(b)", "positive(b)")
        .replace("not result", "result");
    let guarded = total.replace(
        "const saved",
        "if b = false do return false; end; const saved",
    );
    for (text, error) in [
        (total.clone(), Some("boolean.e4_failure")),
        (guarded.clone(), None),
        (
            guarded.replace("result = b", "result = false"),
            Some("boolean.e2_postcondition"),
        ),
        (total.replace("terminating algorithm", "algorithm"), None),
    ] {
        let entry = load(client, &text).unwrap();
        let (t, c, f) = lower(&entry).unwrap();
        let result = verify(&entry, &t, &foundation, &c, &f, snapshot, &[&positive]);
        if let Some(error) = error {
            assert_eq!(result.unwrap_err(), error);
            continue;
        }
        let checked = result.unwrap();
        let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
        let expected = if text == guarded {
            Ok(false)
        } else {
            Err(SemanticFailure)
        };
        assert_eq!(
            runtime.run(&checked, &policy, false, None, None, &cancel),
            expected
        );
        assert_eq!(
            runtime.run(&checked, &policy, true, None, None, &cancel),
            Ok(true)
        );
        fs::remove_file(runtime.path()).unwrap();
    }
    // A partial caller still owes every reached ghost call a normal result.
    let erased = total
        .replace("terminating algorithm", "algorithm")
        .replace("const saved", "ghost const saved")
        .replace("return saved;", "return b;");
    for text in [
        erased.clone(),
        erased.replace("positive(b)", "positive(positive(b))"),
        erased.replace(
            "ghost const saved := positive(b);",
            "ghost var g := b; g := positive(g);",
        ),
    ] {
        let root = load(client, &text).unwrap();
        let (t, c, f) = lower(&root).unwrap();
        assert_eq!(
            verify(&root, &t, &foundation, &c, &f, snapshot, &[&positive]).unwrap_err(),
            "boolean.ghost_return"
        );
    }
    let guarded_ghost = erased.replace(
        "ghost const",
        r#"if b = false do fail("no value"); end; ghost const"#,
    );
    let root = load(client, &guarded_ghost).unwrap();
    let (t, c, f) = lower(&root).unwrap();
    assert_eq!(
        verify(&root, &t, &foundation, &c, &f, snapshot, &[]).unwrap_err(),
        "boolean.missing_child"
    );
    let proof = verify(&root, &t, &foundation, &c, &f, snapshot, &[&positive]).unwrap();
    assert_eq!(proof.results(), [None, Some(1)]);
    assert_eq!(proof.dependencies().len(), 1);
    // Exercise a self-dependent ghost call directly at the Kernel boundary,
    // bypassing the source resolver's earlier refusal of recursive names.
    let mut cyclic = core_parts(&c);
    let symbol = cyclic.algorithms.iter().next().unwrap().1.symbol.clone();
    let call = cyclic
        .terms
        .iter_mut()
        .find_map(|(_, t)| match &mut t.kind {
            CoreTermKind::Apply { functor, .. } => Some(functor),
            _ => None,
        })
        .unwrap();
    *call = symbol;
    let cyclic = CoreIr::try_new(cyclic).unwrap();
    let mode = format!("mode:{:?}", foundation.mode());
    let (_, digest) = mizar_resolve::resolved_ast::builtin_tg_interface().unwrap();
    let ordinals = mizar_kernel::checker::check_tg_finite_ordinals(digest).unwrap();
    let (helper_core, helper_flow, _) = positive.program();
    let replay = |core| {
        mizar_kernel::computation::boolean_program_paths(
            core,
            &build_control_flow_ir(core),
            &mode,
            &ordinals,
            &[(helper_core, helper_flow)],
        )
    };
    assert_eq!(replay(&c).unwrap().map(|path| path.0), proof.results());
    assert_eq!(replay(&cyclic).unwrap_err(), "boolean.call_target");
    let run = BooleanRuntime::stage(&proof, &policy, directory, &cancel).unwrap();
    assert!(!run.export().0.contains("child"));
    assert_eq!(
        run.run(&proof, &policy, true, None, Some(1), &cancel),
        Ok(true)
    );
    assert_eq!(
        run.run(&proof, &policy, false, None, Some(1), &cancel),
        Err(SemanticFailure)
    );
    let again = load(client, &guarded_ghost).unwrap();
    let (ta, ca, fa) = lower(&again).unwrap();
    let again = verify(&again, &ta, &foundation, &ca, &fa, snapshot, &[&positive]).unwrap();
    assert_eq!(
        again.runtime_context().unwrap().1,
        proof.runtime_context().unwrap().1
    );
    let restricted = partial.replace("ensures", "requires a = true ensures");
    let dep = load(&helper_id, &restricted).unwrap();
    let (t, c, f) = lower(&dep).unwrap();
    assert_eq!(
        run.run(&proof, &policy, true, None, Some(1), &cancel),
        Err(InvalidArtifact)
    );
    fs::remove_file(run.path()).unwrap();
    let restricted = verify(&dep, &t, &foundation, &c, &f, snapshot, &[]).unwrap();
    let entry = load(client, &erased).unwrap();
    let (t, c, f) = lower(&entry).unwrap();
    assert_eq!(
        verify(&entry, &t, &foundation, &c, &f, snapshot, &[&restricted]).unwrap_err(),
        "boolean.call_precondition"
    );
    let entry = load(client, &total).unwrap();
    let (t, c, f) = lower(&entry).unwrap();
    assert_eq!(
        verify(&entry, &t, &foundation, &c, &f, snapshot, &[&restricted]).unwrap_err(),
        "boolean.call_precondition"
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn checked_boolean_clauses() {
    use mizar_build::cancel::CancellationSignal;
    use mizar_driver::runtime::BooleanRuntime;
    use mizar_proof::policy::VerifierPolicy;
    let (client, src, snapshot, foundation) = boolean_workspace();
    let directory = src.parent().unwrap();
    let helper = ModuleId::new(client.package().clone(), ModulePath::new("helper"));
    let identity = include_str!("../../../tests/fixtures/a-bool/identity.miz")
        .replace("boolean_identity", "accept");
    let source = include_str!("../../../tests/fixtures/a-bool/checked.miz");
    let leaf = load_boolean_module(&src, snapshot, &helper, &identity).unwrap();
    let (lt, lc, lf) = lower_boolean_module(&foundation, &leaf).unwrap();
    let child = verify(&leaf, &lt, &foundation, &lc, &lf, snapshot, &[]).unwrap();
    let resolver = load_boolean_module(&src, snapshot, &client, source).unwrap();
    let (typed, core, flow) = lower_boolean_module(&foundation, &resolver).unwrap();
    let checked = verify(
        &resolver,
        &typed,
        &foundation,
        &core,
        &flow,
        snapshot,
        &[&child],
    )
    .unwrap();
    assert_eq!(checked.results(), [Some(1), Some(1)]);
    let policy = VerifierPolicy::development().with_profile_id("publish");
    let cancel = CancellationSignal::default();
    let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
    let published = runtime
        .publish_computations(&checked, &policy, &cancel)
        .unwrap();
    let call = &checked.boolean_theorems()[0].calls[0];
    let record = checked.derivation(call, true).unwrap();
    assert_eq!(record.calls.len(), 1);
    let clause = checked.import_boolean_clause(0, 0, &record).unwrap();
    assert_eq!(clause.formulas().len(), 3);
    assert!(clause.equalities().contains(&[true, true]));
    assert!(clause.equalities().contains(&[false, false]));
    let retried = runtime
        .publish_computations(&checked, &policy, &cancel)
        .unwrap();
    assert_eq!(published.artifact_hash, retried.artifact_hash);
    let reload = source
        .replace("checked(", "certified(")
        .replace(
            "accept(result)",
            "accept(true), accept(accept(result)), accept(result)",
        )
        .replace(
            "run: mandatory, evidence: true",
            "evidence: true, timeout: 0, run: mandatory, nest: 0",
        );
    let mixed = format!(
        "{reload}theorem Mixed: true = true by Accepted, computation(nest: 1, evidence: true), computation(certified(true), evidence: false, nest: 2);\n"
    );
    let resolver = load_boolean_module(&src, snapshot, &client, &mixed).unwrap();
    let (typed, core, flow) = lower_boolean_module(&foundation, &resolver).unwrap();
    let checked = verify(
        &resolver,
        &typed,
        &foundation,
        &core,
        &flow,
        snapshot,
        &[&child],
    )
    .unwrap();
    let recipe = &core.algorithms().iter().next().unwrap().1.contracts.recipes[0];
    assert_eq!(
        (
            recipe.roots.len(),
            recipe.timeout_ms,
            recipe.nest,
            recipe.evidence
        ),
        (3, Some(0), Some(0), true)
    );
    let proof = checked.boolean_theorems();
    let primitive = &proof[1].primitives[0];
    assert_eq!((primitive.nest, primitive.evidence), (Some(1), true));
    let explicit = &proof[1].calls[0];
    assert_eq!((explicit.nest, explicit.evidence), (Some(2), false));
    let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
    runtime
        .publish_computations(&checked, &policy, &cancel)
        .unwrap();
    let fresh = mizar_proof::claim::evaluate_boolean_claims(&checked, &policy, |c| {
        checked.derivation(c, true)
    })
    .unwrap();
    assert!(fresh.record().proof_evidence);
    let record = checked.derivation(explicit, true).unwrap();
    assert_eq!(record.calls.len(), 4);
    assert_eq!(record.calls[0].0, recipe.roots[0]);
    assert_eq!(record.calls[2].0, recipe.roots[1]);
    assert_eq!(record.calls[3].0, recipe.roots[2]);
    for change in ["swap", "drop", "input", "false"] {
        let mut bad = record.clone();
        match change {
            "swap" => bad.calls.swap(0, 3),
            "drop" => {
                bad.calls.remove(1);
            }
            "input" => bad.calls[1].1 = 0,
            "false" => bad.calls[2].2 = 0,
            _ => unreachable!(),
        }
        assert_eq!(
            checked.import_boolean_clause(1, 0, &bad).unwrap_err(),
            "e5.child"
        );
    }
    let incomplete = mixed.replace("evidence: false, nest: 2", "evidence: false, nest: 1");
    let resolver = load_boolean_module(&src, snapshot, &client, &incomplete).unwrap();
    let (typed, core, flow) = lower_boolean_module(&foundation, &resolver).unwrap();
    let checked = verify(
        &resolver,
        &typed,
        &foundation,
        &core,
        &flow,
        snapshot,
        &[&child],
    )
    .unwrap();
    let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
    assert_eq!(
        runtime
            .publish_computations(&checked, &policy, &cancel)
            .unwrap_err(),
        "computation.execution.Depth"
    );
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn checked_boolean_refusals() {
    let (client, src, snapshot, foundation) = boolean_workspace();
    let helper = ModuleId::new(client.package().clone(), ModulePath::new("helper"));
    let identity = include_str!("../../../tests/fixtures/a-bool/identity.miz")
        .replace("boolean_identity", "accept");
    let source = include_str!("../../../tests/fixtures/a-bool/checked.miz");
    let leaf = load_boolean_module(&src, snapshot, &helper, &identity).unwrap();
    let (lt, lc, lf) = lower_boolean_module(&foundation, &leaf).unwrap();
    let child = verify(&leaf, &lt, &foundation, &lc, &lf, snapshot, &[]).unwrap();
    let load = |text: &str| load_boolean_module(&src, snapshot, &client, text);
    let bad = load(&source.replace("mandatory", "sometimes")).unwrap_err();
    assert!(
        bad.starts_with("frontend.")
            && bad.contains("expected `mandatory`, `optional` or `certificate_only` after `run:`"),
        "{bad}"
    );
    for (text, reason) in [
        (
            source.replace("run: mandatory, ", ""),
            "boolean.missing_run",
        ),
        (
            source.replace("run: mandatory", "run: mandatory, run: optional"),
            "boolean.invalid_option",
        ),
        (
            source.replace("run: mandatory", "run: mandatory, evidence: false"),
            "boolean.invalid_option",
        ),
        (
            source.replace("ensures result", "unsafe ensures result"),
            "boolean.unsafe_mandatory",
        ),
        (
            source.replace("accept(result), ", ""),
            "boolean.expected_application",
        ),
        (
            source.replace(
                "accept(result), run: mandatory",
                "run: mandatory, accept(result)",
            ),
            "boolean.application_after_option",
        ),
        (
            source
                .replace("accept(result)", "accept(saved)")
                .replace("return true;", "const saved := true; return saved;"),
            "algorithms.unsupported_source_types",
        ),
        (
            source
                .replace("accept(result)", "accept(saved)")
                .replace("return true;", "ghost const saved := true; return true;"),
            "algorithms.unsupported_source_types",
        ),
    ] {
        let resolver = load(&text).unwrap();
        assert_eq!(
            lower_boolean_module(&foundation, &resolver).unwrap_err(),
            reason,
            "{text}"
        );
    }
    for (text, reason) in [
        (source.to_owned(), None),
        (
            source.replace("& b = b", "& b = true"),
            Some("boolean.checker_implication"),
        ),
        (
            source.replace("accept(result)", "accept(true)"),
            Some("boolean.checker_implication"),
        ),
        (
            source.replace("accept(result)", "accept(accept(result))"),
            Some("boolean.checker_implication"),
        ),
        (
            source.replace("return true", "return false"),
            Some("boolean.e4_failure"),
        ),
        (
            source.replace("accept(result)", "accept(result), accept(false)"),
            Some("boolean.e4_failure"),
        ),
        (
            source
                .replace("mandatory", "optional")
                .replace("return true", "return false"),
            Some("boolean.e2_postcondition"),
        ),
        (
            source
                .replace("mandatory", "certificate_only")
                .replace("return true", "return false"),
            Some("boolean.e2_postcondition"),
        ),
    ] {
        let resolver = load(&text).unwrap();
        let (t, c, f) = lower_boolean_module(&foundation, &resolver).unwrap();
        let result = verify(&resolver, &t, &foundation, &c, &f, snapshot, &[&child]);
        assert_eq!(result.err().as_deref(), reason, "{text}");
    }
    for (checker, reason) in [
        (
            identity.replace("terminating algorithm", "algorithm"),
            "boolean.checker_target",
        ),
        (
            identity.replace("ensures result = a", "ensures result = result"),
            "boolean.checker_implication",
        ),
        (
            identity.replace("ensures result = a", "requires a = true ensures result = a"),
            "boolean.call_precondition",
        ),
    ] {
        let leaf = load_boolean_module(&src, snapshot, &helper, &checker).unwrap();
        let (lt, lc, lf) = lower_boolean_module(&foundation, &leaf).unwrap();
        let child = verify(&leaf, &lt, &foundation, &lc, &lf, snapshot, &[]).unwrap();
        let resolver = load(&source.replace("return true", "return b")).unwrap();
        let (t, c, f) = lower_boolean_module(&foundation, &resolver).unwrap();
        assert_eq!(
            verify(&resolver, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap_err(),
            reason
        );
    }
    std::fs::remove_dir_all(src.parent().unwrap()).unwrap();
}

#[test]
fn checked_boolean_profiles() {
    use mizar_build::cancel::CancellationSignal;
    use mizar_driver::runtime::{
        BooleanRuntime,
        ExecutionError::{Depth, MandatoryRejection, OptionalRejection},
    };
    use mizar_proof::policy::VerifierPolicy;
    let (client, src, snapshot, foundation) = boolean_workspace();
    let directory = src.parent().unwrap();
    let helper = ModuleId::new(client.package().clone(), ModulePath::new("helper"));
    let identity = include_str!("../../../tests/fixtures/a-bool/identity.miz")
        .replace("boolean_identity", "accept");
    let source = include_str!("../../../tests/fixtures/a-bool/checked.miz");
    let leaf = load_boolean_module(&src, snapshot, &helper, &identity).unwrap();
    let (lt, lc, lf) = lower_boolean_module(&foundation, &leaf).unwrap();
    let child = verify(&leaf, &lt, &foundation, &lc, &lf, snapshot, &[]).unwrap();
    let text = source
        .replace(
            "    ensures result",
            "    ensures b = b by computation(accept(b), run: optional)\n    ensures result",
        )
        .replace(
            "  do\n",
            "    ensures b = b by computation(accept(false), run: certificate_only)\n  do\n",
        )
        .replace("return true;", "return accept(true);");
    let load = |text: &str| load_boolean_module(&src, snapshot, &client, text).unwrap();
    let resolver = load(&text.replace("algorithm checked", "algorithm Verified: checked"));
    let (t, c, f) = lower_boolean_module(&foundation, &resolver).unwrap();
    let checked = verify(&resolver, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap();
    let reader = ModuleId::new(client.package().clone(), ModulePath::new("reader"));
    let citation = load_boolean_module(&src, snapshot, &reader, "import base.boolean; import .client; theorem Via: for x being Boolean holds ex y being Boolean st x = x & y = true & x = x & x = x by Verified;").unwrap();
    let references = citation.references().unwrap();
    let site = references.iter().next().unwrap().1.site().node();
    let [_, (_, result, clauses)] = checked.bind_terminating_label(&citation, site).unwrap();
    let row = c.algorithms().iter().next().unwrap().1;
    assert_eq!(Some(result), row.result.as_ref());
    assert_eq!(clauses.len(), 3);
    assert_eq!(clauses, row.contracts.ensures);
    let cancel = CancellationSignal::default();
    assert_eq!(checked.results(), [Some(1), Some(1)]);
    for enabled in [false, true] {
        let policy = VerifierPolicy::development().with_optional_checks(Some(enabled));
        let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
        let (rust, _) = runtime.export();
        assert_eq!(rust.matches("child0(&true)").count(), 1);
        assert!(!rust.contains("child0(&false)"));
        assert_eq!(
            rust.matches("child0(&*input)").count(),
            usize::from(enabled)
        );
        let result = c
            .algorithms()
            .iter()
            .next()
            .unwrap()
            .1
            .result
            .as_ref()
            .unwrap()
            .var;
        let check = format!("child0(&v{})", result.index());
        assert_eq!(rust.matches(&check).count(), 1);
        if enabled {
            assert!(rust.find(&check).unwrap() < rust.find("child0(&*input)").unwrap());
        }
        for bit in [true, false] {
            let outcome = if !bit && enabled {
                Err(OptionalRejection)
            } else {
                Ok(true)
            };
            assert_eq!(
                runtime.run(&checked, &policy, bit, None, Some(2), &cancel),
                outcome
            );
        }
        let published = runtime.publish_computations(&checked, &policy, &cancel);
        if enabled {
            assert_eq!(
                published.unwrap_err(),
                "computation.execution.OptionalRejection"
            );
        } else {
            published.unwrap();
        }
    }
    let policy = VerifierPolicy::development().with_optional_checks(Some(true));
    let partial = text
        .replace("terminating algorithm", "algorithm")
        .replace("accept(result)", "accept(true), accept(result)")
        .replace("return accept(true);", "return b;");
    // Erasure must preserve checker order and actuals even on rejection.
    let mut exports = Vec::new();
    for variant in [
        partial.clone(),
        partial.replace("return b;", "ghost const prior := accept(b); return b;"),
    ] {
        let resolver = load(&variant);
        let (t, c, f) = lower_boolean_module(&foundation, &resolver).unwrap();
        let checked = verify(&resolver, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap();
        assert_eq!(checked.results(), [None, Some(1)]);
        let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
        assert_eq!(
            runtime.run(&checked, &policy, false, None, None, &cancel),
            Err(MandatoryRejection)
        );
        assert_eq!(
            runtime.run(&checked, &policy, true, None, None, &cancel),
            Ok(true)
        );
        assert_eq!(
            runtime
                .publish_computations(&checked, &policy, &cancel)
                .unwrap_err(),
            "computation.execution.MandatoryRejection"
        );
        let call = &checked.boolean_theorems()[0].calls[0];
        let record = checked.derivation(call, false).unwrap();
        let roots = &c.algorithms().iter().next().unwrap().1.contracts.recipes[1].roots;
        assert_eq!(record.calls, [(roots[0], 1, 1), (roots[1], 0, 0)]);
        assert_eq!(
            checked.import_boolean_clause(0, 0, &record).unwrap_err(),
            "e5.transition"
        );
        exports.push(runtime.export().0.to_owned());
    }
    assert_eq!(exports[0], exports[1]);
    // Erasing an entire ghost call still requires its mandatory acceptance.
    let resolver = load(&partial);
    let (t, c, f) = lower_boolean_module(&foundation, &resolver).unwrap();
    let checked = verify(&resolver, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap();
    let witness = identity
        .replace(
            "import base.boolean;",
            "import base.boolean; import .client;",
        )
        .replace("algorithm accept", "algorithm observe")
        .replace("return a;", "ghost const prior := checked(a); return a;");
    for (variant, reason) in [
        (witness.replace("checked(a)", "checked(true)"), None),
        (witness, Some("boolean.ghost_return")),
    ] {
        let ghost = load_boolean_module(&src, snapshot, &reader, &variant).unwrap();
        let (t, c, f) = lower_boolean_module(&foundation, &ghost).unwrap();
        let result = verify(&ghost, &t, &foundation, &c, &f, snapshot, &[&checked]);
        assert_eq!(result.err().as_deref(), reason, "{variant}");
    }
    for mode in ["optional", "certificate_only"] {
        let unsafe_source = source
            .replace("ensures result", "unsafe ensures result")
            .replace("mandatory", mode);
        let resolver = load(&unsafe_source);
        let (t, c, f) = lower_boolean_module(&foundation, &resolver).unwrap();
        let checked = verify(&resolver, &t, &foundation, &c, &f, snapshot, &[&child]).unwrap();
        let [site] = checked.assumptions() else {
            panic!("missing assumption")
        };
        assert!(unsafe_source[site.start..site.end].starts_with("unsafe ensures"));
        let call = &checked.boolean_theorems()[0].calls[0];
        let record = checked.derivation(call, true).unwrap();
        assert_eq!(
            checked.import_boolean_clause(0, 0, &record).unwrap_err(),
            "e5.assumption"
        );
    }
    // The attached cap must cover the checker's own imported child.
    let relay_id = ModuleId::new(client.package().clone(), ModulePath::new("relay"));
    let relay_text = identity
        .replace(
            "import base.boolean;",
            "import base.boolean; import .helper;",
        )
        .replace("algorithm accept", "algorithm relay")
        .replace("return a;", "return accept(a);");
    let relay = load_boolean_module(&src, snapshot, &relay_id, &relay_text).unwrap();
    let (rt, rc, rf) = lower_boolean_module(&foundation, &relay).unwrap();
    let relay = verify(&relay, &rt, &foundation, &rc, &rf, snapshot, &[&child]).unwrap();
    for limit in [1, 2] {
        let nested = source
            .replace(".helper;", ".helper; import .relay;")
            .replace("accept(result)", "relay(accept(true)), relay(result)")
            .replace("run: mandatory", &format!("nest: {limit}, run: mandatory"));
        let resolver = load(&nested);
        let (t, c, f) = lower_boolean_module(&foundation, &resolver).unwrap();
        let checked = verify(
            &resolver,
            &t,
            &foundation,
            &c,
            &f,
            snapshot,
            &[&relay, &child],
        )
        .unwrap();
        let runtime = BooleanRuntime::stage(&checked, &policy, directory, &cancel).unwrap();
        assert_eq!(
            runtime.run(&checked, &policy, true, None, Some(2), &cancel),
            Err(Depth)
        );
        let outcome = runtime.publish_computations(&checked, &policy, &cancel);
        if limit == 1 {
            assert_eq!(outcome.unwrap_err(), "computation.execution.Depth");
        } else {
            outcome.unwrap();
            use mizar_proof::claim::{evaluate_boolean_claims, source_claim_identity};
            let claims =
                evaluate_boolean_claims(&checked, &policy, |call| checked.derivation(call, true))
                    .unwrap();
            let guarantee = |core: &mizar_core::core_ir::CoreIr| {
                format!(
                    "e2:{}",
                    source_claim_identity(&core.algorithms().iter().next().unwrap().1.symbol)
                )
            };
            let guarantees: Vec<_> = claims
                .record()
                .records
                .iter()
                .filter(|r| r.identity.starts_with("e2:"))
                .collect();
            assert_eq!(guarantees.len(), 2);
            let root = guarantees
                .iter()
                .find(|r| r.identity == guarantee(&c))
                .unwrap();
            assert!(root.dependencies.contains(&guarantee(&rc)));
            assert!(!guarantees.iter().any(|r| r.identity == guarantee(&lc)));
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
