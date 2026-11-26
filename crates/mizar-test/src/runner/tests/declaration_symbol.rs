#[test]
fn task258b5c_frozen_surface_profile_hashes_are_exact() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let config = DiscoveryConfig {
        workspace_root: workspace_root.clone(),
        tests_root: workspace_root.join("tests"),
        manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
        profile: TestProfile::Fast,
        validation_mode: ValidationMode::Metadata,
    };
    let plan = build_test_plan(&config).expect("Task 258B5C repository plan");
    let ids = [
        "fail_resolve_proof_label_inner_to_outer_confinement_001",
        "fail_resolve_proof_label_sibling_confinement_001",
    ];
    let hashes = ids.map(|id| {
        let (ordinal, case) = plan
            .cases
            .iter()
            .enumerate()
            .find(|(_, case)| case.id.0 == id)
            .expect("exact Task 258B5C case");
        let output = run_frontend(&workspace_root, case, ordinal).expect("B5C frontend");
        assert!(output.diagnostics.is_empty());
        let ast = output.ast.as_ref().expect("B5C Surface AST");
        super::declaration_symbol::proof_label_dense_profile_hash_for_test(ast)
    });
    assert_eq!(hashes, [0x05f4_763c_ffe3_248b, 0x1226_7d7f_52fa_e5a8]);
}

#[test]
fn task258b5c_every_input_projection_reference_and_result_mutation_fails_closed() {
    use super::declaration_symbol::ProofLabelConfinementMutation as Mutation;

    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let config = DiscoveryConfig {
        workspace_root: workspace_root.clone(),
        tests_root: workspace_root.join("tests"),
        manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
        profile: TestProfile::Fast,
        validation_mode: ValidationMode::Metadata,
    };
    let plan = build_test_plan(&config).expect("Task 258B5C repository plan");
    let (ordinal, case) = plan
        .cases
        .iter()
        .enumerate()
        .find(|(_, case)| {
            case.id.0 == "fail_resolve_proof_label_inner_to_outer_confinement_001"
        })
        .expect("exact Task 258B5C case");
    let output = run_frontend(&workspace_root, case, ordinal).expect("B5C frontend");
    assert!(output.diagnostics.is_empty());
    let ast = output.ast.as_ref().expect("B5C Surface AST");
    let resolver = resolver_symbol_collection(&workspace_root, case, ast);
    assert!(resolver.detail_keys.is_empty());

    let allocator = InMemorySessionIdAllocator::new();
    let _ = allocator
        .next_source_id(snapshot_id(0xf0))
        .expect("reserved source id");
    let foreign_source = allocator
        .next_source_id(snapshot_id(0xf1))
        .expect("foreign source id");

    let detail = |mutation| {
        super::declaration_symbol::proof_label_confinement_detail_with_mutation_for_test(
            &output.source_text,
            ast,
            &resolver.module,
            &resolver.env,
            foreign_source,
            mutation,
        )
    };
    assert_eq!(
        detail(Mutation::None),
        Some("declaration_symbol.label.proof_scope_confinement")
    );

    let mutations = [
        Mutation::EnvironmentModule,
        Mutation::SymbolCount,
        Mutation::LabelCount,
        Mutation::DefinitionCount,
        Mutation::NoContribution,
        Mutation::MultipleContributions,
        Mutation::ImportCount,
        Mutation::ContributionId,
        Mutation::ContributionImported,
        Mutation::ContributionSummary,
        Mutation::ContributionBuiltin,
        Mutation::ContributionModule,
        Mutation::ContributionSource,
        Mutation::ProjectionExtra,
        Mutation::ProjectionOriginPath,
        Mutation::ProjectionModule,
        Mutation::ProjectionNamespace,
        Mutation::ProjectionSpelling,
        Mutation::ProjectionKind,
        Mutation::ProjectionVisibility,
        Mutation::ProjectionExportStatus,
        Mutation::ProjectionRange,
        Mutation::ProjectionOriginSource,
        Mutation::ProjectionOriginModule,
        Mutation::ProjectionOriginAnchor,
        Mutation::ProjectionOriginStructuralPath,
        Mutation::ProjectionOriginRecovered,
        Mutation::ProjectionContribution,
        Mutation::ProjectionVisibleOrdinal,
        Mutation::ProjectionScope,
        Mutation::ProjectionImported,
        Mutation::ReferenceExtra,
        Mutation::ReferenceNode,
        Mutation::ReferenceRange,
        Mutation::ReferenceSpelling,
        Mutation::ReferenceOriginSource,
        Mutation::ReferenceOriginModule,
        Mutation::ReferenceOriginAnchor,
        Mutation::ReferenceOriginStructuralPath,
        Mutation::ReferenceOriginRecovered,
        Mutation::ReferenceOrdinal,
        Mutation::ReferenceExpectation,
        Mutation::ReferenceScope,
        Mutation::ReferenceQualified,
        Mutation::ReferenceFailedNamespace,
        Mutation::ResultResolved,
        Mutation::ResultAmbiguous,
        Mutation::ResultExtraReference,
        Mutation::ResultDiagnostic,
        Mutation::ResultId,
        Mutation::ResultIndexCount,
        Mutation::ResultTableCount,
        Mutation::ResultHasUnresolved,
        Mutation::ResultIndexOriginPath,
        Mutation::ResultIndexKind,
        Mutation::ResultIndexVisibility,
        Mutation::ResultIndexExportStatus,
        Mutation::ResultIndexNamespace,
        Mutation::ResultIndexSpelling,
        Mutation::ResultIndexOrigin,
        Mutation::ResultIndexContribution,
        Mutation::ResultIndexRecovery,
        Mutation::ResultTableSite,
        Mutation::ResultTableOrigin,
        Mutation::ResultTableRecovery,
        Mutation::ResultUnresolvedSpelling,
        Mutation::ResultUnresolvedRange,
        Mutation::ResultUnresolvedExpectation,
    ];
    for mutation in mutations {
        assert_eq!(
            detail(mutation),
            Some("declaration_symbol.label.proof_scope_input"),
            "{mutation:?} must fail closed"
        );
    }
}

#[test]
fn task258b5c_exact_cases_replay_and_reverse_order_without_disturbing_existing_cases() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let config = DiscoveryConfig {
        workspace_root: workspace_root.clone(),
        tests_root: workspace_root.join("tests"),
        manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
        profile: TestProfile::Fast,
        validation_mode: ValidationMode::Metadata,
    };
    let plan = build_test_plan(&config).expect("Task 258B5C repository plan");
    let active = super::active_declaration_symbol_cases(&plan)
        .enumerate()
        .collect::<Vec<_>>();
    assert_eq!(active.len(), 13);

    let run = |entries: &[(usize, &crate::harness::TestCase)]| {
        entries
            .iter()
            .map(|(ordinal, case)| {
                super::declaration_symbol::run_declaration_symbol_case(
                    &workspace_root,
                    case,
                    *ordinal,
                )
            })
            .collect::<Vec<_>>()
    };
    let first = run(&active);
    assert!(
        first
            .iter()
            .all(|result| result.status == super::DeclarationSymbolCaseStatus::Passed)
    );
    let b5c = first
        .iter()
        .filter(|result| result.id.0.contains("proof_label_"))
        .collect::<Vec<_>>();
    assert_eq!(b5c.len(), 2);
    for result in b5c {
        assert_eq!(
            result.actual_detail_keys,
            ["declaration_symbol.label.proof_scope_confinement"]
        );
        assert!(result.actual_payload_keys.is_empty());
    }

    assert_eq!(run(&active), first, "same-order replay must be identical");
    let mut reversed_entries = active.clone();
    reversed_entries.reverse();
    let mut reversed = run(&reversed_entries);
    reversed.reverse();
    assert_eq!(
        reversed, first,
        "execution order must not affect any active declaration-symbol case"
    );
}

#[test]
fn task258b5c_source_and_normal_ast_select_the_route_but_expectations_do_not() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let config = DiscoveryConfig {
        workspace_root: workspace_root.clone(),
        tests_root: workspace_root.join("tests"),
        manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
        profile: TestProfile::Fast,
        validation_mode: ValidationMode::Metadata,
    };
    let plan = build_test_plan(&config).expect("Task 258B5C repository plan");
    let active = super::active_declaration_symbol_cases(&plan)
        .enumerate()
        .collect::<Vec<_>>();
    let (b5c_ordinal, b5c_case) = active
        .iter()
        .copied()
        .find(|(_, case)| {
            case.id.0 == "fail_resolve_proof_label_inner_to_outer_confinement_001"
        })
        .expect("exact Task 258B5C case");
    let (sibling_ordinal, sibling_case) = active
        .iter()
        .copied()
        .find(|(_, case)| case.id.0 == "fail_resolve_proof_label_sibling_confinement_001")
        .expect("exact sibling Task 258B5C case");
    let (other_ordinal, other_case) = active
        .iter()
        .copied()
        .find(|(_, case)| !case.id.0.contains("proof_label_"))
        .expect("existing declaration-symbol control case");

    let output = run_frontend(&workspace_root, b5c_case, b5c_ordinal).expect("B5C frontend");
    let ast = output.ast.as_ref().expect("B5C Surface AST");
    let sibling_output =
        run_frontend(&workspace_root, sibling_case, sibling_ordinal).expect("sibling B5C frontend");
    let sibling_ast = sibling_output
        .ast
        .as_ref()
        .expect("sibling B5C Surface AST");
    assert!(
        super::declaration_symbol::proof_label_confinement_profile_for_test(
            &output.source_text,
            ast
        )
    );
    assert!(
        super::declaration_symbol::proof_label_confinement_profile_for_test(
            &sibling_output.source_text,
            sibling_ast
        )
    );
    assert!(
        !super::declaration_symbol::proof_label_confinement_profile_for_test(
            &output.source_text,
            sibling_ast
        ),
        "exact inner source must reject the exact sibling AST"
    );
    assert!(
        !super::declaration_symbol::proof_label_confinement_profile_for_test(
            &sibling_output.source_text,
            ast
        ),
        "exact sibling source must reject the exact inner AST"
    );
    let mut changed_source = output.source_text.to_string();
    changed_source.push('\n');
    assert!(
        !super::declaration_symbol::proof_label_confinement_profile_for_test(
            &changed_source,
            ast
        )
    );

    let mut mutated_expectation = b5c_case.clone();
    mutated_expectation.expectation.stable_detail_key =
        Some("copied.expectation.must.not.select".to_owned());
    mutated_expectation.expectation.diagnostic_payloads =
        vec!["copied.expectation.must.not.select".to_owned()];
    mutated_expectation.expectation.spec_refs.clear();
    mutated_expectation.expectation.tags.clear();
    mutated_expectation.expectation.rejection_reason =
        Some("copied_expectation_must_not_select".to_owned());
    let result = super::declaration_symbol::run_declaration_symbol_case(
        &workspace_root,
        &mutated_expectation,
        b5c_ordinal,
    );
    assert_eq!(
        result.actual_detail_keys,
        ["declaration_symbol.label.proof_scope_confinement"]
    );
    assert_eq!(result.status, super::DeclarationSymbolCaseStatus::Failed);

    let mut copied_expectation = other_case.clone();
    copied_expectation.expectation = b5c_case.expectation.clone();
    let result = super::declaration_symbol::run_declaration_symbol_case(
        &workspace_root,
        &copied_expectation,
        other_ordinal,
    );
    assert_ne!(
        result.actual_detail_keys,
        ["declaration_symbol.label.proof_scope_confinement"]
    );

    let mut public_code = b5c_case.clone();
    public_code.expectation.diagnostic_codes =
        vec!["E-UNSPECIFIED-PROOF-LABEL-SCOPE".to_owned()];
    let result = super::declaration_symbol::run_declaration_symbol_case(
        &workspace_root,
        &public_code,
        b5c_ordinal,
    );
    assert_eq!(
        result.actual_detail_keys,
        ["declaration_symbol.label.proof_scope_input"]
    );
    assert!(result.actual_payload_keys.is_empty());
}

fn step5c6_plan() -> (std::path::PathBuf, crate::harness::TestPlan) {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf();
    let config = DiscoveryConfig {
        workspace_root: workspace_root.clone(),
        tests_root: workspace_root.join("tests"),
        manifest_path: workspace_root.join("tests/coverage/spec_trace.toml"),
        profile: TestProfile::Fast,
        validation_mode: ValidationMode::Metadata,
    };
    (
        workspace_root,
        build_test_plan(&config).expect("Step 5C.6 plan"),
    )
}

#[test]
fn step5c6_four_module_cases_have_exact_outcomes_and_keys() {
    let (workspace_root, plan) = step5c6_plan();
    let expected = [
        (
            "fail_declaration_symbol_import_duplicate_alias_001",
            ["modules.import.duplicate_alias"].as_slice(),
        ),
        ("pass_declaration_symbol_branch_import_form_001", [].as_slice()),
        (
            "fail_declaration_symbol_import_unknown_module_001",
            ["modules.import.unknown_module"].as_slice(),
        ),
        (
            "pass_declaration_symbol_private_theorem_visibility_001",
            [].as_slice(),
        ),
    ];
    for (id, detail_keys) in expected {
        let (ordinal, case) = super::active_declaration_symbol_cases(&plan)
            .enumerate()
            .find(|(_, case)| case.id.0 == id)
            .expect("active Step 5C.6 case");
        let result = super::declaration_symbol::run_declaration_symbol_case(
            &workspace_root,
            case,
            ordinal,
        );
        assert_eq!(result.status, super::DeclarationSymbolCaseStatus::Passed, "{id}");
        assert_eq!(result.actual_detail_keys, detail_keys, "{id}");
    }
}

#[test]
fn step5c6_admission_rejects_metadata_drift_and_keeps_three_alias_rows_outside_declaration_stage() {
    use crate::expectation::{ExpectedOutcome, PipelinePhase};

    let (workspace_root, plan) = step5c6_plan();
    let original = plan
        .cases
        .iter()
        .find(|case| case.id.0 == "pass_declaration_symbol_branch_import_form_001")
        .expect("branch-import admission")
        .clone();
    assert!(super::is_active_declaration_symbol(&original));

    let mut missing_tag = original.clone();
    missing_tag.expectation.tags.clear();
    let mut extra_tag = original.clone();
    extra_tag.expectation.tags.push("extra".to_owned());
    let mut changed_id = original.clone();
    changed_id.id.0.push_str("_changed");
    let mut changed_path = original.clone();
    changed_path.source_path = workspace_root.join("tests/miz/pass/resolve/not-this-case.miz");
    let mut changed_outcome = original.clone();
    changed_outcome.expectation.expected_outcome = ExpectedOutcome::Fail;
    let mut changed_phase = original.clone();
    changed_phase.expectation.expected_phase = Some(PipelinePhase::TypeCheck);
    let mut changed_key = original.clone();
    changed_key.expectation.stable_detail_key = Some("modules.import.wrong_key".to_owned());
    for (label, case) in [
        ("missing tag", missing_tag),
        ("extra tag", extra_tag),
        ("changed id", changed_id.clone()),
        ("changed path", changed_path),
        ("changed outcome", changed_outcome),
        ("changed phase", changed_phase),
        ("changed key", changed_key),
    ] {
        assert!(!super::is_active_declaration_symbol(&case), "{label}");
    }
    let mut invalid_plan = plan.clone();
    invalid_plan.cases.push(changed_id);
    assert!(
        super::validate_active_declaration_symbol_tags(&workspace_root, &invalid_plan)
            .iter()
            .any(|diagnostic| diagnostic
                .detail_key
                .ends_with("pass_declaration_symbol_branch_import_form_001_changed"))
    );

    let alias_ids = [
        "pass_type_elaboration_antonym_predicate_001",
        "pass_type_elaboration_synonym_functor_001",
        "fail_type_elaboration_synonym_loci_mismatch_001",
    ];
    for id in alias_ids {
        let case = plan.cases.iter().find(|case| case.id.0 == id).expect("alias case");
        assert!(!super::is_active_declaration_symbol(case), "{id} is outside declaration stage");
    }
}

#[test]
fn step5c6_import_candidates_preserve_alias_branch_provenance_and_reject_recovery() {
    let (workspace_root, plan) = step5c6_plan();
    let run = |id: &str| {
        let (ordinal, case) = plan
            .cases
            .iter()
            .enumerate()
            .find(|(_, case)| case.id.0 == id)
            .expect("candidate source case");
        run_frontend(&workspace_root, case, ordinal).expect("frontend output")
    };

    let branch = run("pass_declaration_symbol_branch_import_form_001");
    let branch_ast = branch.ast.as_ref().expect("branch AST");
    let branch_candidates = mizar_resolve::imports::ImportPathCandidate::from_surface_ast(branch_ast)
        .expect("branch candidates");
    assert_eq!(branch_candidates.len(), 1);
    let candidate = &branch_candidates[0];
    assert_eq!(candidate.components(), ["parser", "type_fixtures"]);
    assert_eq!(candidate.branch_base_range().unwrap().start, 7);
    assert_eq!(candidate.branch_base_range().unwrap().end, 13);
    assert_eq!(candidate.branch_member_range().unwrap().start, 15);
    assert_eq!(candidate.branch_member_range().unwrap().end, 28);
    let mut fixture_case = plan.cases[0].clone();
    fixture_case.source_path = workspace_root.join("crates/mizar-test/tests/testdata/parser/type_fixtures.miz");
    let fixture = run_frontend(&workspace_root, &fixture_case, 9001).expect("fixture frontend");
    assert!(fixture.diagnostics.is_empty());
    let fixture_ast = fixture.ast.as_ref().expect("fixture AST");
    let fixture_env = resolver_symbol_collection(&workspace_root, &fixture_case, fixture_ast).env;
    assert!(fixture_env.symbols().iter().any(|entry| {
        entry.primary_spelling() == "X divides Y"
            && entry.kind() == mizar_resolve::env::SymbolKind::Predicate
            && entry.visibility() == mizar_resolve::env::Visibility::Public
            && entry.export_status() == mizar_resolve::env::ExportStatus::Exported
            && entry.notation_spelling() == Some("X divides Y")
    }));

    let aliases = run("fail_declaration_symbol_import_duplicate_alias_001");
    let aliases_ast = aliases.ast.as_ref().expect("alias AST");
    let alias_candidates = mizar_resolve::imports::ImportPathCandidate::from_surface_ast(aliases_ast)
        .expect("alias candidates");
    assert_eq!(alias_candidates.len(), 2);
    assert_eq!((alias_candidates[0].alias(), alias_candidates[1].alias()), (Some("dupx"), Some("dupx")));
    let first_alias = aliases.source_text.find("dupx").expect("first alias");
    let second_alias = aliases.source_text[first_alias + 4..]
        .find("dupx")
        .map(|offset| first_alias + 4 + offset)
        .expect("second alias");
    assert_eq!((alias_candidates[0].alias_range().unwrap().start, alias_candidates[1].alias_range().unwrap().start), (first_alias, second_alias));
    assert_eq!((alias_candidates[0].alias_range().unwrap().end, alias_candidates[1].alias_range().unwrap().end), (first_alias + 4, second_alias + 4));
    assert_eq!((alias_candidates[0].ordinal(), alias_candidates[1].ordinal()), (0, 1));

    let recovered_ast = rebuild_surface_ast_recovering_first_token_in_kind(
        branch_ast,
        mizar_syntax::SurfaceNodeKind::ImportItem,
    );
    assert!(recovered_ast.node_views().any(|node| node.is_recovered()));
    assert!(
        mizar_resolve::imports::ImportPathCandidate::from_surface_ast(&recovered_ast).is_none(),
        "recovered import syntax must not reach module resolution"
    );
}

#[test]
fn private_theorem_source_occurrences_keep_quantifiers_and_proof_lets_separate() {
    use mizar_resolve::names::{
        SourceVariableBindingKind as BindingKind, SourceVariableReferenceKind as ReferenceKind,
        SourceVariableScopeError, SourceVariableScopeInput, SourceVariableScopeResolver,
    };
    use mizar_syntax::SurfaceNodeKind;

    let (workspace_root, plan) = step5c6_plan();
    let (ordinal, case) = plan
        .cases
        .iter()
        .enumerate()
        .find(|(_, case)| case.id.0 == "pass_declaration_symbol_private_theorem_visibility_001")
        .expect("private theorem fixture");
    let output = run_frontend(&workspace_root, case, ordinal).expect("private theorem frontend");
    assert!(output.diagnostics.is_empty());
    let ast = output.ast.as_ref().expect("private theorem AST");
    let resolver = resolver_symbol_collection(&workspace_root, case, ast);
    assert!(resolver.detail_keys.is_empty());
    let scope = SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
        ast,
        &resolver.module,
        &resolver.env,
    ))
    .expect("two theorem variable occurrences");
    let theorems = surface_nodes_with_kind(ast, SurfaceNodeKind::TheoremItem);
    let proofs = surface_nodes_with_kind(ast, SurfaceNodeKind::ProofBlock);
    assert_eq!(theorems.len(), 2);
    assert_eq!(proofs.len(), 2);
    let mut identities = Vec::new();
    let mut scopes = Vec::new();
    for (_, theorem) in theorems {
        let proof = proofs
            .iter()
            .find(|(_, proof)| {
                theorem.range.start <= proof.range.start && proof.range.end <= theorem.range.end
            })
            .expect("theorem's own proof")
            .1;
        let inside = |start| theorem.range.start <= start && start < theorem.range.end;
        let bindings = scope
            .bindings()
            .iter()
            .filter(|binding| binding.spelling() == "X" && inside(binding.range().start))
            .collect::<Vec<_>>();
        let quantifier = bindings
            .iter()
            .copied()
            .find(|binding| binding.kind() == BindingKind::Quantifier)
            .expect("own quantified X");
        let local = bindings
            .iter()
            .copied()
            .find(|binding| binding.kind() == BindingKind::Let)
            .expect("own proof-local X");
        assert_eq!(bindings.len(), 2);
        assert!(quantifier.range().end <= proof.range.start);
        assert!(proof.range.start <= local.range().start && local.range().end <= proof.range.end);
        assert_ne!(quantifier.id(), local.id());
        let mut formula_uses = 0;
        let mut proof_uses = 0;
        for reference in scope.references().iter().filter(|reference| {
            reference.kind() == ReferenceKind::Term
                && reference.spelling() == "X"
                && inside(reference.range().start)
        }) {
            if reference.range().start < proof.range.start {
                assert_eq!(reference.binding(), quantifier.id());
                formula_uses += 1;
            } else {
                assert!(reference.range().end <= proof.range.end);
                assert_eq!(reference.binding(), local.id());
                proof_uses += 1;
            }
        }
        assert!(formula_uses > 0, "quantified X must be referenced");
        assert!(proof_uses > 0, "proof-local X must be referenced");
        identities.extend([quantifier.id(), local.id()]);
        scopes.extend([quantifier.scope().clone(), local.scope().clone()]);
    }
    identities.sort();
    identities.dedup();
    assert_eq!(identities.len(), 4, "sibling theorems must not share bindings");

    scopes.sort();
    scopes.dedup();
    assert_eq!(scopes.len(), 4, "distinct lexical boundaries must not share paths");

    let scratch = std::env::temp_dir().join(format!(
        "mizar-private-scope-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&scratch).expect("fresh scope workspace");
    let mut probe = case.clone();
    probe.source_path = scratch.join("private_scope.miz");
    let source = output.source_text.as_ref();
    let split = source.find("theorem UsePriv1:").expect("second theorem");
    let mutated = format!(
        "{}{}",
        &source[..split],
        source[split..].replacen("let X be set;", "let Y be set;", 1)
    );
    assert_ne!(mutated, source);
    std::fs::write(&probe.source_path, mutated).expect("write scope probe");
    let changed = run_frontend(&scratch, &probe, ordinal).expect("scope probe frontend");
    assert!(changed.diagnostics.is_empty());
    let changed_ast = changed.ast.as_ref().expect("scope probe AST");
    let changed_resolver = resolver_symbol_collection(&scratch, &probe, changed_ast);
    assert!(changed_resolver.detail_keys.is_empty());
    assert_eq!(
        SourceVariableScopeResolver::resolve_occurrences(SourceVariableScopeInput::new(
            changed_ast,
            &changed_resolver.module,
            &changed_resolver.env,
        )),
        Err(SourceVariableScopeError::UnresolvedReference)
    );
    std::fs::remove_file(&probe.source_path).expect("remove scope probe");
    std::fs::remove_dir(&scratch).expect("remove scope workspace");
}

#[test]
fn step5c6_fixture_absence_and_private_citation_boundaries_fail_closed() {
    use mizar_resolve::env::{ExportStatus, SymbolEntry, SymbolEnv, SymbolIndex, Visibility};
    use mizar_resolve::resolved_ast::{ModuleId, SemanticOrigin};
    use mizar_session::{ModulePath, PackageId};

    let (workspace_root, plan) = step5c6_plan();
    let scratch = std::env::temp_dir().join(format!(
        "mizar-step5c6-citation-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
    ));
    std::fs::create_dir(&scratch).expect("fresh citation workspace");
    let branch = plan.cases.iter().find(|case| {
        case.id.0 == "pass_declaration_symbol_branch_import_form_001"
    }).expect("branch import case");
    let missing_fixture = super::declaration_symbol::run_declaration_symbol_case(&scratch, branch, 9002);
    assert_eq!(missing_fixture.status, super::DeclarationSymbolCaseStatus::Failed);
    assert_eq!(missing_fixture.actual_detail_keys, ["declaration_symbol.module_semantics.input"]);
    let (ordinal, case) = plan
        .cases
        .iter()
        .enumerate()
        .find(|(_, case)| case.id.0 == "pass_declaration_symbol_private_theorem_visibility_001")
        .expect("private theorem case");
    let output = run_frontend(&workspace_root, case, ordinal).expect("private theorem frontend");
    let ast = output.ast.as_ref().expect("private theorem AST");
    let resolver = resolver_symbol_collection(&workspace_root, case, ast);
    let private = resolver
        .env
        .symbols()
        .iter()
        .find(|entry| entry.primary_spelling() == "PrivT1")
        .expect("private theorem symbol");
    assert_eq!(private.visibility(), Visibility::Private);
    assert_eq!(private.export_status(), ExportStatus::LocalOnly);
    assert_eq!(private.origin().source_id(), ast.source_id);
    assert_eq!(private.origin().module_id(), &resolver.module);
    let reference_start = surface_nodes_with_kind(ast, mizar_syntax::SurfaceNodeKind::Reference)
        .first()
        .expect("private citation")
        .1
        .range
        .start;
    assert!(matches!(private.origin().anchor(), mizar_session::SourceAnchor::Range(range) if range.end < reference_start));
    let rebuild_env = |visibility, export_status, origin: SemanticOrigin| {
        let mut symbols = SymbolIndex::new();
        for entry in resolver.env.symbols().iter() {
            let is_private = entry.primary_spelling() == "PrivT1";
            symbols.insert(
                SymbolEntry::new(
                    entry.symbol().clone(),
                    entry.kind(),
                    entry.namespace().clone(),
                    entry.primary_spelling(),
                    if is_private { origin.clone() } else { entry.origin().clone() },
                    entry.contribution(),
                )
                .with_visibility(if is_private { visibility } else { entry.visibility() })
                .with_export_status(if is_private { export_status } else { entry.export_status() }),
            );
        }
        let mut indexes = super::import_fixtures::clone_symbol_env_indexes(&resolver.env);
        indexes.symbols = symbols;
        SymbolEnv::new(resolver.module.clone(), indexes)
    };
    let public_env = rebuild_env(Visibility::Public, ExportStatus::LocalOnly, private.origin().clone());
    assert!(!super::declaration_symbol::private_theorem_is_valid(
        ast, &resolver.module, &resolver.shells, &public_env,
    ));
    let exported_env = rebuild_env(Visibility::Private, ExportStatus::Exported, private.origin().clone());
    assert!(!super::declaration_symbol::private_theorem_is_valid(
        ast, &resolver.module, &resolver.shells, &exported_env,
    ));
    let foreign_module = ModuleId::new(PackageId::new("foreign"), ModulePath::new("foreign.module"));
    let foreign_origin = SemanticOrigin::new(
        private.origin().source_id(),
        foreign_module,
        private.origin().anchor().clone(),
        private.origin().structural_path().to_vec(),
    );
    let foreign_env = rebuild_env(Visibility::Private, ExportStatus::LocalOnly, foreign_origin);
    assert!(!super::declaration_symbol::private_theorem_is_valid(
        ast, &resolver.module, &resolver.shells, &foreign_env,
    ));

    let control = rebuild_env(Visibility::Private, ExportStatus::LocalOnly, private.origin().clone());
    assert!(super::declaration_symbol::private_theorem_is_valid(
        ast, &resolver.module, &resolver.shells, &control,
    ));
    let foreign_container = SymbolEnv::new(
        ModuleId::new(PackageId::new("foreign"), ModulePath::new("foreign")),
        super::import_fixtures::clone_symbol_env_indexes(&resolver.env),
    );
    assert!(!super::declaration_symbol::private_theorem_is_valid(
        ast, &resolver.module, &resolver.shells, &foreign_container,
    ));

    let mut probe = case.clone();
    probe.source_path = scratch.join("citation.miz");
    let source = output.source_text.to_string();
    let split = source.find("theorem UsePriv1:").expect("later theorem");
    for (text, expected) in [
        (source.clone(), true),
        (source.replace("by PrivT1", "by Other1"), false),
        (source.replace("  thus X = X by PrivT1;", "  PrivT1: X = X;\n  thus X = X by PrivT1;"), false),
        (format!("{}\n{}", &source[split..], &source[..split]), false),
    ] {
        std::fs::write(&probe.source_path, text).expect("private citation probe");
        let frontend = run_frontend(&scratch, &probe, ordinal).expect("probe frontend");
        assert!(frontend.diagnostics.is_empty());
        let ast = frontend.ast.as_ref().expect("probe AST");
        let resolver = resolver_symbol_collection(&scratch, &probe, ast);
        assert!(resolver.detail_keys.is_empty());
        assert_eq!(
            super::declaration_symbol::private_theorem_is_valid(
                ast, &resolver.module, &resolver.shells, &resolver.env,
            ),
            expected,
            "citation probe: {}", frontend.source_text,
        );
    }
    std::fs::remove_file(&probe.source_path).expect("remove owned probe");
    std::fs::remove_dir(&scratch).expect("remove empty owned workspace");
}
#[test]
fn step5c6_synonym_mismatch_requires_actual_unique_target_and_loci() {
    use mizar_resolve::declarations::{DeclarationShellCollector, DeclarationShellKind};
    use mizar_resolve::symbols::{
        SignatureProjectionExtractor, SymbolCollector, SymbolDiagnosticClass,
        validate_source_symbol_env,
    };
    let exact = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/miz/fail/resolve/fail_type_elaboration_synonym_loci_mismatch_001.miz"
    ));
    let (base, tail) = exact.split_once("\n\ndefinition\n").unwrap();
    let alias = format!("definition\n{tail}");
    let module = ResolverModuleId::new(
        PackageId::new("synonym-source"),
        ModulePath::new("mismatch"),
    );
    let collect = |source: &str| {
        let output = super::formula_statement::step5c8_test_frontend(source);
        assert!(
            output.diagnostics.is_empty(),
            "{source}: {:?}",
            output.diagnostics
        );
        let ast = output.ast.unwrap();
        let shells = DeclarationShellCollector::new(&ast, &module).collect();
        let result = SignatureProjectionExtractor::new(
            &ast,
            &shells,
            NamespacePath::new(module.path().as_str()),
        )
        .collect(&module);
        (ast, shells, result)
    };
    let key = vec!["declaration_symbol.notation.synonym_loci_mismatch".to_owned()];
    let mapped = |ast: &SurfaceAst,
                  shells: &mizar_resolve::declarations::DeclarationShellSet,
                  env: &SymbolEnv| {
        super::declaration_symbol::step5c6_synonym_detail_keys(ast, &module, shells, env, &key)
    };
    let expected = Some(vec!["notation.synonym.loci_mismatch".to_owned()]);
    let other =
        "definition let P,Q be set; func OtherDef: P otherbase Q -> set equals Q; coherence; end;";
    for (source, target_start) in [
        (exact.to_owned(), "func SynBase2Def"),
        (
            format!(
                "{}\n{}",
                base.replace('X', "A").replace('Y', "B"),
                alias.replace('X', "P").replace('Y', "Q").replace('Z', "R")
            ),
            "func SynBase2Def",
        ),
        (
            exact
                .replace("SynBase2Def", "Renamed")
                .replace("equals X", "equals Y"),
            "func Renamed",
        ),
        (
            format!(
                "{base}\n{other}\n{}",
                alias.replace("synbase2", "otherbase")
            ),
            "func OtherDef",
        ),
    ] {
        let (ast, shells, result) = collect(&source);
        assert_eq!(mapped(&ast, &shells, result.env()), expected, "{source}");
        let replay = SignatureProjectionExtractor::new(
            &ast,
            &shells,
            NamespacePath::new(module.path().as_str()),
        )
        .collect(&module);
        assert_eq!(result, replay);
        let [diagnostic] = result.diagnostics() else {
            panic!("sole synonym diagnostic")
        };
        assert_eq!(
            diagnostic.class(),
            SymbolDiagnosticClass::SynonymLociMismatch
        );
        let alias_shell = shells.declaration(diagnostic.shell().unwrap()).unwrap();
        assert_eq!(alias_shell.kind(), DeclarationShellKind::NotationAlias);
        assert_eq!(diagnostic.range(), alias_shell.range());
        assert_eq!(diagnostic.range().start, source.find("synonym").unwrap());
        let [original] = diagnostic.candidates() else {
            panic!("actual unique original")
        };
        let definition = result.env().definitions().by_symbol(original).unwrap();
        assert_eq!(
            definition.kind(),
            mizar_resolve::env::DefinitionKind::Functor
        );
        assert!(definition.conflict().is_none());
        let SourceAnchor::Range(range) = definition.origin().anchor() else {
            panic!("source constructor")
        };
        assert_eq!(range.start, source.find(target_start).unwrap());
        assert!(range.end < diagnostic.range().start);
        let contribution = result
            .env()
            .contributions()
            .get(definition.contribution())
            .unwrap();
        assert_eq!(contribution.effects().diagnostics(), [diagnostic.id()]);
        assert!(contribution.effects().symbols().contains(original));
    }
    for source in [
        exact.replace("synbad(X, Y, Z)", "synbad(X, Y)"),
        exact.replace("synbad(X, Y, Z)", "synbad(Y, X)"),
        exact
            .replacen("let X, Y be set;", "let X, Y, Z be set;", 1)
            .replace("X synbase2 Y", "synbase2(X,Y,Z)"),
        exact.replacen("let X, Y be set;", "let X be object; let Y be set;", 1),
        exact.replace("for X synbase2 Y", "for X synbase2"),
        exact.replace("for X synbase2 Y", "for X missingbase Y"),
        alias.clone(),
        format!("{alias}\n{base}"),
        "definition let X,Y,Z be set; func SynBase2Def: X synbase2 Y -> set equals X; coherence; synonym synbad(X,Y,Z) for X synbase2 Y; end;".to_owned(),
        format!(
            "{base}\n{}\n{alias}",
            base.replace("SynBase2Def", "Duplicate")
        ),
        format!("definition let X,Y be set; pred X synbase2 Y means X=X; end;\n{alias}"),
        exact.replace("synbad(X, Y, Z)", "synbad(X, Y, X)"),
        exact.replace("synbad(X, Y, Z)", "synbad(X, Y, Missing)"),
        exact.replace("for X synbase2 Y", "for X synbase2 X"),
        exact.replace("let X, Y, Z be set;", "let X, Y, Z be set; assume X=X;"),
    ] {
        let (ast, shells, result) = collect(&source);
        assert!(
            result
                .diagnostics()
                .iter()
                .all(|d| d.class() != SymbolDiagnosticClass::SynonymLociMismatch),
            "{source}"
        );
        assert_eq!(mapped(&ast, &shells, result.env()), None, "{source}");
        assert!(
            result
                .env()
                .symbols()
                .iter()
                .filter(|entry| entry.kind() == SymbolKind::Synonym)
                .all(|entry| entry.relations().is_empty())
        );
    }
    for (source, frontend_error) in [
        (exact.replace("for X synbase2 Y", "for"), true),
        (
            exact.replace("let X, Y, Z be set;", "let X, Y, Z be Missing;"),
            true,
        ),
        (exact.replace("synbad(X, Y, Z)", "synbad()"), false),
        (exact.replace("synbad(X, Y, Z)", "synbad((X,Y,Z))"), false),
    ] {
        let output = super::formula_statement::step5c8_test_frontend(&source);
        if frontend_error {
            assert!(!output.diagnostics.is_empty(), "{source}");
        }
        let ast = output.ast.expect("source recovery AST");
        let shells = DeclarationShellCollector::new(&ast, &module).collect();
        let result = SignatureProjectionExtractor::new(
            &ast,
            &shells,
            NamespacePath::new(module.path().as_str()),
        )
        .collect(&module);
        assert!(
            result
                .diagnostics()
                .iter()
                .all(|diagnostic| diagnostic.class() != SymbolDiagnosticClass::SynonymLociMismatch),
            "{source}"
        );
        assert_eq!(mapped(&ast, &shells, result.env()), None, "{source}");
    }
    let (ast, shells, result) = collect(exact);
    let source = mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let projections = SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new(module.path().as_str()),
    )
    .extract();
    let legacy = SymbolCollector::new(ast.source_id, &module, &shells, &projections).collect();
    assert!(legacy.diagnostics().is_empty());
    assert!(validate_source_symbol_env(&source, legacy.env()).is_err());
    assert!(validate_source_symbol_env(&source, result.env()).is_err());
    let (healthy_ast, _, healthy) = collect(&exact.replace("synbad(X, Y, Z)", "synbad(X, Y)"));
    assert!(healthy.diagnostics().is_empty());
    let healthy_source =
        mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(&healthy_ast, &module).unwrap();
    assert!(validate_source_symbol_env(&healthy_source, healthy.env()).is_ok());
    let recovered =
        rebuild_surface_ast_recovering_first_token_in_kind(&ast, SurfaceNodeKind::NotationAlias);
    assert_eq!(mapped(&recovered, &shells, result.env()), None);
    assert_eq!(
        mapped(
            &ast,
            &mizar_resolve::declarations::DeclarationShellSet::default(),
            result.env()
        ),
        None
    );
    let mut foreign = ast.clone();
    let ids = InMemorySessionIdAllocator::new();
    ids.next_source_id(snapshot_id(0)).unwrap();
    foreign.source_id = ids.next_source_id(snapshot_id(0)).unwrap();
    assert_eq!(mapped(&foreign, &shells, result.env()), None);
    let foreign_module =
        ResolverModuleId::new(PackageId::new("foreign"), ModulePath::new("mismatch"));
    assert_eq!(
        super::declaration_symbol::step5c6_synonym_detail_keys(
            &ast,
            &foreign_module,
            &shells,
            result.env(),
            &key
        ),
        None
    );
    for keys in [vec![], vec![key[0].clone(), "unrelated".into()]] {
        assert_eq!(
            super::declaration_symbol::step5c6_synonym_detail_keys(
                &ast,
                &module,
                &shells,
                result.env(),
                &keys
            ),
            None
        );
    }
    let (_, _, stale) = collect(&exact.replace("synbase2", "otherbase"));
    assert_eq!(mapped(&ast, &shells, stale.env()), None);
    for mutation in 0..3 {
        let mut indexes = super::import_fixtures::clone_symbol_env_indexes(result.env());
        match mutation {
            0 => indexes.contributions = Default::default(),
            1 => indexes.definitions = Default::default(),
            _ => {
                let target = result
                    .env()
                    .symbols()
                    .iter()
                    .find(|entry| entry.kind() == SymbolKind::Functor)
                    .unwrap();
                let alias_range = result.diagnostics()[0].range();
                let origin = SemanticOrigin::new(
                    ast.source_id,
                    module.clone(),
                    SourceAnchor::Range(alias_range),
                    target.origin().structural_path().to_vec(),
                );
                let mut changed = SymbolEntry::new(
                    target.symbol().clone(),
                    target.kind(),
                    target.namespace().clone(),
                    target.primary_spelling(),
                    origin,
                    target.contribution(),
                )
                .with_visibility(target.visibility())
                .with_export_status(target.export_status())
                .with_relations(target.relations().to_vec());
                if let Some(notation) = target.notation_spelling() {
                    changed = changed.with_notation_spelling(notation);
                }
                if let Some(signature) = target.signature() {
                    changed = changed.with_signature(signature.clone());
                }
                indexes.symbols = Default::default();
                for entry in result.env().symbols().iter() {
                    indexes
                        .symbols
                        .insert(if entry.symbol() == target.symbol() {
                            changed.clone()
                        } else {
                            entry.clone()
                        });
                }
                assert_eq!(indexes.symbols.len(), result.env().symbols().len());
            }
        }
        let changed = SymbolEnv::new(module.clone(), indexes);
        assert_ne!(&changed, result.env());
        assert_eq!(mapped(&ast, &shells, &changed), None);
    }
    let (unrelated_ast, unrelated_shells, unrelated) = collect(&format!(
        "{exact}\ntheorem Extra: for X being set holds X=X; theorem Extra: for X being set holds X=X;"
    ));
    assert!(unrelated.diagnostics().len() > 1);
    assert_eq!(
        mapped(&unrelated_ast, &unrelated_shells, unrelated.env()),
        None
    );
}

const PROOF_LABEL_CONFINEMENT_DETAIL: &str = "declaration_symbol.label.proof_scope_confinement";
const PROOF_LABEL_INPUT_DETAIL: &str = "declaration_symbol.label.proof_scope_input";

#[test]
fn task_metamorphic_label_confinement_runs_fresh_layout_and_rename_sources() {
    let (workspace_root, plan) = step5c6_plan();
    for id in [
        "fail_resolve_proof_label_inner_to_outer_confinement_001",
        "fail_resolve_proof_label_sibling_confinement_001",
    ] {
        let (ordinal, case) = super::active_declaration_symbol_cases(&plan)
            .enumerate()
            .find(|(_, case)| case.id.0 == id)
            .expect("admitted proof-label confinement case");
        let original = run_frontend(&workspace_root, case, ordinal).expect("original frontend");
        assert!(original.diagnostics.is_empty());
        let source = original.source_text.to_string();
        let ast = original.ast.as_ref().expect("original AST");
        let variants = metamorphic_edits::variants(ast, &source);
        assert_eq!(
            variants.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            ["leading_line", "intertoken_layout"],
            "guard variants for out-of-scope labels: {id}"
        );

        let mut sources = vec![("original", source.clone())];
        sources.extend(
            variants
                .into_iter()
                .map(|(name, edits)| (name, metamorphic_edits::apply(&source, &edits))),
        );
        let focused_rename = {
            let fresh = "MetamorphicProofLabelFresh";
            let mut ranges = ast
                .token_views()
                .filter_map(|view| {
                    let token = view.as_token()?;
                    (token.kind == mizar_syntax::SurfaceTokenKind::Identifier
                        && token.text.as_ref() == "A")
                        .then_some(view.range())
                })
                .collect::<Vec<_>>();
            assert_eq!(ranges.len(), 2, "one declaration and one citation token");
            assert!(!ast.token_views().any(|view| {
                view.as_token()
                    .is_some_and(|token| token.text.as_ref() == fresh)
            }));
            ranges.sort_by_key(|range| (range.start, range.end));
            let mut renamed = source.clone();
            for range in ranges.iter().rev() {
                assert_eq!(range.source_id, ast.source_id);
                assert_eq!(source.get(range.start..range.end), Some("A"));
                renamed.replace_range(range.start..range.end, fresh);
            }
            renamed
        };
        sources.push(("focused_label_rename", focused_rename));
        sources.push(("trailing_newline", format!("{source}\n")));
        for (variant_name, variant) in sources {
            if variant_name == "original" {
                assert_eq!(variant, source);
            } else {
                assert_ne!(variant, source, "{id}/{variant_name} must edit source");
            }
            if variant_name == "intertoken_layout" {
                assert!(variant.contains(":: metamorphic\n"));
            }
            let result = metamorphic_guard::with_source(case, &variant, || {
                let result = super::declaration_symbol::run_declaration_symbol_case(
                    &workspace_root,
                    case,
                    ordinal,
                );
                let frontend =
                    run_frontend(&workspace_root, case, ordinal).expect("fresh variant frontend");
                assert_eq!(frontend.source_text.as_ref(), variant);
                assert!(frontend.diagnostics.is_empty(), "{variant_name}");
                let ast = frontend.ast.as_ref().expect("fresh variant AST");
                let resolver = resolver_symbol_collection(&workspace_root, case, ast);
                assert!(resolver.detail_keys.is_empty(), "{variant_name}");

                let contribution = resolver
                    .env
                    .contributions()
                    .iter()
                    .next()
                    .expect("actual local source contribution");
                let resolved =
                    mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(ast, &resolver.module)
                        .expect("actual resolved surface");
                let collected = mizar_resolve::labels::ProofLabelSourceCollector::new(
                    ast,
                    &resolver.module,
                    mizar_resolve::env::NamespacePath::new(resolver.module.path().as_str()),
                    contribution.id(),
                    &resolved,
                )
                .expect("actual proof-label collector")
                .collect()
                .expect("actual proof-label rows");
                let [label] = collected.projections() else {
                    panic!("one actual local label");
                };
                let [reference] = collected.references() else {
                    panic!("one actual citation");
                };
                let declaration = label.declaration_range();
                let citation = reference.site().range();
                assert_eq!(declaration.source_id, ast.source_id);
                assert_eq!(citation.source_id, ast.source_id);
                assert_eq!(
                    variant.get(declaration.start..declaration.end),
                    Some(label.primary_spelling())
                );
                assert_eq!(
                    variant.get(citation.start..citation.end),
                    Some(reference.site().spelling())
                );
                assert_eq!(label.primary_spelling(), reference.site().spelling());
                assert_eq!(label.visibility(), mizar_resolve::env::Visibility::Private);
                assert_eq!(
                    label.export_status(),
                    mizar_resolve::env::ExportStatus::LocalOnly
                );
                if variant_name == "focused_label_rename" {
                    assert_ne!(label.primary_spelling(), "A");
                } else {
                    assert_eq!(label.primary_spelling(), "A");
                }
                assert!(declaration.end < citation.start);
                result
            });
            assert_eq!(
                result.status,
                super::DeclarationSymbolCaseStatus::Passed,
                "{id}/{variant_name}"
            );
            assert_eq!(
                result.actual_detail_keys,
                [PROOF_LABEL_CONFINEMENT_DETAIL],
                "{id}/{variant_name}"
            );
            assert!(result.actual_payload_keys.is_empty());
        }
    }
}

#[test]
fn task_metamorphic_label_confinement_rejects_raw_identity_and_recovery_mutations() {
    let (workspace_root, plan) = step5c6_plan();
    let (ordinal, case) = super::active_declaration_symbol_cases(&plan)
        .enumerate()
        .find(|(_, case)| case.id.0 == "fail_resolve_proof_label_inner_to_outer_confinement_001")
        .expect("admitted inner-to-outer case");
    let frontend = run_frontend(&workspace_root, case, ordinal).expect("original frontend");
    let source = frontend.source_text.to_string();
    let ast = frontend.ast.as_ref().expect("original AST");
    let resolver = resolver_symbol_collection(&workspace_root, case, ast);
    let detail = |source: &str,
                  ast: &SurfaceAst,
                  module: &mizar_resolve::resolved_ast::ModuleId,
                  env: &mizar_resolve::env::SymbolEnv| {
        super::declaration_symbol::source_proof_label_confinement_detail(source, ast, module, env)
    };
    assert_eq!(
        detail(&source, ast, &resolver.module, &resolver.env),
        Some(PROOF_LABEL_CONFINEMENT_DETAIL)
    );
    assert_eq!(
        detail(&format!("\n{source}"), ast, &resolver.module, &resolver.env),
        Some(PROOF_LABEL_INPUT_DETAIL)
    );
    let malformed = source.replacen("A: thesis proof", "A thesis proof", 1);
    assert_ne!(malformed, source);
    assert_eq!(
        detail(&malformed, ast, &resolver.module, &resolver.env),
        Some(PROOF_LABEL_INPUT_DETAIL)
    );

    let double_spaced = source.replacen("theorem ", "theorem  ", 1);
    let (spaced_ast, spaced_resolver) =
        metamorphic_guard::with_source(case, &double_spaced, || {
            let frontend =
                run_frontend(&workspace_root, case, ordinal).expect("two-space frontend");
            assert_eq!(frontend.source_text.as_ref(), double_spaced);
            assert!(frontend.diagnostics.is_empty());
            let ast = frontend.ast.expect("two-space AST");
            let resolver = resolver_symbol_collection(&workspace_root, case, &ast);
            assert!(resolver.detail_keys.is_empty());
            (ast, resolver)
        });
    assert_eq!(
        detail(
            &double_spaced,
            &spaced_ast,
            &spaced_resolver.module,
            &spaced_resolver.env
        ),
        Some(PROOF_LABEL_CONFINEMENT_DETAIL)
    );
    let mut token_ranges = spaced_ast
        .token_views()
        .map(|token| token.range())
        .collect::<Vec<_>>();
    token_ranges.sort_by_key(|range| (range.start, range.end));
    let gap = token_ranges
        .windows(2)
        .find_map(|pair| {
            (double_spaced.get(pair[0].end..pair[1].start) == Some("  "))
                .then_some(pair[0].end..pair[1].start)
        })
        .expect("real token pair separated by exactly two spaces");
    let line_end = double_spaced[gap.end..]
        .find('\n')
        .map(|offset| gap.end + offset)
        .expect("comment terminator newline");
    assert!(
        token_ranges
            .iter()
            .any(|range| { range.start == gap.end && range.end <= line_end }),
        "comment must cover the next parsed token"
    );
    let mut commented = double_spaced.clone();
    commented.replace_range(gap.clone(), "::");
    assert_eq!(commented.len(), double_spaced.len());
    assert_eq!(
        detail(
            &commented,
            &spaced_ast,
            &spaced_resolver.module,
            &spaced_resolver.env
        ),
        Some(PROOF_LABEL_INPUT_DETAIL),
        "raw comment bytes must not reuse the pre-comment AST"
    );

    let recovered = rebuild_surface_ast_recovering_first_token_in_kind(
        ast,
        mizar_syntax::SurfaceNodeKind::CompactStatement,
    );
    assert_eq!(
        detail(&source, &recovered, &resolver.module, &resolver.env),
        Some(PROOF_LABEL_INPUT_DETAIL)
    );

    for (corrupt_formula, missing_token, merged_words) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let root_index = ast.root().expect("source root").index();
        let mut builder = SurfaceAstBuilder::new(ast.source_id);
        let mut rebuilt = Vec::with_capacity(ast.nodes().len());
        for (index, node) in ast.nodes().iter().enumerate() {
            let mut children: Vec<_> = node
                .children
                .iter()
                .map(|child| rebuilt[child.index()])
                .collect();
            if missing_token
                && matches!(node.kind, mizar_syntax::SurfaceNodeKind::FormulaConstant(_))
            {
                children.clear();
            }
            let mut range = node.range;
            if !corrupt_formula && !missing_token && !merged_words && index == root_index {
                range.end = range.start + 1;
            }
            if merged_words {
                assert_eq!(source.get(7..8), Some(" "));
                range.start -= usize::from(range.start > 7);
                range.end -= usize::from(range.end > 7);
            }
            let id = match &node.kind {
                mizar_syntax::SurfaceNodeKind::Token(token) if node.recovered => {
                    builder.add_recovered_token(token.kind, token.text.clone(), range)
                }
                mizar_syntax::SurfaceNodeKind::Token(token) => builder.add_token(
                    token.kind,
                    if corrupt_formula && token.text.as_ref() == "thesis" {
                        "object".into()
                    } else {
                        token.text.clone()
                    },
                    range,
                ),
                mizar_syntax::SurfaceNodeKind::ErrorRecovery(kind) => {
                    builder.add_recovery(*kind, range, children)
                }
                kind => builder.add_node(kind.clone(), range, children),
            };
            rebuilt.push(id);
        }
        let malformed_range = builder.finish(
            ast.root().map(|root| rebuilt[root.index()]),
            ast.expression_root().map(|root| rebuilt[root.index()]),
        );
        let malformed_root = malformed_range.root().expect("mutated source root");
        assert_eq!(malformed_range.nodes().len(), ast.nodes().len());
        if corrupt_formula || missing_token || merged_words {
            let changed_source = if corrupt_formula {
                source.replace("thesis", "object")
            } else if merged_words {
                let mut merged = source.clone();
                merged.remove(7);
                assert!(merged.starts_with("theoremProofLabel"));
                merged
            } else {
                source.clone()
            };
            assert_eq!(
                changed_source.len() + usize::from(merged_words),
                source.len()
            );
            if corrupt_formula {
                assert_ne!(malformed_range.token_texts(), ast.token_texts());
            } else {
                assert_eq!(malformed_range.token_texts(), ast.token_texts());
            }
            assert!(malformed_range.canonical_bytes().is_some());
            assert!(malformed_range.node_views().all(|node| {
                malformed_range.range_contains_child_ranges(node.id()) == Some(true)
            }));
            assert!(malformed_range.token_views().all(|node| {
                let range = node.range();
                changed_source.get(range.start..range.end)
                    == node.as_token().map(|t| t.text.as_ref())
            }));
            let forged_resolver =
                resolver_symbol_collection(&workspace_root, case, &malformed_range);
            assert!(forged_resolver.detail_keys.is_empty());
            assert_eq!(
                detail(
                    &changed_source,
                    &malformed_range,
                    &forged_resolver.module,
                    &forged_resolver.env
                ),
                Some(PROOF_LABEL_INPUT_DETAIL),
                "typed thesis formula must authenticate its actual token"
            );
            continue;
        }
        assert_eq!(malformed_range.token_texts(), ast.token_texts());
        assert!(malformed_range.canonical_bytes().is_some());
        assert_eq!(
            malformed_range.range_contains_child_ranges(malformed_root),
            Some(false)
        );
        let malformed_root_range = malformed_range.node(malformed_root).unwrap().range;
        assert!(
            source
                .get(malformed_root_range.start..malformed_root_range.end)
                .is_some()
        );
        let semantic_counts = |ast: &SurfaceAst| {
            [
                mizar_syntax::SurfaceNodeKind::TheoremItem,
                mizar_syntax::SurfaceNodeKind::CompactStatement,
                mizar_syntax::SurfaceNodeKind::Reference,
            ]
            .map(|kind| ast.node_views().filter(|node| node.kind() == &kind).count())
        };
        assert_eq!(semantic_counts(&malformed_range), semantic_counts(ast));
        assert_eq!(
            detail(&source, &malformed_range, &resolver.module, &resolver.env),
            Some(PROOF_LABEL_INPUT_DETAIL),
            "valid canonical storage with a non-contained structural range must fail closed"
        );
    }

    let ids = mizar_session::InMemorySessionIdAllocator::new();
    let mut foreign_source = ids
        .next_source_id(super::shared::snapshot_id(0xf1))
        .expect("foreign source id");
    while foreign_source == ast.source_id {
        foreign_source = ids
            .next_source_id(super::shared::snapshot_id(0xf1))
            .expect("distinct foreign source id");
    }
    assert_ne!(foreign_source, ast.source_id);
    let mut foreign_ast = ast.clone();
    foreign_ast.source_id = foreign_source;
    assert_eq!(
        detail(&source, &foreign_ast, &resolver.module, &resolver.env),
        Some(PROOF_LABEL_INPUT_DETAIL)
    );

    let foreign_module = mizar_resolve::resolved_ast::ModuleId::new(
        mizar_session::PackageId::new("foreign-proof-label"),
        mizar_session::ModulePath::new("foreign.proof_label"),
    );
    assert_eq!(
        detail(&source, ast, &foreign_module, &resolver.env),
        Some(PROOF_LABEL_INPUT_DETAIL)
    );

    let contribution = resolver
        .env
        .contributions()
        .iter()
        .next()
        .expect("local contribution");
    let mut indexes = super::import_fixtures::clone_symbol_env_indexes(&resolver.env);
    indexes.contributions = Default::default();
    indexes.contributions.insert(
        resolver.module.clone(),
        mizar_resolve::env::ContributionKind::LocalSource {
            source_id: foreign_source,
        },
        contribution.anchor().clone(),
    );
    let foreign_contribution = mizar_resolve::env::SymbolEnv::new(resolver.module.clone(), indexes);
    assert_eq!(
        detail(&source, ast, &resolver.module, &foreign_contribution),
        Some(PROOF_LABEL_INPUT_DETAIL)
    );
}

#[test]
fn task_metamorphic_label_confinement_does_not_classify_other_reference_relations() {
    let (workspace_root, plan) = step5c6_plan();
    let (ordinal, case) = super::active_declaration_symbol_cases(&plan)
        .enumerate()
        .find(|(_, case)| case.id.0 == "fail_resolve_proof_label_inner_to_outer_confinement_001")
        .expect("admitted inner-to-outer case");
    let source = std::fs::read_to_string(&case.source_path).expect("original source");
    let old_local = "  thus thesis proof\n    A: thesis proof\n      thus thesis;\n    end;\n    thus thesis;\n  end;\n  thus thesis by A;\n";
    let replacement = |new: &str| {
        let changed = source.replacen(old_local, new, 1);
        assert_ne!(changed, source, "control must change source");
        changed
    };
    let visible = replacement("  A: thesis proof\n    thus thesis;\n  end;\n  thus thesis by A;\n");
    let forward = replacement("  thus thesis by A;\n  A: thesis proof\n    thus thesis;\n  end;\n");
    let wrong = source.replacen("by A;", "by B;", 1);
    let unknown = source.replacen("by A;", "by MissingLabel;", 1);
    assert_ne!(wrong, source);
    assert_ne!(unknown, source);
    let multiple_labels = source.replacen(
        "    end;\n    thus thesis;\n",
        "    end;\n    B: thesis;\n    thus thesis;\n",
        1,
    );
    assert_ne!(multiple_labels, source);
    let extra_conclusion_label = source.replacen("thus thesis by A;", "thus B: thesis by A;", 1);
    assert_ne!(extra_conclusion_label, source);
    let imported = format!("import parser.type_fixtures;\n{source}");
    let multiple_owners = format!("{source}{source}");
    for (label, changed, unaffected) in [
        ("wrong reference", wrong, true),
        ("unknown reference", unknown, true),
        ("visible reference", visible, true),
        ("forward reference", forward, true),
        ("multiple labels", multiple_labels, false),
        ("extra conclusion label", extra_conclusion_label, false),
        ("import", imported, false),
        ("multiple owners", multiple_owners, false),
    ] {
        let detail = metamorphic_guard::with_source(case, &changed, || {
            let frontend =
                run_frontend(&workspace_root, case, ordinal).expect("fresh label frontend");
            assert_eq!(frontend.source_text.as_ref(), changed);
            assert!(frontend.diagnostics.is_empty(), "fresh source must parse");
            let ast = frontend.ast.as_ref().expect("fresh label AST");
            let resolver = resolver_symbol_collection(&workspace_root, case, ast);
            super::declaration_symbol::source_proof_label_confinement_detail(
                &changed,
                ast,
                &resolver.module,
                &resolver.env,
            )
        });
        if unaffected {
            assert_eq!(detail, None, "{label}");
        } else {
            assert_ne!(detail, Some(PROOF_LABEL_CONFINEMENT_DETAIL), "{label}");
        }
    }
}


#[test]
fn task269_native_binding_runtime_matches_manual_oracle_and_detects_bypass() {
    let (root, plan) = step5c6_plan();
    let (ordinal, case) = plan.cases.iter().enumerate().find(|(_, case)|
        case.id.0 == "pass_declaration_symbol_proof_local_bindings_001").unwrap();
    let run = |case| super::declaration_symbol::run_declaration_symbol_case(&root, case, ordinal);
    let actual = run(case);
    assert_eq!(actual.status, super::DeclarationSymbolCaseStatus::Passed);
    assert_eq!(actual.actual_payload_keys.len(), 19);
    let mut wrong_capture = case.clone();
    let capture = wrong_capture.expectation.declaration_symbol_payloads.iter_mut()
        .find(|key| key.ends_with("capture.8.7")).unwrap();
    *capture = "declaration_symbol.proof_local.capture.8.1".to_owned();
    assert_eq!(run(&wrong_capture).status, super::DeclarationSymbolCaseStatus::Failed);
    let mut bypass = case.clone();
    bypass.expectation.domain = "resolve.declaration_symbol".to_owned();
    let bypass = run(&bypass);
    assert_eq!(bypass.status, super::DeclarationSymbolCaseStatus::Failed);
    assert_ne!(bypass.actual_payload_keys, actual.actual_payload_keys);
    let (ordinal, refusal) = plan.cases.iter().enumerate().find(|(_, case)|
        case.id.0 == "fail_declaration_symbol_named_take_forward_001").unwrap();
    let refusal = super::declaration_symbol::run_declaration_symbol_case(&root, refusal, ordinal);
    assert_eq!(refusal.status, super::DeclarationSymbolCaseStatus::Passed);
    assert_eq!(refusal.actual_detail_keys, ["variables.local_constant.forward_reference"]);
    assert!(refusal.actual_payload_keys.is_empty());
}

#[test]
fn task269_native_binding_runtime_keeps_layout_names_conditions_and_scope_identity() {
    let (root, plan) = step5c6_plan();
    let (ordinal, case) = plan.cases.iter().enumerate().find(|(_, case)|
        case.id.0 == "pass_declaration_symbol_proof_local_bindings_001").unwrap();
    let source = std::fs::read_to_string(&case.source_path).unwrap();
    let mut variants = Vec::new();
    variants.push((format!(":: original native layout\n{}", source.replace("set a = x, b = a", "set\ta\n= x,\n b = a")), case.clone()));
    let renamed = source.replace("reserve r for", "reserve reserved_name for")
        .replace("let x be", "let arbitrary be").replace("= x", "= arbitrary")
        .replace("given y being", "given witness being")
        .replace("consider c being", "consider chosen being")
        .replace("ProofLocalBindings", "RenamedBindingMetadata");
    let mut renamed_case = case.clone();
    for key in &mut renamed_case.expectation.declaration_symbol_payloads {
        *key = key.replace(".Reserve.r.", ".Reserve.reserved_name.")
            .replace(".Let.x.", ".Let.arbitrary.")
            .replace(".GivenWitness.y.", ".GivenWitness.witness.")
            .replace(".ConsiderWitness.c.", ".ConsiderWitness.chosen.");
    }
    variants.push((renamed, renamed_case));
    variants.push((source.replace("  end;\n  thus thesis;", "  end;\n  now\n    thus thesis;\n  end;\n  thus thesis;"), case.clone()));
    let mut restored_case = case.clone();
    restored_case.expectation.declaration_symbol_payloads.extend([
        "declaration_symbol.proof_local.binding.10.Set.restored.scope=[4].ordinal=10".to_owned(),
        "declaration_symbol.proof_local.capture.10.4".to_owned(),
        "declaration_symbol.proof_local.reference.6.target=4.scope=[4].ordinal=6.rhs=10".to_owned(),
    ]);
    variants.push((source.replace("  end;\n  thus thesis;", "  end;\n  set restored = a;\n  thus thesis;"), restored_case));
    let conditions = source.replace("let x be set;", "let x be set such that L: x = x;")
        .replace("G: thesis", "G: y = y").replace("C: thesis", "C: c = c");
    let mut conditions_case = case.clone();
    conditions_case.expectation.declaration_symbol_payloads.retain(|key| !key.contains(".reference."));
    for (id, target, path, owner) in [
        (0, 1, "4", "none"), (1, 1, "4", "none"),
        (2, 2, "4", "none"), (3, 2, "4", "none"),
        (4, 3, "4", "none"), (5, 3, "4", "none"),
        (6, 1, "4", "4"), (7, 4, "4", "5"),
        (8, 5, "4", "6"), (9, 5, "4", "none"),
        (10, 7, "4,6", "8"), (11, 8, "4,6", "9"),
    ] {
        conditions_case.expectation.declaration_symbol_payloads.push(format!(
            "declaration_symbol.proof_local.reference.{id}.target={target}.scope=[{path}].ordinal={id}.rhs={owner}"));
    }
    variants.push((conditions, conditions_case));
    for (source, case) in variants {
        let actual = metamorphic_guard::with_source(&case, &source, ||
            super::declaration_symbol::run_declaration_symbol_case(&root, &case, ordinal));
        assert_eq!(actual.status, super::DeclarationSymbolCaseStatus::Passed, "{source}\n{actual:?}");
    }
}

#[test]
fn task269_native_binding_runtime_rejects_authenticated_legacy_scope_gaps() {
    use mizar_checker::{
        binding_env::{BinderIdentity, BindingId},
        typed_ast::{TypedArena, TypedAst, TypedAstParts, TypedNode, TypedNodeId},
        source_proof_local_declaration::{
            SourceProofLocalDeclarationError, SourceProofLocalDeclarationProducer,
        },
    };
    use mizar_resolve::{
        names::{
            SourceVariableBindingKind as Kind, SourceVariableScopeError,
            SourceVariableScopeInput, SourceVariableScopeResolver,
        },
        resolved_ast::SurfaceResolvedArena,
        symbols::validate_source_proof_occurrences,
    };

    let (root, plan) = step5c6_plan();
    let case = plan.cases.iter().find(|case|
        case.id.0 == "pass_declaration_symbol_proof_local_bindings_001").unwrap();
    let combined = std::fs::read_to_string(root.join(&case.source_path)).unwrap();
    for (index, source) in [
        combined.as_str(),
        "reserve r for set; theorem OwnRhs: thesis proof let a be set; now set a = a; thus thesis; end; thus thesis; end;",
        "reserve r for set; theorem Duplicate: thesis proof let a be set; set a = r; thus thesis; end;",
    ].into_iter().enumerate() {
        let (ast, module, _, symbols, _) =
            task253_ast_from_source_text_with_diagnostic_count(source, 2_693_100 + index);
        let native = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        let original = if let Some(original) = super::type_elaboration::source_proof_local_syntax_receiver(&ast, &module, source) {
            original
        } else {
            // The duplicate emits a lexical advisory; test the public producer after native intake.
            assert_eq!(index, 2);
            let nodes = TypedArena::try_new(Some(TypedNodeId::new(native.arena().root().index())),
                native.arena().iter().map(|(id, node)| {
                    TypedNode::new("syntax", node.origin().anchor().clone()).with_resolved_node(id)
                        .with_children(node.children().iter().map(|child| TypedNodeId::new(child.index())).collect())
                }).collect()).unwrap();
            let mut original = TypedAst::try_new(TypedAstParts {
                source_id: ast.source_id, module_id: module.clone(), resolved_root: Some(native.arena().root()),
                source_context: None, source_type: None, source_attribute: None, nodes,
                contexts: Default::default(), types: Default::default(), facts: Default::default(),
                coercions: Default::default(), initial_obligations: Default::default(), diagnostics: Default::default(),
            }).unwrap();
            original.install_source_nodes(&native).unwrap();
            original
        };
        let legacy = SourceVariableScopeResolver::resolve_proof_occurrences(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        ).expect("genuine legacy scope must remain constructible");
        validate_source_proof_occurrences(&native, &symbols, &legacy)
            .expect("dual provenance validator must retain genuine legacy profiles");
        assert_eq!(SourceProofLocalDeclarationProducer::build_bindings(
            &original, &native, &symbols, &legacy,
        ), Err(SourceProofLocalDeclarationError::DependencyMismatch), "case {index}");
        let current = SourceVariableScopeResolver::resolve_proof_bindings(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        );
        if index == 2 {
            assert_eq!(current, Err(SourceVariableScopeError::DuplicateLocalConstant));
            continue;
        }
        let current = current.unwrap();
        let handoff = SourceProofLocalDeclarationProducer::build_bindings(
            &original, &native, &symbols, &current,
        ).expect("complete current scope builds");
        if index == 0 {
            assert_eq!(current.bindings().len(), legacy.bindings().len() + 2);
            assert!(!legacy.bindings().iter().any(|binding|
                matches!(binding.spelling(), "t" | "u")));
        } else {
            let outer = current.bindings().iter().find(|binding| binding.kind() == Kind::Let).unwrap();
            let inner = current.bindings().iter().find(|binding| binding.kind() == Kind::Set).unwrap();
            assert_eq!(legacy.references()[0].binding(), inner.id());
            assert_eq!(current.references()[0].binding(), outer.id());
            let captured = handoff.binding_env().bindings().get(BindingId::new(inner.id().index())).unwrap();
            assert_eq!(captured.captured.identities(), &[BinderIdentity::ResolverLocal {
                scope: outer.scope().clone(), ordinal: outer.ordinal(), declaration_range: outer.range(),
            }]);
        }
    }
}

#[test]
fn task269_native_binding_runtime_captures_reserves_and_excludes_rhs_local_generators() {
    use mizar_checker::{
        binding_env::BindingKind,
        source_proof_local_declaration::SourceProofLocalDeclarationProducer,
        typed_ast::{TypedArena, TypedAst, TypedAstParts},
    };
    use mizar_resolve::{
        names::{SourceVariableBindingKind as Kind, SourceVariableScopeInput, SourceVariableScopeResolver},
        resolved_ast::SurfaceResolvedArena,
    };

    for (index, (rhs, captured_name)) in [
        ("r", Some("r")),
        ("{ z where z is set }", None),
        ("{ x where z is set }", Some("x")),
    ].into_iter().enumerate() {
        let source = format!("reserve r for set; theorem Capture: thesis proof let x be set; set a = {rhs}; thus thesis; end;");
        let (ast, module, _, symbols, diagnostics) =
            task253_ast_from_source_text_with_diagnostic_count(&source, 2_693_200 + index);
        assert_eq!(diagnostics, 0);
        let original = super::type_elaboration::source_proof_local_syntax_receiver(&ast, &module, &source).unwrap();
        let native = SurfaceResolvedArena::lower(&ast, &module).unwrap();
        let scope = SourceVariableScopeResolver::resolve_proof_bindings(
            SourceVariableScopeInput::new(&ast, &module, &symbols),
        ).unwrap();
        let handoff = SourceProofLocalDeclarationProducer::build_bindings(
            &original, &native, &symbols, &scope,
        ).unwrap();
        let env = handoff.binding_env();
        let declaration = scope.bindings().iter().find(|binding|
            binding.kind() == Kind::Set && binding.spelling() == "a").unwrap();
        let entry = env.bindings().iter().find(|(_, entry)|
            entry.declaration_range == declaration.range()).unwrap().1;
        let expected = captured_name.map(|name| {
            let target = scope.bindings().iter().find(|binding| binding.spelling() == name).unwrap();
            assert_eq!(target.kind(), if name == "r" { Kind::Reserve } else { Kind::Let });
            env.bindings().iter().find(|(_, entry)| entry.declaration_range == target.range()).unwrap().1.identity.clone()
        }).into_iter().collect::<Vec<_>>();
        assert_eq!(entry.captured.identities(), expected);
        if index > 0 {
            let generator = scope.bindings().iter().find(|binding|
                binding.kind() == Kind::ComprehensionGenerator && binding.spelling() == "z").unwrap();
            let generator_entry = env.bindings().iter().find(|(_, entry)|
                entry.declaration_range == generator.range()).unwrap().1;
            assert_eq!(generator_entry.kind, BindingKind::QuantifierBinder);
            assert_eq!(env.contexts().get(generator_entry.owner_context).unwrap().lexical_scope.as_ref(), Some(generator.scope()));
            assert!(!entry.captured.identities().contains(&generator_entry.identity));
        }
        let typed = TypedAst::try_new(TypedAstParts {
            source_id: ast.source_id, module_id: module, resolved_root: None,
            source_context: None, source_type: None, source_attribute: None,
            nodes: TypedArena::try_new(None, Vec::new()).unwrap(),
            contexts: Default::default(), types: Default::default(), facts: Default::default(),
            coercions: Default::default(), initial_obligations: Default::default(), diagnostics: Default::default(),
        }).unwrap().with_source_proof_local_binding(handoff.clone()).unwrap();
        let resolved = super::type_elaboration::assemble_empty_resolved_typed_ast(&typed, Vec::new()).unwrap();
        assert_eq!(resolved.source_proof_local_binding(), Some(&handoff));
    }
}

#[test]
fn task269_native_binding_runtime_retains_empty_blocks_and_ordered_named_take_lists() {
    use mizar_checker::{
        binding_env::{BindingContextLayer, BindingContextOwner},
        source_proof_local_declaration::SourceProofLocalDeclarationProducer,
        typed_ast::{TypedArena, TypedAst, TypedAstParts},
    };
    use mizar_resolve::{
        names::{LocalTermScope, SourceVariableBindingKind as Kind, SourceVariableScopeInput, SourceVariableScopeResolver},
        resolved_ast::SurfaceResolvedArena,
    };
    let source = "reserve r for set; theorem EmptyAndList: thesis proof let x be set; take a = x, b = a; now thus thesis; end; thus thesis; end;";
    let (ast, module, _, symbols, diagnostics) =
        task253_ast_from_source_text_with_diagnostic_count(source, 2_693_300);
    assert_eq!(diagnostics, 0);
    let original = super::type_elaboration::source_proof_local_syntax_receiver(&ast, &module, source).unwrap();
    let native = SurfaceResolvedArena::lower(&ast, &module).unwrap();
    let scope = SourceVariableScopeResolver::resolve_proof_bindings(
        SourceVariableScopeInput::new(&ast, &module, &symbols),
    ).unwrap();
    assert_eq!(scope.references().iter().map(|reference|
        scope.bindings()[reference.binding().index()].spelling()).collect::<Vec<_>>(), ["x", "a"]);
    for name in ["a", "b"] {
        assert!(scope.bindings().iter().any(|binding|
            binding.spelling() == name && binding.kind() == Kind::NamedWitness));
    }
    let now = original.source_node_entries().unwrap().find(|row|
        matches!(row.kind(), mizar_syntax::SurfaceNodeKind::NowStatement)).unwrap().range();
    let proof = original.source_node_entries().unwrap().find(|row|
        matches!(row.kind(), mizar_syntax::SurfaceNodeKind::ProofBlock)).unwrap().range();
    let handoff = SourceProofLocalDeclarationProducer::build_bindings(
        &original, &native, &symbols, &scope,
    ).unwrap();
    let typed = TypedAst::try_new(TypedAstParts {
        source_id: ast.source_id, module_id: module, resolved_root: None,
        source_context: None, source_type: None, source_attribute: None,
        nodes: TypedArena::try_new(None, Vec::new()).unwrap(),
        contexts: Default::default(), types: Default::default(), facts: Default::default(),
        coercions: Default::default(), initial_obligations: Default::default(), diagnostics: Default::default(),
    }).unwrap().with_source_proof_local_binding(handoff.clone()).unwrap();
    let resolved = super::type_elaboration::assemble_empty_resolved_typed_ast(&typed, Vec::new()).unwrap();
    let replayed = resolved.source_proof_local_binding().unwrap();
    for env in [handoff.binding_env(), replayed.binding_env()] {
        let proof_context = env.contexts().iter().find(|(_, context)|
            context.owner == BindingContextOwner::SourceStatement { source_range: proof }).unwrap().1;
        let empty_context = env.contexts().iter().find(|(_, context)|
            context.owner == BindingContextOwner::SourceStatement { source_range: now }).unwrap().1;
        assert_eq!(proof_context.layer, BindingContextLayer::Proof);
        assert_eq!(empty_context.parent, Some(proof_context.id));
        assert_eq!(empty_context.layer, BindingContextLayer::Block);
        assert_eq!(empty_context.lexical_scope, Some(LocalTermScope::new(vec![4, 3])));
        assert!(empty_context.bindings.is_empty());
        assert_eq!(empty_context.visible_bindings, proof_context.visible_bindings);
        for name in ["a", "b"] {
            let binding = env.bindings().iter().find(|(_, entry)| entry.spelling == name).unwrap().1;
            assert!(binding.captured.identities().is_empty());
        }
    }
    assert_eq!(replayed, &handoff);
    assert!(typed.facts().is_empty());
    assert!(resolved.checked_proofs().is_empty());
    assert!(resolved.checked_terminal_goals().is_empty());
}

mod perf_a03 {
    use super::step5c6_plan;
    use crate::diagnostic::ValidationDiagnostic;
    use crate::expectation::{ExpectedOutcome, PipelinePhase, TokenExpectation};
    use crate::harness::{TestCase, TestPlan};
    use crate::runner::{self, DeclarationSymbolCaseStatus};
    use crate::staged_model::Stage;
    use std::path::PathBuf;

    fn copied_case(plan: &TestPlan, template: &str, name: &str) -> (TestCase, String) {
        let mut case = plan.cases.iter().find(|case| case.id.0 == template).unwrap().clone();
        let source = std::fs::read_to_string(&case.source_path).unwrap();
        let scratch = std::env::temp_dir().join(format!(
            "mizar-perf-a03-{}-{}-{name}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        std::fs::create_dir(&scratch).unwrap();
        case.id.0 = name.to_owned();
        case.expectation.id = case.id.clone();
        case.source_path = scratch.join(format!("{name}.miz"));
        case.expectation_path = scratch.join(format!("{name}.expect.toml"));
        case.expectation.source = PathBuf::from(format!("{name}.miz"));
        (case, source)
    }

    #[test]
    fn renamed_branch_import_reaches_resolver() {
        let (root, plan) = step5c6_plan();
        let (case, source) = copied_case(&plan,
            "pass_declaration_symbol_branch_import_form_001", "unrelated_branch");
        assert!(source.contains("BranchImportUse1") && source.contains("import parser.{type_fixtures};"));
        let source = source.replace("BranchImportUse1", "LayoutWitness")
            .replace("import parser.{type_fixtures};", ":: shifted import\nimport\n parser.{type_fixtures};");
        std::fs::write(&case.source_path, &source).unwrap();
        assert!(runner::is_active_declaration_symbol(&case));
        let mut expanded = plan.clone();
        expanded.cases.push(case.clone());
        assert!(runner::validate_active_declaration_symbol_tags(&root, &expanded).is_empty());
        assert!(runner::active_declaration_symbol_cases(&expanded).any(|active| active.id == case.id));
        let result = runner::declaration_symbol::run_declaration_symbol_case(&root, &case, 80_301);
        assert_eq!(result.status, DeclarationSymbolCaseStatus::Passed, "{result:?}");
        assert!(result.actual_detail_keys.is_empty());
        std::fs::write(&case.source_path, "import parser.{absent_fixture};\n").unwrap();
        let missing = runner::declaration_symbol::run_declaration_symbol_case(&root, &case, 80_301);
        assert_eq!(missing.status, DeclarationSymbolCaseStatus::Failed);
        assert_eq!(missing.actual_detail_keys, ["modules.import.unknown_module"]);
        std::fs::remove_dir_all(case.source_path.parent().unwrap()).unwrap();
    }

    #[test]
    fn renamed_import_refusals_and_private_citations_keep_real_outcomes() {
        let (root, plan) = step5c6_plan();
        for (template, name, key) in [
            ("fail_declaration_symbol_import_duplicate_alias_001", "colliding_aliases", "modules.import.duplicate_alias"),
            ("fail_declaration_symbol_import_unknown_module_001", "missing_dependency", "modules.import.unknown_module"),
        ] {
            let (case, source) = copied_case(&plan, template, name);
            std::fs::write(&case.source_path, format!(":: layout variant\n\n{source}")).unwrap();
            assert!(runner::is_active_declaration_symbol(&case));
            let result = runner::declaration_symbol::run_declaration_symbol_case(&root, &case, 80_302);
            assert_eq!(result.status, DeclarationSymbolCaseStatus::Passed, "{result:?}");
            assert_eq!(result.actual_detail_keys, [key]);
            std::fs::remove_dir_all(case.source_path.parent().unwrap()).unwrap();
        }
        let (mut case, source) = copied_case(&plan,
            "pass_declaration_symbol_private_theorem_visibility_001", "local_witness");
        assert!(source.contains("PrivT1") && source.contains("UsePriv1"));
        let source = source.replace("PrivT1", "HiddenWitness").replace("UsePriv1", "LaterWitness");
        for (text, passed) in [
            (format!(":: renamed declarations\n{source}"), true),
            (source.replace(" by HiddenWitness", ""), false),
            (source.replace("by HiddenWitness", "by ForeignWitness"), false),
        ] {
            std::fs::write(&case.source_path, text).unwrap();
            let result = runner::declaration_symbol::run_declaration_symbol_case(&root, &case, 80_303);
            assert_eq!(result.status == DeclarationSymbolCaseStatus::Passed, passed, "{result:?}");
            assert_eq!(result.actual_detail_keys.is_empty(), passed);
        }
        std::fs::write(&case.source_path, &source).unwrap();
        case.expectation.domain = "modules.import".to_owned();
        let mismatch = runner::declaration_symbol::run_declaration_symbol_case(&root, &case, 80_303);
        assert_eq!(mismatch.status, DeclarationSymbolCaseStatus::Failed);
        assert_eq!(mismatch.actual_detail_keys, ["declaration_symbol.module_semantics.input"]);
        std::fs::remove_dir_all(case.source_path.parent().unwrap()).unwrap();
    }

    #[test]
    fn module_capability_metadata_drift_fails_admission() {
        let (root, plan) = step5c6_plan();
        let (original, _) = copied_case(&plan,
            "pass_declaration_symbol_branch_import_form_001", "metadata_probe");
        for mutation in 0..15 {
            let mut case = original.clone();
            match mutation {
                0 => case.expectation.stage = Stage::ParseOnly,
                1 => case.expectation.expected_phase = Some(PipelinePhase::TypeCheck),
                2 => case.expectation.tags.clear(),
                3 => case.expectation.tags.push("extra".to_owned()),
                4 => case.expectation.domain = "modules.unsupported".to_owned(),
                5 => case.expectation.diagnostic_codes.push("unsupported".to_owned()),
                6 => case.expectation.diagnostic_payloads.push("unsupported".to_owned()),
                7 => case.expectation.declaration_symbol_payloads.push("unsupported".to_owned()),
                8 => case.expectation.snapshots = Some(PathBuf::from("unsupported.snap")),
                9 => case.expectation.snapshot_profiles.push("unsupported".to_owned()),
                10 => case.expectation.ast_profile = Some("unsupported".to_owned()),
                11 => case.expectation.tokens.push(TokenExpectation {
                    kind: "identifier".to_owned(), lexeme: "x".to_owned(), span_start: None, span_end: None,
                    span_start_line: None, span_start_col: None, span_end_line: None, span_end_col: None,
                }),
                12 => case.expectation.stable_detail_key = Some("unexpected".to_owned()),
                13 => case.expectation.expected_outcome = ExpectedOutcome::Fail,
                14 => {
                    case.expectation.expected_outcome = ExpectedOutcome::Fail;
                    case.expectation.stable_detail_key = Some(String::new());
                }
                _ => unreachable!(),
            }
            assert!(!runner::is_active_declaration_symbol(&case), "mutation {mutation}");
            let mut invalid = plan.clone();
            invalid.cases.push(case.clone());
            assert!(runner::validate_active_declaration_symbol_tags(&root, &invalid)
                .iter().any(|diagnostic| diagnostic.path == case.expectation_path), "mutation {mutation}");
            assert!(!runner::active_declaration_symbol_cases(&invalid).any(|active| active.id == case.id));
        }
        std::fs::remove_dir_all(original.source_path.parent().unwrap()).unwrap();
    }

    #[test]
    fn generic_module_producer_boundaries_preserve_lower_diagnostics() {
        let (root, plan) = step5c6_plan();
        let (mut case, _) = copied_case(&plan,
            "pass_declaration_symbol_branch_import_form_001", "producer_probe");
        std::fs::write(&case.source_path, "import parser.{type_fixtures};\n").unwrap();
        let missing_index = runner::declaration_symbol::run_declaration_symbol_case(
            case.source_path.parent().unwrap(), &case, 80_304);
        assert_eq!(missing_index.status, DeclarationSymbolCaseStatus::Failed);
        assert_eq!(missing_index.actual_detail_keys, ["declaration_symbol.module_semantics.input"]);
        case.expectation.domain = "modules.visibility".to_owned();
        let mismatch = runner::declaration_symbol::run_declaration_symbol_case(&root, &case, 80_304);
        assert_eq!(mismatch.status, DeclarationSymbolCaseStatus::Failed);
        assert_eq!(mismatch.actual_detail_keys, ["declaration_symbol.private_theorem.input"]);
        case.expectation.domain = "modules.import".to_owned();
        std::fs::write(&case.source_path, "import parser.{type_fixtures;\n").unwrap();
        let frontend = runner::shared::run_frontend(&root, &case, 80_304).unwrap();
        assert!(!frontend.diagnostics.is_empty());
        let malformed = runner::declaration_symbol::run_declaration_symbol_case(&root, &case, 80_304);
        assert_eq!(malformed.status, DeclarationSymbolCaseStatus::Failed);
        assert_eq!(malformed.actual_detail_keys, runner::shared::frontend_detail_keys(&case, &frontend.diagnostics));
        std::fs::remove_dir_all(case.source_path.parent().unwrap()).unwrap();
    }

    #[test]
    fn shared_execution_retains_order_ordinals_failures_and_exact_vectors() {
        let (_, plan) = step5c6_plan();
        let cases = [&plan.cases[1], &plan.cases[0], &plan.cases[2]];
        let mut diagnostics = vec![ValidationDiagnostic::error("z", "test", "E", "existing", "existing")];
        let results = runner::shared::run_admitted_cases(cases, &mut diagnostics,
            |case, ordinal| (case.id.clone(), ordinal),
            |_, (_, ordinal)| (*ordinal != 1).then(|| ValidationDiagnostic::error(
                format!("{ordinal}"), "test", "E", format!("failure.{ordinal}"), "failure")), 1);
        assert_eq!(results, cases.into_iter().enumerate().map(|(ordinal, case)|
            (case.id.clone(), ordinal)).collect::<Vec<_>>());
        assert_eq!(diagnostics.iter().map(|diagnostic| diagnostic.detail_key.as_str()).collect::<Vec<_>>(),
            ["failure.0", "failure.2", "existing"]);
        let keys = vec!["first".to_owned(), "second".to_owned()];
        assert!(runner::shared::detail_keys_match(ExpectedOutcome::Fail, &keys, &keys));
        for expected in [vec!["second".to_owned(), "first".to_owned()], vec!["first".to_owned()], Vec::new()] {
            assert!(!runner::shared::detail_keys_match(ExpectedOutcome::Fail, &keys, &expected));
        }
        assert!(!runner::shared::detail_keys_match(ExpectedOutcome::Pass, &keys, &keys));
    }
}
