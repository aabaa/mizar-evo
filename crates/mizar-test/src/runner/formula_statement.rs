use std::path::Path;

use mizar_checker::type_checker::{SourceVariableSemanticsChecker, SourceVariableSemanticsInput};
use mizar_resolve::env::SymbolEnv;
use mizar_resolve::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
use mizar_resolve::resolved_ast::ModuleId;
use mizar_syntax::SurfaceAst;

use crate::diagnostic::ValidationDiagnostic;
use crate::expectation::{ExpectedOutcome, PipelinePhase};
use crate::harness::{TestCase, TestPlan};
use crate::staged_model::Stage;

use super::shared::{FrontendRun, frontend_detail_keys, resolver_symbol_collection, run_frontend};
use super::syntax_smoke::workspace_relative_source;
use super::{FormulaStatementCaseResult, FormulaStatementCaseStatus};

const ACTIVE_FORMULA_STATEMENT_TAG: &str = "active_formula_statement";
const DUPLICATE_BINDING_FRONTEND_KEY: &str = "frontend:lexing:ScopeSkeleton(DuplicateBindingName)";
const DUPLICATE_GENERALIZATION_KEY: &str = "variables.let.duplicate_generalization";

const STEP5C5_NEGATED_CASE: (&str, Stage, Option<&str>) = (
    "pass_formula_statement_pred_negated_application_001",
    Stage::FormulaStatement,
    None,
);

pub(super) fn is_step5c5_negated_candidate(case: &TestCase) -> bool {
    let id = STEP5C5_NEGATED_CASE.0;
    case.id.0 == id
        || case.expectation.id.0 == id
        || case
            .source_path
            .file_name()
            .is_some_and(|name| name == format!("{id}.miz").as_str())
        || case
            .expectation_path
            .file_name()
            .is_some_and(|name| name == format!("{id}.expect.toml").as_str())
}

const STEP5C8_CASES: [(&str, Stage, Option<&str>); 7] = [
    (
        "pass_formula_statement_connective_precedence_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "fail_type_elaboration_formula_unbound_free_variable_001",
        Stage::TypeElaboration,
        Some("formulas.free_variable_unbound"),
    ),
    (
        "fail_parse_only_iff_unparenthesized_chain_001",
        Stage::ParseOnly,
        Some("formulas.iff.unparenthesized_chain"),
    ),
    (
        "pass_formula_statement_iff_parenthesized_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_is_type_assertion_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_existential_multi_witness_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_nested_quantifier_st_holds_001",
        Stage::FormulaStatement,
        None,
    ),
];

const STEP5C9_CASES: [(&str, Stage, Option<&str>); 8] = [
    (
        "pass_formula_statement_consider_choice_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_now_diffuse_statement_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_given_existential_assumption_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_hereby_diffuse_conclusion_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_iterative_equality_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "pass_formula_statement_per_cases_suppose_001",
        Stage::FormulaStatement,
        None,
    ),
    (
        "fail_proof_verification_per_cases_incomplete_001",
        Stage::ProofVerification,
        Some("theorems.per_cases.incomplete_case_split"),
    ),
    (
        "pass_formula_statement_then_hence_linking_001",
        Stage::FormulaStatement,
        None,
    ),
];

pub(super) const STEP5C10_CASES: [(&str, Stage, Option<&str>); 6] = [
    (
        "pass_proof_verification_lemma_reference_001",
        Stage::ProofVerification,
        None,
    ),
    (
        "fail_type_elaboration_unknown_reference_label_001",
        Stage::TypeElaboration,
        Some("theorems.reference.unknown_label"),
    ),
    (
        "fail_formula_statement_assume_without_antecedent_001",
        Stage::FormulaStatement,
        Some("theorems.skeleton.assumption_without_antecedent"),
    ),
    (
        "fail_formula_statement_conclusion_mismatch_001",
        Stage::FormulaStatement,
        Some("theorems.skeleton.conclusion_mismatch"),
    ),
    (
        "fail_formula_statement_incomplete_proof_001",
        Stage::FormulaStatement,
        Some("theorems.skeleton.incomplete_proof"),
    ),
    (
        "pass_proof_verification_theorem_status_open_assumed_001",
        Stage::ProofVerification,
        None,
    ),
];

pub(super) fn is_step5c10_candidate(case: &TestCase) -> bool {
    STEP5C10_CASES.iter().any(|(id, _, _)| {
        case.id.0 == *id
            || case
                .source_path
                .file_name()
                .is_some_and(|name| name == format!("{id}.miz").as_str())
            || case
                .expectation_path
                .file_name()
                .is_some_and(|name| name == format!("{id}.expect.toml").as_str())
    })
}

pub(super) fn is_step5c9_candidate(case: &TestCase) -> bool {
    STEP5C9_CASES.iter().any(|(id, _, _)| {
        case.id.0 == *id
            || case.expectation.id.0 == *id
            || case
                .source_path
                .file_name()
                .is_some_and(|name| name == format!("{id}.miz").as_str())
            || case
                .expectation_path
                .file_name()
                .is_some_and(|name| name == format!("{id}.expect.toml").as_str())
    })
}

pub(super) fn is_step5c8_candidate(case: &TestCase) -> bool {
    STEP5C8_CASES.iter().any(|(id, _, _)| {
        case.id.0 == *id
            || case
                .source_path
                .file_name()
                .is_some_and(|name| name == format!("{id}.miz").as_str())
            || case
                .expectation_path
                .file_name()
                .is_some_and(|name| name == format!("{id}.expect.toml").as_str())
    })
}

pub(super) fn step5_formula_admitted(root: Option<&Path>, case: &TestCase) -> bool {
    let Some((id, stage, key)) = STEP5C8_CASES
        .iter()
        .chain(STEP5C9_CASES.iter())
        .chain(STEP5C10_CASES.iter())
        .chain(std::iter::once(&STEP5C5_NEGATED_CASE))
        .find(|(id, _, _)| case.id.0 == *id)
    else {
        return false;
    };
    let outcome = if key.is_some() {
        ExpectedOutcome::Fail
    } else {
        ExpectedOutcome::Pass
    };
    let directory = if key.is_some() { "fail" } else { "pass" };
    let folder = if *id == STEP5C5_NEGATED_CASE.0 {
        "predicates"
    } else if STEP5C9_CASES
        .iter()
        .chain(STEP5C10_CASES.iter())
        .any(|(candidate, _, _)| candidate == id)
    {
        "theorems"
    } else {
        "formulas"
    };
    let source = format!("tests/miz/{directory}/{folder}/{id}.miz");
    let sidecar = Path::new(&source).with_extension("expect.toml");
    let phase = match (id, stage) {
        (id, _) if *id == STEP5C10_CASES[0].0 => PipelinePhase::VcGeneration,
        (id, _) if *id == STEP5C10_CASES[5].0 => PipelinePhase::StatementCheck,
        (_, Stage::ParseOnly) => PipelinePhase::Parse,
        (_, Stage::TypeElaboration) => PipelinePhase::Resolve,
        (_, Stage::ProofVerification) => PipelinePhase::Verification,
        _ => PipelinePhase::StatementCheck,
    };
    case.expectation.id == case.id
        && ((*id != STEP5C9_CASES[7].0 && *id != STEP5C5_NEGATED_CASE.0)
            || (case.expectation.kind == crate::expectation::TestKind::Pass
                && case.expectation.domain
                    == if *id == STEP5C5_NEGATED_CASE.0 {
                        "predicates.negation"
                    } else {
                        "theorems.linking"
                    }
                && case.expectation.spec_refs.len() == 1
                && case.expectation.spec_refs[0].0
                    == if *id == STEP5C5_NEGATED_CASE.0 {
                        "spec.en.09.predicates.application.negation"
                    } else {
                        "spec.en.15.statements.linking.then_hence"
                    }
                && case.expectation.failure_category.is_none()
                && case.expectation.rejection_reason.is_none()
                && case.expectation.declaration_symbol_payloads.is_empty()
                && case.expectation.ast_profile.is_none()
                && case.expectation.snapshot_profiles.is_empty()
                && case.expectation.tokens.is_empty()
                && case.expectation.origin.is_none()
                && case.expectation.architecture22.is_none()))
        && case.source_path.ends_with(&source)
        && case.expectation_path.ends_with(&sidecar)
        && case.expectation.source == Path::new(&source).file_name().unwrap()
        && case.expectation.stage == *stage
        && case.expectation.expected_phase == Some(phase)
        && case.expectation.expected_outcome == outcome
        && case.expectation.stable_detail_key.as_deref() == *key
        && case.expectation.diagnostic_codes.is_empty()
        && case.expectation.diagnostic_payloads.is_empty()
        && case.expectation.snapshots.is_none()
        && case.expectation.tags == [format!("active_{}", stage.as_str())]
        && root.is_none_or(|root| {
            workspace_relative_source(root, &case.source_path).as_deref() == Some(source.as_str())
                && workspace_relative_source(root, &case.expectation_path)
                    .is_some_and(|actual| Path::new(&actual) == sidecar)
        })
}

const EXACT_FORMULA_STATEMENT_CASES: [(&str, &str, ExpectedOutcome); 7] = [
    (
        "pass_formula_statement_deffunc_defpred_local_001",
        "tests/miz/pass/variables/pass_formula_statement_deffunc_defpred_local_001.miz",
        ExpectedOutcome::Pass,
    ),
    (
        "pass_formula_statement_let_such_that_assumption_001",
        "tests/miz/pass/variables/pass_formula_statement_let_such_that_assumption_001.miz",
        ExpectedOutcome::Pass,
    ),
    (
        "pass_formula_statement_set_local_constant_take_001",
        "tests/miz/pass/variables/pass_formula_statement_set_local_constant_take_001.miz",
        ExpectedOutcome::Pass,
    ),
    (
        "pass_formula_statement_reconsider_builtin_widening_001",
        "tests/miz/pass/variables/pass_formula_statement_reconsider_builtin_widening_001.miz",
        ExpectedOutcome::Pass,
    ),
    (
        "fail_formula_statement_duplicate_generalization_001",
        "tests/miz/fail/variables/fail_formula_statement_duplicate_generalization_001.miz",
        ExpectedOutcome::Fail,
    ),
    (
        "fail_formula_statement_take_non_existential_thesis_001",
        "tests/miz/fail/variables/fail_formula_statement_take_non_existential_thesis_001.miz",
        ExpectedOutcome::Fail,
    ),
    (
        "pass_formula_statement_attr_negated_chain_assertion_001",
        "tests/miz/pass/attributes/pass_formula_statement_attr_negated_chain_assertion_001.miz",
        ExpectedOutcome::Pass,
    ),
];

pub(super) fn is_active_formula_statement(workspace_root: &Path, case: &TestCase) -> bool {
    if super::proof_verification::is_step5c14_return_candidate(case)
        || super::proof_verification::is_step5c5_phrase_candidate(case)
        || super::type_elaboration::is_step5c5_predicate_duplicate_candidate(case)
        || super::type_elaboration::is_step5c5_argument_candidate(case)
        || super::type_elaboration::is_step5c3_argument_candidate(case)
        || super::type_elaboration::is_step5c4_dependent_candidate(case)
        || super::type_elaboration::is_step5c6_alias_candidate(case)
        || super::type_elaboration::is_step5c7_candidate(case)
        || super::is_step5c14_static_candidate(case)
        || super::is_step5c12_candidate(case)
        || super::is_step5c13_overload_candidate(case)
        || super::is_step5c11_registration_candidate(case)
        || super::proof_verification::is_step5c11_proof_candidate(case)
    {
        return false;
    }
    if super::parse_only::is_step5c11_parse_candidate(case) {
        return false;
    }
    if is_step5c5_negated_candidate(case)
        || is_step5c8_candidate(case)
        || is_step5c9_candidate(case)
        || is_step5c10_candidate(case)
    {
        return case.expectation.stage == Stage::FormulaStatement
            && step5_formula_admitted(Some(workspace_root), case);
    }
    exact_formula_statement_case(workspace_root, case).is_some()
        && case.expectation.tags.as_slice() == [ACTIVE_FORMULA_STATEMENT_TAG]
        && case.expectation.stage == Stage::FormulaStatement
        && case.expectation.expected_phase == Some(PipelinePhase::StatementCheck)
        && case
            .source_path
            .extension()
            .is_some_and(|extension| extension == "miz")
}

pub(super) fn validate_step5_formula_admission(
    workspace_root: &Path,
    plan: &TestPlan,
) -> Vec<ValidationDiagnostic> {
    let mut diagnostics = Vec::new();
    for (task, rows) in [
        (5, std::slice::from_ref(&STEP5C5_NEGATED_CASE)),
        (8, STEP5C8_CASES.as_slice()),
        (9, STEP5C9_CASES.as_slice()),
        (10, STEP5C10_CASES.as_slice()),
    ] {
        for (id, _, key) in rows {
            let directory = if key.is_some() { "fail" } else { "pass" };
            let folder = match task {
                5 => "predicates",
                8 => "formulas",
                _ => "theorems",
            };
            let source = format!("tests/miz/{directory}/{folder}/{id}.miz");
            if workspace_root.join(&source).is_file()
                && plan
                    .cases
                    .iter()
                    .filter(|case| {
                        case.id.0 == *id && step5_formula_admitted(Some(workspace_root), case)
                    })
                    .count()
                    != 1
            {
                diagnostics.push(ValidationDiagnostic::error(
                    Path::new(&source),
                    "formula_statement",
                    match task {
                        5 => "E-FORMULAS-STEP5C5-INVENTORY",
                        10 => "E-FORMULAS-STEP5C10-INVENTORY",
                        9 => "E-FORMULAS-STEP5C9-INVENTORY",
                        _ => "E-FORMULAS-STEP5C8-INVENTORY",
                    },
                    format!("formulas.step5c{task}_inventory.{id}"),
                    "The formula bridge requires exactly one authenticated mapped row",
                ));
            }
        }
    }
    for case in plan.cases.iter().filter(|case| {
        is_step5c5_negated_candidate(case)
            || is_step5c8_candidate(case)
            || is_step5c9_candidate(case)
            || is_step5c10_candidate(case)
    }) {
        if !step5_formula_admitted(Some(workspace_root), case) {
            let task = if is_step5c5_negated_candidate(case) {
                5
            } else if is_step5c10_candidate(case) {
                10
            } else if is_step5c9_candidate(case) {
                9
            } else {
                8
            };
            diagnostics.push(ValidationDiagnostic::error(
                &case.expectation_path,
                "formula_statement",
                match task {
                    5 => "E-FORMULAS-STEP5C5-ADMISSION",
                    10 => "E-FORMULAS-STEP5C10-ADMISSION",
                    9 => "E-FORMULAS-STEP5C9-ADMISSION",
                    _ => "E-FORMULAS-STEP5C8-ADMISSION",
                },
                format!("formulas.step5c{task}_admission.{}", case.id.0),
                "Formula bridge metadata or workspace path does not match its mapped row",
            ));
        }
    }
    diagnostics
}

pub(super) fn validate_active_formula_statement_tags(
    workspace_root: &Path,
    plan: &TestPlan,
) -> Vec<ValidationDiagnostic> {
    let mut diagnostics = validate_step5_formula_admission(workspace_root, plan);
    for case in plan.cases.iter().filter(|case| {
        !is_step5c5_negated_candidate(case)
            && !is_step5c8_candidate(case)
            && !is_step5c9_candidate(case)
            && !is_step5c10_candidate(case)
            && (active_tag_count(case) > 0
                || EXACT_FORMULA_STATEMENT_CASES
                    .iter()
                    .any(|(id, _, _)| case.id.0 == *id))
    }) {
        if !is_active_formula_statement(workspace_root, case) {
            diagnostics.push(ValidationDiagnostic::error(
                &case.expectation_path,
                "formula_statement",
                "E-FORMULA-STATEMENT-ACTIVE-GATE",
                format!("formula_statement.active_gate.{}", case.id.0),
                "Step 5C.1 formula-statement admission requires one exact id/source row, one active_formula_statement tag, a .miz pass/fail expectation, stage formula_statement, and phase statement_check",
            ));
        }
        if !case.expectation.diagnostic_codes.is_empty() {
            diagnostics.push(ValidationDiagnostic::error(
                &case.expectation_path,
                "formula_statement",
                "E-FORMULA-STATEMENT-PUBLIC-DIAGNOSTIC-CODES",
                format!("formula_statement.public_codes.{}", case.id.0),
                "active_formula_statement cases must keep diagnostic_codes empty; use stable_detail_key for the frozen internal detail key",
            ));
        }
    }
    for (id, source, _) in EXACT_FORMULA_STATEMENT_CASES {
        let count = plan
            .cases
            .iter()
            .filter(|case| {
                case.id.0 == id
                    && workspace_relative_source(workspace_root, &case.source_path)
                        .is_some_and(|actual| actual == source)
            })
            .count();
        if count != 1 {
            diagnostics.push(ValidationDiagnostic::error(
                Path::new(source),
                "formula_statement",
                "E-FORMULA-STATEMENT-EXACT-INVENTORY",
                format!("formula_statement.inventory.{id}"),
                format!(
                    "Step 5C.1 formula-statement row `{id}` must occur exactly once; found {count}"
                ),
            ));
        }
    }
    diagnostics
}

pub(super) fn run_formula_statement_case(
    workspace_root: &Path,
    case: &TestCase,
    ordinal: usize,
) -> FormulaStatementCaseResult {
    let actual_detail_keys = match run_frontend(workspace_root, case, ordinal) {
        Ok(output) => formula_statement_detail_keys(workspace_root, case, output),
        Err(error) => vec![format!("frontend_error:{error}")],
    };
    let expected_detail_keys = expected_detail_keys(case);
    let status = if super::shared::detail_keys_match(
        case.expectation.expected_outcome,
        &actual_detail_keys,
        &expected_detail_keys,
    ) {
        FormulaStatementCaseStatus::Passed
    } else {
        FormulaStatementCaseStatus::Failed
    };
    FormulaStatementCaseResult {
        id: case.id.clone(),
        expectation_path: case.expectation_path.clone(),
        status,
        actual_detail_keys,
    }
}

pub(super) fn formula_statement_failure_diagnostic(
    case: &TestCase,
    result: &FormulaStatementCaseResult,
) -> ValidationDiagnostic {
    ValidationDiagnostic::error(
        &case.expectation_path,
        "formula_statement",
        "E-FORMULA-STATEMENT-ASSERT",
        format!("formula_statement.{}", case.id.0),
        format!(
            "formula-statement case `{}` expected detail keys {:?} but got {:?}",
            case.id.0,
            expected_detail_keys(case),
            result.actual_detail_keys
        ),
    )
}

fn formula_statement_detail_keys(
    workspace_root: &Path,
    case: &TestCase,
    output: FrontendRun,
) -> Vec<String> {
    if is_step5c5_negated_candidate(case) {
        if !step5_formula_admitted(Some(workspace_root), case) {
            return vec!["formulas.invalid_admission".to_owned()];
        }
        return super::source_registration_inputs(workspace_root, case, output)
            .and_then(|(source, typed, symbols)| {
                mizar_checker::type_checker::TermFormulaChecker::check_source_predicate_statements(
                    &source, &symbols, &typed,
                )
                .map(|_| ())
            })
            .err()
            .into_iter()
            .collect();
    }
    let frontend_keys = frontend_detail_keys(case, &output.diagnostics);
    let Some(ast) = output.ast else {
        return if frontend_keys.is_empty() {
            vec!["formula_statement.lower_stage.no_ast".to_owned()]
        } else {
            lower_stage_keys(frontend_keys)
        };
    };
    let resolver = resolver_symbol_collection(workspace_root, case, &ast);
    if !resolver.detail_keys.is_empty() {
        return resolver
            .detail_keys
            .into_iter()
            .map(|key| format!("formula_statement.lower_stage.{key}"))
            .collect();
    }
    if is_step5c8_candidate(case) || is_step5c9_candidate(case) || is_step5c10_candidate(case) {
        if !step5_formula_admitted(Some(workspace_root), case) {
            return vec!["formulas.invalid_admission".to_owned()];
        }
        let checked = if is_step5c10_candidate(case) {
            super::proof_verification::theorem_ast_output(
                &ast,
                &resolver.module,
                &resolver.env,
                PipelinePhase::StatementCheck,
                super::shared::snapshot_id(0),
                None,
            )
            .map(|_| ())
        } else if is_step5c9_candidate(case) {
            check_formula_ast_with_organization(&ast, &resolver.module, &resolver.env, true)
                .and_then(|complete| {
                    complete
                        .then_some(())
                        .ok_or_else(|| "theorems.per_cases.incomplete_case_split".to_owned())
                })
        } else {
            check_formula_ast(&ast, &resolver.module, &resolver.env)
        };
        let mut semantics = checked.err().into_iter().collect::<Vec<_>>();
        if semantics.is_empty()
            && is_step5c9_candidate(case)
            && case.expectation.expected_outcome == ExpectedOutcome::Pass
        {
            semantics.extend(
                super::native_conversion_handoff(&ast, &resolver.module, &resolver.env)
                    .and_then(|handoff| super::native_proof_intent_observation(&handoff))
                    .err(),
            );
        }
        if semantics.is_empty()
            && matches!(
                case.id.0.as_str(),
                "pass_formula_statement_existential_multi_witness_001"
                    | "pass_formula_statement_then_hence_linking_001"
                    | "pass_formula_statement_given_existential_assumption_001"
                    | "pass_formula_statement_hereby_diffuse_conclusion_001"
                    | "pass_formula_statement_now_diffuse_statement_001"
                    | "pass_formula_statement_consider_choice_001"
                    | "pass_formula_statement_per_cases_suppose_001"
                    | "pass_formula_statement_iff_parenthesized_001"
                    | "pass_formula_statement_iterative_equality_001"
                    | "pass_formula_statement_is_type_assertion_001"
            )
        {
            semantics.extend(
                super::native_conversion_handoff(&ast, &resolver.module, &resolver.env)
                    .and_then(|handoff| super::native_witness_goal_observation(&handoff))
                    .err(),
            );
        }
        return reconcile_frontend_and_semantics(frontend_keys, semantics);
    }
    if case.id.0 == "pass_formula_statement_attr_negated_chain_assertion_001"
        && is_active_formula_statement(workspace_root, case)
    {
        let keys = super::type_elaboration::source_attribute_semantics_detail_keys(
            &ast,
            resolver.module.clone(),
            &resolver.env,
        );
        return reconcile_frontend_and_semantics(frontend_keys, keys);
    }
    let mut semantics =
        source_variable_semantics_detail_keys(&ast, &resolver.module, &resolver.env);
    if semantics.is_empty()
        && case.id.0 == "pass_formula_statement_reconsider_builtin_widening_001"
        && is_active_formula_statement(workspace_root, case)
    {
        let checked = (|| -> Result<(), String> {
            use mizar_checker::{
                type_checker::{CoercionRequestKind, TypeFactQueryEngine, TypeFactQueryStatus},
                typed_ast::CoercionStatus,
            };
            let handoff = super::native_conversion_handoff(&ast, &resolver.module, &resolver.env)?;
            let (requests, output, queries) = handoff
                .check_conversions()
                .map_err(|_| "native reconsider check failed".to_owned())?;
            if requests.len() != 1
                || requests[0].kind != CoercionRequestKind::Widening
                || output.coercions().len() != 1
                || output.coercions().iter().any(|(_, row)| {
                    row.status != CoercionStatus::Candidate || row.site != requests[0].site
                })
                || queries.len() != 1
                || queries[0].status() != TypeFactQueryStatus::Satisfied
                || queries[0].query().subject != requests[0].site
                || TypeFactQueryEngine::new(output.facts()).query(queries[0].query().clone())
                    != queries[0]
                || !output.initial_obligations().is_empty()
                || !output.diagnostics().is_empty()
            {
                return Err("native reconsider widening classification mismatch".to_owned());
            }
            super::native_witness_goal_observation(&handoff).map(|_| ())
        })();
        semantics.extend(checked.err());
    }
    if semantics.is_empty()
        && matches!(
            case.id.0.as_str(),
            "pass_formula_statement_set_local_constant_take_001"
                | "pass_formula_statement_let_such_that_assumption_001"
        )
        && is_active_formula_statement(workspace_root, case)
    {
        semantics.extend(
            super::native_conversion_handoff(&ast, &resolver.module, &resolver.env)
                .and_then(|handoff| {
                    super::native_proof_intent_observation(&handoff)?;
                    super::native_witness_goal_observation(&handoff)
                })
                .err(),
        );
    }
    reconcile_frontend_and_semantics(frontend_keys, semantics)
}

fn check_formula_ast(
    ast: &SurfaceAst,
    module: &ModuleId,
    symbols: &SymbolEnv,
) -> Result<(), String> {
    check_formula_ast_with_organization(ast, module, symbols, false).map(|_| ())
}

pub(super) fn check_formula_ast_with_organization(
    ast: &SurfaceAst,
    module: &ModuleId,
    symbols: &SymbolEnv,
    organization: bool,
) -> Result<bool, String> {
    use mizar_resolve::labels::{LabelResolver, ProofLabelSourceCollector};
    let input = SourceVariableScopeInput::new(ast, module, symbols);
    let scope = if organization {
        SourceVariableScopeResolver::resolve_proof_occurrences(input)
    } else {
        SourceVariableScopeResolver::resolve_occurrences(input)
    }
    .map_err(|error| format!("formulas.scope:{error:?}"))?;
    let bindings = SourceVariableSemanticsChecker::occurrence_binding_env(&scope);
    let typed = super::type_elaboration::step5c8_formula_typed_ast(
        ast,
        module,
        symbols,
        &scope,
        &bindings,
        organization,
    )?;
    let arena = mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(ast, module)
        .map_err(|error| error.to_string())?;
    let owner = symbols
        .symbols()
        .iter()
        .find(|entry| entry.kind() == mizar_resolve::env::SymbolKind::Theorem)
        .ok_or("formulas.theorem_owner_missing")?;
    let namespace = mizar_resolve::env::NamespacePath::new(module.path().as_str());
    let labels = ProofLabelSourceCollector::new(
        ast,
        module,
        namespace.clone(),
        owner.contribution(),
        &arena,
    )
    .and_then(|collector| {
        if organization {
            collector.collect_with_proof_organization()
        } else {
            collector.collect_with_let_conditions()
        }
    })
    .map_err(|error| error.to_string())?;
    let resolved =
        LabelResolver::new(labels.projections()).resolve(module, &namespace, labels.references());
    if organization {
        SourceVariableSemanticsChecker::check_proof_organization(
            &typed, &scope, symbols, &labels, &resolved,
        )
    } else {
        SourceVariableSemanticsChecker::check_formula_statements(
            &typed, &scope, symbols, &labels, &resolved,
        )
        .map(|_| true)
    }
}

fn lower_stage_keys(keys: Vec<String>) -> Vec<String> {
    keys.into_iter()
        .map(|key| format!("formula_statement.lower_stage.{key}"))
        .collect()
}

fn reconcile_frontend_and_semantics(
    frontend_keys: Vec<String>,
    semantics: Vec<String>,
) -> Vec<String> {
    if semantics.as_slice() == [DUPLICATE_GENERALIZATION_KEY] {
        if frontend_keys.as_slice() == [DUPLICATE_BINDING_FRONTEND_KEY] {
            return semantics;
        }
        if frontend_keys.is_empty() {
            return vec![
                "formula_statement.lower_stage.missing_duplicate_binding_diagnostic".to_owned(),
            ];
        }
    }
    if frontend_keys.is_empty() {
        semantics
    } else {
        lower_stage_keys(frontend_keys)
    }
}

pub(super) fn source_variable_semantics_detail_keys(
    ast: &SurfaceAst,
    module: &ModuleId,
    symbols: &SymbolEnv,
) -> Vec<String> {
    let resolved = match SourceVariableScopeResolver::resolve(SourceVariableScopeInput::new(
        ast, module, symbols,
    )) {
        Ok(resolved) => resolved,
        Err(error) => {
            let detail_key = error.detail_key().unwrap_or(match error {
                mizar_resolve::names::SourceVariableScopeError::SourceMismatch => {
                    "variables.source.source_mismatch"
                }
                mizar_resolve::names::SourceVariableScopeError::ModuleMismatch => {
                    "variables.source.module_mismatch"
                }
                mizar_resolve::names::SourceVariableScopeError::RecoveredSyntax => {
                    "variables.source.recovered_syntax"
                }
                mizar_resolve::names::SourceVariableScopeError::UnresolvedReference => {
                    "variables.source.unresolved_reference"
                }
                mizar_resolve::names::SourceVariableScopeError::ArityMismatch => {
                    "variables.source.arity_mismatch"
                }
                _ => "variables.source.invalid_shape",
            });
            return vec![detail_key.to_owned()];
        }
    };
    SourceVariableSemanticsChecker::check(SourceVariableSemanticsInput::new(&resolved))
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.detail_key().to_owned())
        .collect()
}

fn exact_formula_statement_case(
    workspace_root: &Path,
    case: &TestCase,
) -> Option<(&'static str, &'static str, ExpectedOutcome)> {
    EXACT_FORMULA_STATEMENT_CASES
        .iter()
        .copied()
        .find(|(id, source, outcome)| {
            case.id.0 == *id
                && workspace_relative_source(workspace_root, &case.source_path)
                    .is_some_and(|actual| actual == *source)
                && case.expectation.expected_outcome == *outcome
        })
}

fn active_tag_count(case: &TestCase) -> usize {
    case.expectation
        .tags
        .iter()
        .filter(|tag| tag.as_str() == ACTIVE_FORMULA_STATEMENT_TAG)
        .count()
}

fn expected_detail_keys(case: &TestCase) -> Vec<String> {
    case.expectation.stable_detail_key.iter().cloned().collect()
}

#[cfg(test)]
pub(super) fn step5c8_test_frontend(source: &str) -> FrontendRun {
    test_frontend_with_parser(source, mizar_frontend::parsing::MizarParserSeam)
}

#[cfg(test)]
pub(super) fn test_frontend_with_parser(
    source: &str,
    parser: impl mizar_frontend::parsing::ParserSeam<
        Ast = SurfaceAst,
        Diagnostic = mizar_syntax::SyntaxDiagnostic,
    >,
) -> FrontendRun {
    use mizar_frontend::{
        orchestration::Frontend,
        source::{FrontendSourceLoader, SourceUnitRequest},
    };
    use mizar_session::{
        DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId, SourceInput,
        SourceOriginInput,
    };
    let temporary = std::process::Command::new("mktemp")
        .arg("-d")
        .output()
        .unwrap();
    assert!(temporary.status.success());
    let root = std::path::PathBuf::from(String::from_utf8(temporary.stdout).unwrap().trim());
    std::fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/formula_mutation.miz");
    std::fs::write(&path, source).unwrap();
    let output = Frontend::new(
        FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
        super::ParseOnlyImportProvider,
        parser,
    )
    .run(
        SourceUnitRequest {
            snapshot: super::shared::snapshot_id(5800),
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
    FrontendRun {
        source_text: source.into(),
        ast: output.ast,
        ast_snapshot: None,
        diagnostics: output.diagnostics,
        bound_source: None,
    }
}

#[cfg(test)]
pub(super) fn step5c8_test_frontend_for_case(
    source: &str,
    workspace_root: &Path,
    case: &TestCase,
    ids: &mizar_session::InMemorySessionIdAllocator,
) -> FrontendRun {
    use mizar_frontend::source::SourceUnitLoader;
    use mizar_session::{Edition, ModulePath, PackageId, SourceInput, SourceOriginInput};
    let temporary = std::process::Command::new("mktemp")
        .arg("-d")
        .output()
        .unwrap();
    assert!(temporary.status.success());
    let root = std::path::PathBuf::from(String::from_utf8(temporary.stdout).unwrap().trim());
    std::fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/source.miz");
    std::fs::write(&path, source).unwrap();
    let loader = mizar_frontend::source::FrontendSourceLoader::new(
        mizar_session::DiskSourceLoader::new(&root),
    );
    let loaded = loader
        .load_source_unit(
            mizar_frontend::source::SourceUnitRequest {
                snapshot: super::shared::snapshot_id(5800),
                input: SourceInput {
                    package_id: PackageId::new("mizar-test-corpus"),
                    module_path: ModulePath::new(super::shared::module_path(
                        workspace_root,
                        &case.source_path,
                    )),
                    normalized_path: mizar_session::normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Disk { path: path.clone() },
                },
            },
            ids,
        )
        .unwrap();
    let expected = loaded.clone();
    let (output, witness) = mizar_frontend::orchestration::Frontend::new(
        loader,
        super::ParseOnlyImportProvider,
        mizar_frontend::parsing::MizarParserSeam,
    )
    .run_loaded_with_comment_metadata(loaded, source)
    .unwrap();
    let bound_source =
        mizar_resolve::resolved_ast::SurfaceResolvedArena::lower_edition_bound_frontend(
            &output,
            Some(&expected),
            witness.as_ref(),
        )
        .ok();
    std::fs::remove_dir_all(root).unwrap();
    FrontendRun {
        source_text: output.source.source_text,
        ast: output.ast,
        ast_snapshot: None,
        diagnostics: output.diagnostics,
        bound_source,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use crate::expectation::{ExpectedOutcome, PipelinePhase};
    use crate::harness::{DiscoveryConfig, TestProfile, ValidationMode, build_test_plan};

    use super::{
        DUPLICATE_BINDING_FRONTEND_KEY, DUPLICATE_GENERALIZATION_KEY,
        EXACT_FORMULA_STATEMENT_CASES, is_active_formula_statement,
        reconcile_frontend_and_semantics, validate_active_formula_statement_tags,
    };

    #[test]
    fn step5c8_through_step5c10_admission_reject_metadata_and_cross_stage_fallback() {
        let root = workspace_root();
        let plan = build_test_plan(&config()).unwrap();
        for (id, _, _) in super::STEP5C8_CASES
            .into_iter()
            .chain(super::STEP5C9_CASES)
            .chain(super::STEP5C10_CASES)
            .chain(std::iter::once(super::STEP5C5_NEGATED_CASE))
        {
            let original = plan.cases.iter().find(|case| case.id.0 == id).unwrap();
            assert!(super::step5_formula_admitted(Some(&root), original), "{id}");
            let mutations: &[fn(&mut crate::harness::TestCase)] = &[
                |case| case.id.0.push_str("_forged"),
                |case| case.expectation.id.0.push_str("_forged"),
                |case| case.source_path = case.source_path.with_file_name("wrong.miz"),
                |case| {
                    case.expectation_path =
                        case.expectation_path.with_file_name("wrong.expect.toml")
                },
                |case| case.expectation.source = "wrong.miz".into(),
                |case| {
                    case.expectation.stage =
                        if case.expectation.stage == crate::staged_model::Stage::ProofVerification {
                            crate::staged_model::Stage::TypeElaboration
                        } else {
                            crate::staged_model::Stage::ProofVerification
                        }
                },
                |case| case.expectation.expected_phase = Some(PipelinePhase::TypeCheck),
                |case| case.expectation.expected_outcome = ExpectedOutcome::MetadataOnly,
                |case| case.expectation.stable_detail_key = Some("wrong".into()),
                |case| case.expectation.diagnostic_codes.push("E-FORGED".into()),
                |case| case.expectation.tags.clear(),
                |case| case.expectation.tags.push(case.expectation.tags[0].clone()),
            ];
            for mutate in mutations {
                let mut case = original.clone();
                mutate(&mut case);
                assert!(
                    super::is_step5c5_negated_candidate(&case)
                        || super::is_step5c8_candidate(&case)
                        || super::is_step5c9_candidate(&case)
                        || super::is_step5c10_candidate(&case)
                );
                assert!(
                    !super::step5_formula_admitted(Some(&root), &case),
                    "{case:?}"
                );
                assert!(!is_active_formula_statement(&root, &case));
                assert!(!super::super::is_active_parse_only(&case));
                assert!(!super::super::is_active_type_elaboration(&case));
                assert!(!super::super::is_active_proof_verification(&case));
            }
            let mut wrong_root = original.clone();
            wrong_root.source_path = root
                .join("alias")
                .join(original.source_path.strip_prefix(&root).unwrap());
            assert!(!super::step5_formula_admitted(Some(&root), &wrong_root));
            let mut missing = plan.clone();
            let task = if super::is_step5c5_negated_candidate(original) {
                5
            } else if super::is_step5c10_candidate(original) {
                10
            } else if super::is_step5c9_candidate(original) {
                9
            } else {
                8
            };
            missing.cases.retain(|case| case.id.0 != id);
            assert!(
                validate_active_formula_statement_tags(&root, &missing)
                    .iter()
                    .any(|d| d.detail_key == format!("formulas.step5c{task}_inventory.{id}"))
            );
            let mut duplicate = plan.clone();
            duplicate.cases.push(original.clone());
            assert!(
                validate_active_formula_statement_tags(&root, &duplicate)
                    .iter()
                    .any(|d| d.detail_key == format!("formulas.step5c{task}_inventory.{id}"))
            );
        }
    }

    fn check_formula_source(source: &str) -> Result<(), String> {
        let root = workspace_root();
        let plan = build_test_plan(&config()).unwrap();
        let case = plan
            .cases
            .iter()
            .find(|case| case.id.0 == super::STEP5C8_CASES[0].0)
            .unwrap();
        let output = super::step5c8_test_frontend(source);
        let ast = output.ast.unwrap();
        let resolver = super::resolver_symbol_collection(&root, case, &ast);
        assert!(
            resolver.detail_keys.is_empty(),
            "{:?}",
            resolver.detail_keys
        );
        super::check_formula_ast(&ast, &resolver.module, &resolver.env)
    }

    fn check_organization_source(source: &str) -> Result<bool, String> {
        let root = workspace_root();
        let plan = build_test_plan(&config()).unwrap();
        let case = plan
            .cases
            .iter()
            .find(|case| case.id.0 == super::STEP5C9_CASES[0].0)
            .unwrap();
        let output = super::step5c8_test_frontend(source);
        if !output.diagnostics.is_empty() {
            return Err(format!("frontend: {:?}", output.diagnostics));
        }
        let ast = output.ast.ok_or("missing AST")?;
        let resolver = super::resolver_symbol_collection(&root, case, &ast);
        if !resolver.detail_keys.is_empty() {
            return Err(format!("resolver: {:?}", resolver.detail_keys));
        }
        super::check_formula_ast_with_organization(&ast, &resolver.module, &resolver.env, true)
    }

    #[test]
    fn step5c9_all_mapped_sources_reach_their_semantic_outcome() {
        let plan = build_test_plan(&config()).unwrap();
        for (ordinal, (id, _, key)) in super::STEP5C9_CASES.into_iter().enumerate() {
            let case = plan.cases.iter().find(|case| case.id.0 == id).unwrap();
            let output = super::run_frontend(&workspace_root(), case, ordinal).unwrap();
            assert!(
                output.diagnostics.is_empty(),
                "{id}: {:?}",
                output.diagnostics
            );
            let ast = output.ast.unwrap();
            let resolver = super::resolver_symbol_collection(&workspace_root(), case, &ast);
            assert!(resolver.detail_keys.is_empty(), "{id}");
            let scope = super::SourceVariableScopeResolver::resolve_proof_occurrences(
                super::SourceVariableScopeInput::new(&ast, &resolver.module, &resolver.env),
            )
            .unwrap();
            assert_eq!(scope.source_id(), ast.source_id);
            assert_eq!(scope.module_id(), &resolver.module);
            assert_eq!(
                super::check_formula_ast_with_organization(
                    &ast,
                    &resolver.module,
                    &resolver.env,
                    true
                ),
                Ok(key.is_none()),
                "{id}"
            );
        }
    }

    #[test]
    fn step5c9_linking_requires_immediate_identity_and_closes_the_goal() {
        let source = "theorem Link: for X,Y being set st X=Y holds X=Y proof let X,Y be set; assume A:X=Y; then X=Y; hence X=Y; end;";
        for valid in [
            source.to_owned(),
            source
                .replace("X", "Left")
                .replace("Y", "Right")
                .replace("A:", "Premise:"),
            source.replace("then X=Y; ", ""),
            source.replace("then X=Y;", "then X=Y; then X=Y;"),
        ] {
            assert_eq!(check_organization_source(&valid), Ok(true), "{valid}");
        }
        for (from, to) in [
            ("st X=Y", "st X=X"),
            ("assume A:X=Y", "assume A:X=X"),
            ("then X=Y", "then Y=X"),
            ("hence X=Y", "hence X=X"),
            ("holds X=Y", "holds X=X"),
            ("let X,Y be set", "let X,Y be object"),
            ("assume A:X=Y; ", ""),
            ("assume A:X=Y; then X=Y; ", ""),
            ("then X=Y", "then X=Y by A"),
            ("hence X=Y", "hence X=Y by A"),
            ("then X=Y;", "then A:X=Y;"),
            ("then X=Y;", "X=Y by Later; Later:X=Y by A;"),
            ("hence X=Y;", "hence X=Y; then X=Y;"),
            ("then X=Y;", "Inner: now thus X=Y by A; end;"),
        ] {
            let changed = source.replace(from, to);
            assert_ne!(changed, source);
            assert!(check_organization_source(&changed).is_err(), "{changed}");
        }
        let unrelated = source
            .replace("holds X=Y", "holds X=X")
            .replace("hence X=Y", "hence X=X");
        assert!(check_organization_source(&unrelated).is_err());
        let take = "theorem Link: for X being set st X=X holds ex Y being set st Y=X proof let X be set; assume A:X=X; take X; then X=X; hence X=X; end;";
        assert_eq!(
            check_organization_source(&take.replace("then X=X; hence X=X;", "thus X=X;")),
            Ok(true)
        );
        assert!(check_organization_source(take).is_err());
        let block = source
            .replace("then X=Y;", "Inner: now thus X=Y by A; end;")
            .replace("hence X=Y;", "thus X=Y by Inner;");
        assert_eq!(check_organization_source(&block), Ok(true));
        let first_hence =
            "theorem Link: for X being set holds X=X proof let X be set; hence X=X; end;";
        assert!(check_organization_source(first_hence).is_err());
    }

    #[test]
    fn step5c9_linking_preserves_source_bindings_and_assumption_label() {
        use mizar_resolve::labels::{LabelProjectionSource, ProofLabelSourceCollector};
        use mizar_resolve::names::SourceVariableBindingKind;
        use mizar_syntax::SurfaceNodeKind;
        let exact = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_then_hence_linking_001.miz"
        );
        let plan = build_test_plan(&config()).unwrap();
        let case = plan
            .cases
            .iter()
            .find(|case| case.id.0 == super::STEP5C9_CASES[7].0)
            .unwrap();
        for (source, variable, label) in [
            (exact.to_owned(), "X", "A1"),
            (
                exact.replace("X", "Value").replace("A1", "Premise"),
                "Value",
                "Premise",
            ),
        ] {
            assert_eq!(check_organization_source(&source), Ok(true));
            let ast = super::step5c8_test_frontend(&source).ast.unwrap();
            let resolver = super::resolver_symbol_collection(&workspace_root(), case, &ast);
            assert!(resolver.detail_keys.is_empty());
            let scope = super::SourceVariableScopeResolver::resolve_proof_occurrences(
                super::SourceVariableScopeInput::new(&ast, &resolver.module, &resolver.env),
            )
            .unwrap();
            let bindings = scope
                .bindings()
                .iter()
                .filter(|binding| binding.spelling() == variable)
                .collect::<Vec<_>>();
            assert_eq!(bindings.len(), 2);
            assert_eq!(bindings[0].kind(), SourceVariableBindingKind::Quantifier);
            assert_eq!(bindings[1].kind(), SourceVariableBindingKind::Let);
            assert_ne!(bindings[0].id(), bindings[1].id());
            let proof_start = source.find("proof").unwrap();
            let references = scope
                .references()
                .iter()
                .filter(|reference| reference.spelling() == variable)
                .collect::<Vec<_>>();
            assert_eq!(references.len(), 10);
            for reference in references {
                let range = reference.range();
                assert_eq!(&source[range.start..range.end], variable);
                assert_eq!(
                    reference.binding(),
                    bindings[usize::from(range.start > proof_start)].id()
                );
            }
            let arena =
                mizar_resolve::resolved_ast::SurfaceResolvedArena::lower(&ast, &resolver.module)
                    .unwrap();
            let owner = resolver
                .env
                .symbols()
                .iter()
                .find(|entry| entry.kind() == mizar_resolve::env::SymbolKind::Theorem)
                .unwrap();
            let labels = ProofLabelSourceCollector::new(
                &ast,
                &resolver.module,
                mizar_resolve::env::NamespacePath::new(resolver.module.path().as_str()),
                owner.contribution(),
                &arena,
            )
            .unwrap()
            .collect_with_proof_organization()
            .unwrap();
            let [projection] = labels.projections() else {
                panic!("one actual assumption label required")
            };
            assert!(labels.references().is_empty());
            assert_eq!(projection.primary_spelling(), label);
            assert_eq!(projection.module(), &resolver.module);
            let label_start = source.find(&format!("{label}:")).unwrap();
            let range = projection.declaration_range();
            assert_eq!(
                (range.start, range.end),
                (label_start, label_start + label.len())
            );
            assert_eq!(projection.origin().source_id(), ast.source_id);
            assert_eq!(
                projection.origin().anchor(),
                &mizar_session::SourceAnchor::Range(range)
            );
            let proposition = ast
                .node_views()
                .find(|node| {
                    matches!(node.kind(), SurfaceNodeKind::Proposition)
                        && node.range().start == label_start
                })
                .unwrap();
            assert_eq!(
                projection.origin().structural_path()[1] as usize,
                proposition.id().index()
            );
            assert!(matches!(
                projection.source(),
                LabelProjectionSource::CurrentModule {
                    proof_scope: Some(_),
                    ..
                }
            ));
        }
    }

    #[test]
    fn step5c9_linking_admission_rejects_auxiliary_payloads_and_id_only_aliases() {
        let plan = build_test_plan(&config()).unwrap();
        let root = workspace_root();
        let original = plan
            .cases
            .iter()
            .find(|case| case.id.0 == super::STEP5C9_CASES[7].0)
            .unwrap();
        for mutate in [
            (|case: &mut crate::harness::TestCase| {
                case.expectation.kind = crate::expectation::TestKind::Snapshot
            }) as fn(&mut crate::harness::TestCase),
            |case| case.expectation.domain = "theorems.other".into(),
            |case| case.expectation.spec_refs.clear(),
            |case| case.expectation.spec_refs[0].0.push_str("_forged"),
            |case| case.expectation.failure_category = Some("proof_failure".into()),
            |case| case.expectation.rejection_reason = Some("forged".into()),
            |case| {
                case.expectation
                    .declaration_symbol_payloads
                    .push("forged".into())
            },
            |case| case.expectation.diagnostic_payloads.push("forged".into()),
            |case| case.expectation.snapshots = Some("forged.snap".into()),
            |case| case.expectation.ast_profile = Some("forged".into()),
            |case| case.expectation.snapshot_profiles.push("forged".into()),
            |case| {
                case.id.0 = "alias".into();
                case.source_path = "alias.miz".into();
                case.expectation_path = "alias.expect.toml".into();
                case.expectation.source = "alias.miz".into();
            },
        ] {
            let mut case = original.clone();
            mutate(&mut case);
            assert!(super::is_step5c9_candidate(&case));
            assert!(!super::step5_formula_admitted(Some(&root), &case));
            assert!(!is_active_formula_statement(&root, &case));
            assert!(!super::super::is_active_parse_only(&case));
            assert!(!super::super::is_active_type_elaboration(&case));
            assert!(!super::super::is_active_proof_verification(&case));
        }
    }

    #[test]
    fn step5c9_given_and_consider_authenticate_witnesses_and_citations() {
        let given = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_given_existential_assumption_001.miz"
        );
        assert_eq!(
            check_organization_source(&given.replace("y0", "witness").replace("A1", "Premise")),
            Ok(true)
        );
        for (from, to) in [
            ("given y0 being object", "given y0 being set"),
            (
                "(ex y being object st y in A)",
                "(ex y being object st y = y)",
            ),
            ("take y0", "take A"),
            ("by A1", "by Missing"),
        ] {
            assert!(
                check_organization_source(&given.replace(from, to)).is_err(),
                "{to}"
            );
        }
        let consider = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_consider_choice_001.miz"
        );
        for (from, to) in [
            ("consider z being object", "consider z being set"),
            ("by A1", "by A2"),
            ("by A1", "by Missing"),
            ("A2: z = x", "A2: z in x"),
            ("take x", "take Missing"),
        ] {
            assert!(
                check_organization_source(&consider.replace(from, to)).is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn step5c9_witness_scopes_keep_condition_descendant_and_shadowing_identity() {
        use mizar_resolve::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
        let resolve = |source: &str| {
            let output = super::step5c8_test_frontend(source);
            let ast = output.ast.unwrap();
            let module = mizar_resolve::resolved_ast::ModuleId::new(
                mizar_session::PackageId::new("scope"),
                mizar_session::ModulePath::new("scope"),
            );
            let env = mizar_resolve::env::SymbolEnv::new(module.clone(), Default::default());
            SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
                &ast, &module, &env,
            ))
        };
        for declaration in [
            "given y being object such that y = x;",
            "consider y being object such that y = x by Dummy;",
        ] {
            let source = format!(
                "theorem F: for x being object holds x = x proof let x be object; {declaration} now {declaration} now y = y; end; end; y = y; end;"
            );
            let scope = resolve(&source).unwrap();
            let bindings = scope
                .bindings()
                .iter()
                .filter(|binding| binding.spelling() == "y")
                .collect::<Vec<_>>();
            assert_eq!(bindings.len(), 2);
            let expected_kind = if declaration.starts_with("given") {
                mizar_resolve::names::SourceVariableBindingKind::GivenWitness
            } else {
                mizar_resolve::names::SourceVariableBindingKind::ConsiderWitness
            };
            assert!(
                bindings
                    .iter()
                    .all(|binding| binding.kind() == expected_kind)
            );
            assert!(bindings[0].ordinal() < bindings[1].ordinal());
            assert_ne!(bindings[0].scope(), bindings[1].scope());
            for binding in &bindings {
                let range = binding.range();
                assert_eq!(&source[range.start..range.end], "y");
            }
            let ids = scope
                .references()
                .iter()
                .filter(|reference| reference.spelling() == "y")
                .map(|reference| reference.binding())
                .collect::<Vec<_>>();
            let (outer, inner) = (bindings[0].id(), bindings[1].id());
            assert_eq!(ids, [outer, inner, inner, inner, outer, outer]);
            assert!(
                resolve(&source.replacen(declaration, "", 1)).is_err(),
                "parent leak"
            );
            assert!(resolve(&format!("theorem F: for x being object holds x = x proof let x be object; now {declaration} end; now y = y; end; end;")).is_err(), "sibling leak");
            assert!(resolve(&format!("theorem F: for x being object holds x = x proof let x be object; {declaration} {declaration} end;")).is_err(), "same-scope duplicate");
        }
        let given = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_given_existential_assumption_001.miz"
        );
        let second = given.replacen("theorem Given1:", "theorem Given2:", 1);
        let source = format!("{given}\n{second}");
        assert!(super::step5c8_test_frontend(&source).diagnostics.is_empty());
        let scope = resolve(&source).expect("two genuine given theorem proofs");
        let split = source.find("theorem Given2:").unwrap();
        let witnesses = scope
            .bindings()
            .iter()
            .filter(|binding| {
                binding.kind() == mizar_resolve::names::SourceVariableBindingKind::GivenWitness
                    && binding.spelling() == "y0"
            })
            .collect::<Vec<_>>();
        assert_eq!(witnesses.len(), 2);
        assert!(witnesses[0].range().start < split);
        assert!(witnesses[1].range().start > split);
        assert_ne!(witnesses[0].id(), witnesses[1].id());
        assert_ne!(witnesses[0].scope(), witnesses[1].scope());
        for (index, witness) in witnesses.iter().enumerate() {
            let (start, end) = if index == 0 {
                (0, split)
            } else {
                (split, source.len())
            };
            for marker in ["A1: y0 in A", "take y0;", "thus y0 in A"] {
                let position = start
                    + source[start..end].find(marker).expect("own witness use")
                    + marker.find("y0").unwrap();
                let reference = scope
                    .references()
                    .iter()
                    .find(|reference| {
                        reference.spelling() == "y0" && reference.range().start == position
                    })
                    .expect("represented witness use");
                assert_eq!(
                    reference.binding(),
                    witness.id(),
                    "{marker} in theorem {index}"
                );
            }
        }
        let changed_second = second.replacen(
            "given y0 being object such that A1: y0 in A;",
            "given z0 being object such that A1: z0 in A;",
            1,
        );
        let changed = format!("{given}\n{changed_second}");
        assert!(
            super::step5c8_test_frontend(&changed)
                .diagnostics
                .is_empty()
        );
        assert_eq!(
            resolve(&changed),
            Err(mizar_resolve::names::SourceVariableScopeError::UnresolvedReference)
        );
    }

    #[test]
    fn step5c9_blocks_chains_and_branch_completeness_are_independent() {
        let now = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_now_diffuse_statement_001.miz"
        );
        assert!(check_organization_source(&now.replace("by A1", "by Missing")).is_err());
        assert!(check_organization_source(&now.replace("thus", "hence")).is_err());
        let hereby = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_hereby_diffuse_conclusion_001.miz"
        );
        assert!(check_organization_source(&hereby.replace("thus X = X", "thus X in X")).is_err());
        let chain = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_iterative_equality_001.miz"
        );
        assert!(check_organization_source(&chain.replace(".= {X}", ".= {}")).is_err());
        assert!(check_organization_source(&chain.replace("by A1", "by Missing")).is_err());
        let cases = include_str!(
            "../../../../tests/miz/pass/theorems/pass_formula_statement_per_cases_suppose_001.miz"
        );
        assert!(check_organization_source(&cases.replace("by A2", "by A1")).is_err());
        assert!(check_organization_source(&cases.replace("suppose", "case")).is_err());
        assert!(
            check_organization_source(&cases.replace("thus X = X or not X = X", "thus X = X"))
                .is_err()
        );
        assert_eq!(
            check_organization_source(&cases.replace("X = X", "X in X")),
            Ok(true)
        );
        assert!(
            check_organization_source(
                &cases
                    .replace("X = X", "X in X")
                    .replace("suppose A2: not", "suppose A2:")
            )
            .is_err()
        );
        assert!(
            check_organization_source(&cases.replace(
                "suppose A2: not X = X",
                "suppose A2: ex y being object st y = y"
            ))
            .is_err()
        );
        let incomplete = include_str!(
            "../../../../tests/miz/fail/theorems/fail_proof_verification_per_cases_incomplete_001.miz"
        );
        assert_eq!(check_organization_source(incomplete), Ok(false));
        assert_eq!(
            check_organization_source(&incomplete.replace("suppose not X = X", "suppose X = X")),
            Ok(true)
        );
        assert!(
            check_organization_source(&incomplete.replace("suppose not X = X", "suppose X in X"))
                .is_err()
        );
    }

    #[test]
    fn step5c8_formula_structure_and_builtin_types_are_checked() {
        for chain in ["x = x in x", "x in x = x"] {
            let source = format!(
                "theorem F: for x being set holds {chain} proof let x be set; thus {chain}; end;"
            );
            let frontend = super::step5c8_test_frontend(&source);
            assert!(
                frontend.diagnostics.is_empty(),
                "{source}: {:?}",
                frontend.diagnostics
            );
            assert!(check_formula_source(&source).is_err(), "{source}");
        }
        for formula in [
            "x = x or not x = x & x = x",
            "(x = x iff x = x)",
            "x is set",
            "x is set & x = x",
        ] {
            let source = format!(
                "theorem F: for x being set holds {formula} proof let x be set; thus {formula}; end;"
            );
            assert_eq!(check_formula_source(&source), Ok(()), "{source}");
        }
        for source in [
            "theorem F: for x, y being set holds x = x & x <> y proof let x, y be set; thus x = x & y <> x; end;",
            "theorem F: for x being set holds x = x iff x = x iff x = x proof let x be set; thus x = x iff x = x iff x = x; end;",
            "theorem F: for x being object holds x is set proof let x be object; thus x is set; end;",
            "theorem F: for x being object holds x in x proof let x be object; thus x in x; end;",
            "theorem F: for x being set holds x = x or not x = x & x = x proof let x be set; thus (x = x or not x = x) & x = x; end;",
            "theorem F: for x being set holds (x = x iff x = x) proof let x be set; thus x = x & x = x; end;",
            "theorem F: for x being object holds x = x proof let x be set; thus x = x; end;",
        ] {
            assert!(check_formula_source(source).is_err(), "{source}");
        }
    }

    #[test]
    fn step5c8_witnesses_keep_order_types_and_substitution() {
        let source = "theorem F: for a, b being object ex x, y being object st x = a & y = b proof let a, b be object; take a, b; thus a = a & b = b; end;";
        assert_eq!(check_formula_source(source), Ok(()));
        assert_eq!(
            check_formula_source(
                "theorem F: for a being set ex x being object st x = a proof let b be set; take b; thus b = b; end;"
            ),
            Ok(())
        );
        for replacement in ["take b, a;", "take a;", "take a, b, a;", "take k = a, b;"] {
            assert!(
                check_formula_source(&source.replace("take a, b;", replacement)).is_err(),
                "{replacement}"
            );
        }
        assert!(check_formula_source("theorem F: for a being object ex x being set st x = a proof let a be object; take a; thus a = a; end;").is_err());
    }

    #[test]
    fn step5c8_restrictions_and_real_citations_are_preserved() {
        let source = "theorem F: for X being set st X = X for y being object st y in X holds y in X proof let X be set such that A1: X = X; let y be object such that A2: y in X; thus y in X by A2; end;";
        assert_eq!(check_formula_source(source), Ok(()));
        assert!(
            check_formula_source(
                &source
                    .replace("st y in X", "st y = y")
                    .replace("A2: y in X", "A2: y = y")
            )
            .is_err()
        );
        for (from, to) in [
            ("A2: y in X", "A2: y = y"),
            (" by A2", " by Missing"),
            (" by A2", " by A1"),
            (" such that A2: y in X", ""),
        ] {
            assert!(
                check_formula_source(&source.replace(from, to)).is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn step5c8_free_variable_key_requires_resolver_failure() {
        let root = workspace_root();
        let plan = build_test_plan(&config()).unwrap();
        let case = plan
            .cases
            .iter()
            .find(|case| case.id.0 == super::STEP5C8_CASES[1].0)
            .unwrap();
        for (source, expected) in [
            (
                "theorem F: for x being set holds x = Missing;",
                vec!["formulas.free_variable_unbound".to_owned()],
            ),
            ("theorem F: for x being set holds x = x;", Vec::new()),
        ] {
            let keys = super::super::type_elaboration_detail_keys(
                &root,
                case,
                super::step5c8_test_frontend(source),
                &mut None,
            );
            assert_eq!(keys, expected);
        }
    }

    #[test]
    fn exact_inventory_has_seven_unique_id_source_pairs() {
        assert_eq!(EXACT_FORMULA_STATEMENT_CASES.len(), 7);
        assert_eq!(
            EXACT_FORMULA_STATEMENT_CASES
                .iter()
                .map(|(id, source, _)| (*id, *source))
                .collect::<BTreeSet<_>>()
                .len(),
            7
        );
    }

    #[test]
    fn exact_admission_rejects_tag_phase_outcome_and_source_drift() {
        let plan = build_test_plan(&config()).unwrap();
        let original = plan
            .cases
            .iter()
            .find(|case| case.id.0 == EXACT_FORMULA_STATEMENT_CASES[0].0)
            .unwrap();
        let root = workspace_root();
        assert!(is_active_formula_statement(&root, original));

        let mut case = original.clone();
        case.expectation
            .tags
            .push("active_formula_statement".to_owned());
        assert!(!is_active_formula_statement(&root, &case));
        let mut case = original.clone();
        case.expectation
            .tags
            .push("allow_frontend_recovery_diagnostics".to_owned());
        assert!(!is_active_formula_statement(&root, &case));
        let mut case = original.clone();
        case.expectation.expected_phase = Some(PipelinePhase::TypeCheck);
        assert!(!is_active_formula_statement(&root, &case));
        let mut case = original.clone();
        case.expectation.expected_outcome = ExpectedOutcome::Fail;
        assert!(!is_active_formula_statement(&root, &case));
        let mut case = original.clone();
        case.source_path = workspace_root().join("tests/miz/pass/variables/not-the-case.miz");
        assert!(!is_active_formula_statement(&root, &case));
        let mut case = original.clone();
        case.source_path = root.join(
            "alias/tests/miz/pass/variables/pass_formula_statement_deffunc_defpred_local_001.miz",
        );
        assert!(!is_active_formula_statement(&root, &case));
        let mut case = original.clone();
        case.id.0 = "pass_formula_statement_unlisted_extra_001".to_owned();
        case.source_path =
            root.join("tests/miz/pass/variables/pass_formula_statement_unlisted_extra_001.miz");
        assert!(!is_active_formula_statement(&root, &case));
        let mut plan = plan;
        plan.cases.push(case);
        assert!(
            validate_active_formula_statement_tags(&root, &plan)
                .iter()
                .any(|diagnostic| diagnostic
                    .detail_key
                    .ends_with("pass_formula_statement_unlisted_extra_001"))
        );
    }

    #[test]
    fn exact_inventory_rejects_missing_duplicate_and_public_codes() {
        let root = workspace_root();
        let mut plan = build_test_plan(&config()).unwrap();
        assert!(validate_active_formula_statement_tags(&root, &plan).is_empty());

        let duplicate = plan
            .cases
            .iter()
            .find(|case| case.id.0 == EXACT_FORMULA_STATEMENT_CASES[0].0)
            .unwrap()
            .clone();
        plan.cases.push(duplicate);
        assert!(
            validate_active_formula_statement_tags(&root, &plan)
                .iter()
                .any(|diagnostic| diagnostic.code.0 == "E-FORMULA-STATEMENT-EXACT-INVENTORY")
        );

        plan.cases
            .retain(|case| case.id.0 != EXACT_FORMULA_STATEMENT_CASES[1].0);
        assert!(
            validate_active_formula_statement_tags(&root, &plan)
                .iter()
                .any(|diagnostic| diagnostic
                    .detail_key
                    .ends_with(EXACT_FORMULA_STATEMENT_CASES[1].0))
        );

        let case = plan
            .cases
            .iter_mut()
            .find(|case| case.id.0 == EXACT_FORMULA_STATEMENT_CASES[2].0)
            .unwrap();
        case.expectation
            .diagnostic_codes
            .push("E-FORBIDDEN".to_owned());
        assert!(
            validate_active_formula_statement_tags(&root, &plan)
                .iter()
                .any(|diagnostic| {
                    diagnostic.code.0 == "E-FORMULA-STATEMENT-PUBLIC-DIAGNOSTIC-CODES"
                })
        );
    }

    #[test]
    fn corpus_executes_exact_seven_and_preserves_checker_keys() {
        let report = super::super::run_formula_statement_corpus(&config()).unwrap();
        assert_eq!(report.results.len(), 23);
        assert_eq!(report.error_count(), 0, "{:?}", report.diagnostics);
        assert!(
            report.results.iter().all(|result| {
                result.status == super::super::FormulaStatementCaseStatus::Passed
            })
        );
        let actual = report
            .results
            .iter()
            .filter(|result| {
                EXACT_FORMULA_STATEMENT_CASES
                    .iter()
                    .any(|(id, _, _)| result.id.0 == *id)
            })
            .filter(|result| !result.actual_detail_keys.is_empty())
            .map(|result| (result.id.0.as_str(), result.actual_detail_keys.clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            actual,
            vec![
                (
                    "fail_formula_statement_duplicate_generalization_001",
                    vec!["variables.let.duplicate_generalization".to_owned()],
                ),
                (
                    "fail_formula_statement_take_non_existential_thesis_001",
                    vec!["variables.take.non_existential_thesis".to_owned()],
                ),
            ]
        );
    }

    #[test]
    fn duplicate_handshake_rejects_missing_extra_and_different_frontend_evidence() {
        let semantic = || vec![DUPLICATE_GENERALIZATION_KEY.to_owned()];
        assert_eq!(
            reconcile_frontend_and_semantics(
                vec![DUPLICATE_BINDING_FRONTEND_KEY.to_owned()],
                semantic(),
            ),
            semantic()
        );
        assert_ne!(
            reconcile_frontend_and_semantics(Vec::new(), semantic()),
            semantic()
        );
        assert_ne!(
            reconcile_frontend_and_semantics(
                vec![
                    DUPLICATE_BINDING_FRONTEND_KEY.to_owned(),
                    "frontend:extra".to_owned(),
                ],
                semantic(),
            ),
            semantic()
        );
        assert_ne!(
            reconcile_frontend_and_semantics(vec!["frontend:different".to_owned()], semantic(),),
            semantic()
        );
    }

    fn config() -> DiscoveryConfig {
        DiscoveryConfig {
            workspace_root: workspace_root(),
            tests_root: PathBuf::from("tests"),
            manifest_path: PathBuf::from("tests/coverage/spec_trace.toml"),
            profile: TestProfile::Fast,
            validation_mode: ValidationMode::Metadata,
        }
    }

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn step5c5_negated_predicate_retains_independent_source_bindings_and_polarity() {
        use mizar_checker::source_atomic_formula::SourcePredicateSegmentPolarityInput as Polarity;
        use mizar_checker::type_checker::{
            TermFormulaChecker, TermReference, TermStatus, TypeHeadRef,
        };
        use mizar_checker::typed_ast::TypeEntryActual;
        let root = workspace_root();
        let case = build_test_plan(&config())
            .unwrap()
            .cases
            .into_iter()
            .find(|case| case.id.0 == super::STEP5C5_NEGATED_CASE.0)
            .unwrap();
        let text = std::fs::read_to_string(&case.source_path).unwrap();
        for variant in [
            text.clone(),
            text.replace("StrangerDef", "DefinitionName")
                .replace("NotStranger1", "TheoremName")
                .replace("strangerto", "apartfrom")
                .replace("X", "A")
                .replace("Y", "B"),
            text.replace(
                "for X being set holds X does not strangerto X",
                "for Header being set holds Header does not strangerto Header",
            )
            .replace("let X be set;", "let Local be set;")
            .replace(
                "thus X does not strangerto X",
                "thus Local does not strangerto Local",
            ),
        ] {
            for body_negated in [false, true] {
                for (header_negative, proof_negative) in
                    [(true, true), (false, true), (true, false), (false, false)]
                {
                    let mut source_text = variant.clone();
                    if !body_negated {
                        source_text = source_text.replace("means not ", "means ");
                    }
                    let (header, proof) = source_text.split_once("\nproof\n").unwrap();
                    source_text = format!(
                        "{}\nproof\n{}",
                        if header_negative {
                            header.to_owned()
                        } else {
                            header.replace("does not ", "")
                        },
                        if proof_negative {
                            proof.to_owned()
                        } else {
                            proof.replace("does not ", "")
                        }
                    );
                    let frontend = super::step5c8_test_frontend(&source_text);
                    assert!(
                        frontend.diagnostics.is_empty(),
                        "{source_text}: {:?}",
                        frontend.diagnostics
                    );
                    let (source, nodes, symbols) =
                        super::super::source_registration_inputs(&root, &case, frontend).unwrap();
                    let result = TermFormulaChecker::check_source_predicate_statements(
                        &source, &symbols, &nodes,
                    )
                    .unwrap();
                    assert_eq!(
                        result,
                        TermFormulaChecker::check_source_predicate_statements(
                            &source, &symbols, &nodes
                        )
                        .unwrap()
                    );
                    let (bindings, inferred, typed) = result;
                    assert_eq!(bindings.bindings().len(), 4);
                    assert_eq!(inferred.terms().len(), 6);
                    assert!(inferred.facts().is_empty() && inferred.diagnostics().is_empty());
                    assert!(typed.facts().is_empty() && typed.initial_obligations().is_empty());
                    assert!(typed.source_statement().is_none());
                    let terms = inferred
                        .terms()
                        .iter()
                        .map(|(_, term)| term)
                        .collect::<Vec<_>>();
                    let sites = terms
                        .iter()
                        .map(|term| term.site.clone())
                        .collect::<BTreeSet<_>>();
                    assert_eq!(sites.len(), 6);
                    let mut references = Vec::new();
                    for term in terms {
                        assert_eq!(term.status, TermStatus::Inferred);
                        let Some(TermReference::Binding(binding)) = term.reference else {
                            panic!("real source binding")
                        };
                        references.push(binding);
                        let TypeEntryActual::Known(ty) =
                            inferred.type_entries().get(term.type_entry).unwrap().actual
                        else {
                            panic!("known type")
                        };
                        assert_eq!(
                            inferred.normalized_types().get(ty).unwrap().head,
                            TypeHeadRef::BuiltinSet
                        );
                    }
                    assert_ne!(references[0], references[1]);
                    assert_eq!(references[2], references[3]);
                    assert_eq!(references[4], references[5]);
                    assert_ne!(references[2], references[4]);
                    assert!(
                        !references[..2].contains(&references[2])
                            && !references[..2].contains(&references[4])
                    );
                    let atomic = typed.source_atomic_formula().unwrap();
                    assert_eq!(typed.source_term().unwrap().terms().len(), 6);
                    assert_eq!(atomic.formulas().len(), 3);
                    assert_eq!(atomic.edges().len(), 6);
                    assert_eq!(atomic.predicate_segments().len(), 2);
                    assert_eq!(atomic.candidates().len(), 2);
                    let predicate = symbols
                        .symbols()
                        .iter()
                        .find(|entry| entry.kind() == mizar_resolve::env::SymbolKind::Predicate)
                        .unwrap();
                    for (_, candidate) in atomic.candidates().iter() {
                        assert_eq!(candidate.symbol(), predicate.symbol());
                    }
                    let mut token_sites = BTreeSet::new();
                    for ((_, segment), negative) in atomic
                        .predicate_segments()
                        .iter()
                        .zip([header_negative, proof_negative])
                    {
                        match segment.polarity() {
                            Polarity::Positive => assert!(!negative),
                            Polarity::Negative {
                                verb_site,
                                verb_range,
                                not_site,
                                not_range,
                                ..
                            } => {
                                assert!(negative);
                                assert_eq!(&source_text[verb_range.start..verb_range.end], "does");
                                assert_eq!(&source_text[not_range.start..not_range.end], "not");
                                assert!(
                                    token_sites.insert(verb_site.clone())
                                        && token_sites.insert(not_site.clone())
                                );
                            }
                            _ => panic!("unsupported polarity"),
                        }
                    }
                }
            }
        }
        let result = super::run_formula_statement_case(&root, &case, 0);
        assert_eq!(
            result.status,
            super::super::FormulaStatementCaseStatus::Passed
        );
    }

    #[test]
    fn step5c5_negated_predicate_rejects_each_call_type_and_source_authentication_failure() {
        use mizar_checker::type_checker::TermFormulaChecker;
        use mizar_checker::typed_ast::{TypedArena, TypedNodeKind, TypingState};
        let root = workspace_root();
        let case = build_test_plan(&config())
            .unwrap()
            .cases
            .into_iter()
            .find(|case| case.id.0 == super::STEP5C5_NEGATED_CASE.0)
            .unwrap();
        let text = std::fs::read_to_string(&case.source_path).unwrap();
        for (from, to) in [
            ("for X being set", "for X being object"),
            ("let X be set;", "let X be object;"),
            ("holds X does", "holds Missing does"),
            ("thus X does", "thus Missing does"),
            (
                "holds X does not strangerto X",
                "holds X does not strangerto Missing",
            ),
            (
                "thus X does not strangerto X",
                "thus X does not strangerto Missing",
            ),
            ("means not X = Y", "means not Missing = Y"),
            ("means not X = Y", "means not X = Missing"),
            (
                "pred StrangerDef: X strangerto Y",
                "pred StrangerDef: X strangerto X",
            ),
        ] {
            let changed = text.replace(from, to);
            assert_ne!(changed, text);
            let frontend = super::step5c8_test_frontend(&changed);
            assert!(
                frontend.diagnostics.is_empty(),
                "{from}: {:?}",
                frontend.diagnostics
            );
            let result = super::super::source_registration_inputs(&root, &case, frontend).and_then(
                |(source, nodes, symbols)| {
                    TermFormulaChecker::check_source_predicate_statements(&source, &symbols, &nodes)
                },
            );
            assert!(result.is_err(), "accepted {from} -> {to}");
        }
        for prefix in ["holds", "thus"] {
            let changed = text.replace(
                &format!("{prefix} X does not strangerto X"),
                &format!("{prefix} X does not missinghead X"),
            );
            assert_ne!(changed, text);
            let frontend = super::step5c8_test_frontend(&changed);
            assert!(!frontend.diagnostics.is_empty());
            assert!(super::super::source_registration_inputs(&root, &case, frontend).is_err());
        }
        let inputs = |source_text: &str| {
            super::super::source_registration_inputs(
                &root,
                &case,
                super::step5c8_test_frontend(source_text),
            )
            .unwrap()
        };
        let (source, nodes, symbols) = inputs(&text);
        let (_, _, foreign) = inputs(&text.replace("strangerto", "foreignhead"));
        assert!(
            TermFormulaChecker::check_source_predicate_statements(&source, &foreign, &nodes)
                .is_err()
        );
        for (id, node) in nodes
            .iter()
            .filter(|(_, node)| node.kind.as_str() == "TermReference")
        {
            for mutation in 0..3 {
                let mut changed = nodes
                    .iter()
                    .map(|(_, node)| node.clone())
                    .collect::<Vec<_>>();
                match mutation {
                    0 => {
                        changed[id.index()].resolved_node =
                            nodes.node(nodes.root().unwrap()).unwrap().resolved_node
                    }
                    1 => changed[id.index()].kind = TypedNodeKind::new("Forged"),
                    2 => changed[id.index()].typing = TypingState::Successful,
                    _ => unreachable!(),
                }
                assert!(
                    TermFormulaChecker::check_source_predicate_statements(
                        &source,
                        &symbols,
                        &TypedArena::try_new(nodes.root(), changed).unwrap()
                    )
                    .is_err(),
                    "{node:?}/{mutation}"
                );
            }
        }
        for changed in [
            format!("{text}\ntheorem Extra: contradiction;"),
            text.replace("thus X does", "thus @ does"),
            text.replace("  thus X does", "  let X be set;\n  thus X does"),
        ] {
            assert!(
                !super::formula_statement_detail_keys(
                    &root,
                    &case,
                    super::step5c8_test_frontend(&changed)
                )
                .is_empty()
            );
        }
    }

    #[test]
    fn step5c5_negated_predicate_admission_authenticates_all_fields_and_reserved_identities() {
        let root = workspace_root();
        let plan = build_test_plan(&config()).unwrap();
        let original = plan
            .cases
            .iter()
            .find(|case| case.id.0 == super::STEP5C5_NEGATED_CASE.0)
            .unwrap();
        let mutations: &[fn(&mut crate::harness::TestCase)] = &[
            |c| c.expectation.kind = crate::expectation::TestKind::Fail,
            |c| c.expectation.domain = "other".into(),
            |c| c.expectation.spec_refs[0].0 = "other".into(),
            |c| {
                c.expectation
                    .spec_refs
                    .push(c.expectation.spec_refs[0].clone())
            },
            |c| c.expectation.failure_category = Some("other".into()),
            |c| c.expectation.stable_detail_key = Some("other".into()),
            |c| c.expectation.tags = vec!["active_type_elaboration".into()],
        ];
        for mutate in mutations {
            let mut changed = original.clone();
            mutate(&mut changed);
            assert!(!super::step5_formula_admitted(Some(&root), &changed));
        }
        for keep in 0..4 {
            let mut changed = original.clone();
            if keep != 0 {
                changed.id.0 = "other".into();
            }
            if keep != 1 {
                changed.expectation.id.0 = "other".into();
            }
            if keep != 2 {
                changed.source_path = root.join("other.miz");
            }
            if keep != 3 {
                changed.expectation_path = root.join("other.expect.toml");
            }
            assert!(super::is_step5c5_negated_candidate(&changed));
            for stage in [
                crate::staged_model::Stage::ParseOnly,
                crate::staged_model::Stage::DeclarationSymbol,
                crate::staged_model::Stage::TypeElaboration,
                crate::staged_model::Stage::ProofVerification,
            ] {
                changed.expectation.stage = stage;
                changed.expectation.tags = vec![format!("active_{}", stage.as_str())];
                assert!(!super::super::is_active_parse_only(&changed));
                assert!(!super::super::is_active_declaration_symbol(&changed));
                assert!(!super::super::is_active_type_elaboration(&changed));
                assert!(!super::super::is_active_proof_verification(&changed));
            }
        }
        let mut cancellation = plan.clone();
        cancellation.cases.retain(|case| case.id != original.id);
        let other = cancellation.cases[0].clone();
        cancellation.cases.push(other);
        assert!(
            super::validate_step5_formula_admission(&root, &cancellation)
                .iter()
                .any(|diagnostic| diagnostic.detail_key.contains("step5c5_inventory"))
        );
    }
    #[test]
    fn step5c5_predicate_rejects_coherent_source_geometry_corruption() {
        use mizar_checker::type_checker::TermFormulaChecker;
        use mizar_syntax::ast::{SurfaceAstBuilder, SurfaceNodeKind as K};
        let root = workspace_root();
        let case = build_test_plan(&config())
            .unwrap()
            .cases
            .into_iter()
            .find(|case| case.id.0 == super::STEP5C5_NEGATED_CASE.0)
            .unwrap();
        let text = std::fs::read_to_string(&case.source_path).unwrap();
        let ast = super::step5c8_test_frontend(&text).ast.unwrap();
        let not = ast
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, K::PrefixFormula(_)))
            .unwrap()
            .children[0]
            .index();
        let formal_type = ast
            .nodes()
            .iter()
            .position(|node| node.kind == K::TypeExpression)
            .unwrap();
        let outside_definition = ast
            .nodes()
            .iter()
            .find(|node| node.kind == K::TheoremItem)
            .unwrap()
            .range
            .start;
        for target in [not, formal_type] {
            let mut builder = SurfaceAstBuilder::new(ast.source_id);
            let mut rebuilt = Vec::new();
            for (index, node) in ast.nodes().iter().enumerate() {
                let mut range = node.range;
                if index == target {
                    range.end = outside_definition + range.end - range.start;
                    range.start = outside_definition;
                    assert_ne!(range, node.range);
                }
                let children = node.children.iter().map(|id| rebuilt[id.index()]).collect();
                rebuilt.push(match &node.kind {
                    K::Token(token) => builder.add_token(token.kind, token.text.clone(), range),
                    kind => builder.add_node(kind.clone(), range, children),
                });
            }
            let changed = builder.finish(Some(rebuilt[ast.root().unwrap().index()]), None);
            let mut frontend = super::step5c8_test_frontend(&text);
            assert!(frontend.diagnostics.is_empty());
            frontend.ast = Some(changed);
            // Rebuild both companions from the changed AST; neutral mismatch cannot reject it.
            let (source, nodes, symbols) =
                super::super::source_registration_inputs(&root, &case, frontend).unwrap();
            mizar_resolve::symbols::validate_source_symbol_env(&source, &symbols).unwrap();
            let error =
                TermFormulaChecker::check_source_predicate_statements(&source, &symbols, &nodes)
                    .unwrap_err();
            assert_eq!(error, "predicates.statement.unsupported_source_types");
        }
    }

    #[test]
    fn predicate_parentheses_preserve_native_arguments_identity_and_polarity() {
        use mizar_checker::type_checker::TermFormulaChecker;
        let root = workspace_root();
        let case = build_test_plan(&config())
            .unwrap()
            .cases
            .into_iter()
            .find(|case| case.id.0 == super::STEP5C5_NEGATED_CASE.0)
            .unwrap();
        let original = std::fs::read_to_string(&case.source_path).unwrap();
        let check = |text: &str| {
            let frontend = super::step5c8_test_frontend(text);
            assert!(
                frontend.diagnostics.is_empty(),
                "{text}: {:?}",
                frontend.diagnostics
            );
            let (source, nodes, symbols) =
                super::super::source_registration_inputs(&root, &case, frontend).unwrap();
            TermFormulaChecker::check_source_predicate_statements(&source, &symbols, &nodes)
        };
        let (_, _, baseline_typed) = check(&original).unwrap();
        let signature = |typed: &mizar_checker::typed_ast::TypedAst| {
            let atomic = typed.source_atomic_formula().unwrap();
            (
                atomic.candidates().iter().map(|(_, row)| row.symbol().clone()).collect::<Vec<_>>(),
                atomic.edges().iter().map(|(_, row)| (row.role(), row.target())).collect::<Vec<_>>(),
                atomic.predicate_segments().iter().map(|(_, row)| (row.left_edge(), row.right_edge(), matches!(row.polarity(),
                    mizar_checker::source_atomic_formula::SourcePredicateSegmentPolarityInput::Negative { .. }
                ))).collect::<Vec<_>>(),
            )
        };
        for call in [
            "(X) does not strangerto X",
            "X does not strangerto(X)",
            "(X) does not strangerto(X)",
            "((X)) does not strangerto((X))",
        ] {
            let text = original.replace("X does not strangerto X", call);
            let (_, _, typed) = check(&text).unwrap();
            assert_eq!(signature(&typed), signature(&baseline_typed), "{call}");
            for (_, term) in typed.source_term().unwrap().terms().iter() {
                assert_eq!(
                    &text[term.source_range().start..term.source_range().end],
                    term.spelling()
                );
            }
        }
        let chain = original.replace(
            "X does not strangerto X",
            "X does not strangerto X strangerto X",
        );
        let (_, _, plain_chain) = check(&chain).unwrap();
        let grouped_chain = chain.replace(
            "X does not strangerto X strangerto X",
            "(X) does not strangerto(X) strangerto(X)",
        );
        let (_, _, grouped_chain) = check(&grouped_chain).unwrap();
        assert_eq!(signature(&grouped_chain), signature(&plain_chain));
        let atomic = grouped_chain.source_atomic_formula().unwrap();
        let segments = atomic
            .predicate_segments()
            .iter()
            .map(|(_, row)| row)
            .collect::<Vec<_>>();
        assert_eq!(segments.len(), 4);
        for pair in segments.as_chunks::<2>().0 {
            assert_eq!(pair[0].right_edge(), pair[1].left_edge());
        }
        for call in [
            "X does not strangerto(X, X)",
            "(X, X) does not strangerto X",
            "does not strangerto(X)",
        ] {
            let text = original.replace("X does not strangerto X", call);
            assert!(
                check(&text).is_err(),
                "arity rejection after clean parsing: {call}"
            );
        }
    }

    fn tg_source_inputs(
        text: &str,
        case: &crate::harness::TestCase,
        ids: &mizar_session::InMemorySessionIdAllocator,
    ) -> (
        mizar_resolve::resolved_ast::SurfaceResolvedArena,
        mizar_checker::typed_ast::TypedArena,
        mizar_resolve::env::SymbolEnv,
    ) {
        let root = workspace_root();
        let frontend = super::step5c8_test_frontend_for_case(text, &root, case, ids);
        assert!(
            frontend.diagnostics.is_empty(),
            "{text}: {:?}",
            frontend.diagnostics
        );
        super::super::source_registration_inputs(&root, case, frontend).unwrap()
    }

    #[test]
    fn tg_embedded_source_binding_setup() {
        use mizar_checker::source_atomic_formula::{
            SourceAtomicFormulaKind, SourceAtomicTermTarget,
        };
        use mizar_checker::type_checker::TermFormulaChecker;
        let case = build_test_plan(&config())
            .unwrap()
            .cases
            .into_iter()
            .find(|case| case.id.0 == "pass_proof_verification_pred_symbolic_infix_001")
            .unwrap();
        let original = std::fs::read_to_string(&case.source_path).unwrap();
        let qualified = original.replace("z in", "z core.in");
        let aliased = format!("import core as C;\n{}", original.replace("z in", "z C.in"));
        let escape_shadow = aliased
            .replace("for z being", "for core being")
            .replace("z C.in", "core C.in");
        let ids = mizar_session::InMemorySessionIdAllocator::new();
        let legacy_alias = format!(
            "import core as miz_core;\n{}",
            original.replace("z in", "z miz_core.in")
        );
        let ordinary_legacy = original
            .replace("for z being", "for miz_core being")
            .replace("z in", "miz_core in");
        for text in [
            &original,
            &qualified,
            &aliased,
            &escape_shadow,
            &legacy_alias,
            &ordinary_legacy,
        ] {
            let (source, nodes, symbols) = tg_source_inputs(text, &case, &ids);
            let (reloaded, fresh_nodes, fresh_symbols) = tg_source_inputs(text, &case, &ids);
            assert_ne!(source.source_id(), reloaded.source_id());
            assert_eq!(source.module(), reloaded.module());
            for (native, neutral, env) in [
                (&source, &nodes, &symbols),
                (&reloaded, &fresh_nodes, &fresh_symbols),
            ] {
                let (_, inferred, typed) =
                    TermFormulaChecker::check_source_predicate_statements(native, env, neutral)
                        .unwrap_or_else(|error| panic!("{text}: {error}"));
                assert!(inferred.diagnostics().is_empty());
                let primary = typed.source_term().unwrap();
                let atomic = typed.source_atomic_formula().unwrap();
                let atoms = atomic
                    .formulas()
                    .iter()
                    .filter(|(_, row)| row.kind() == SourceAtomicFormulaKind::Membership)
                    .collect::<Vec<_>>();
                assert_eq!(atoms.len(), 2);
                for ((formula_id, _), container) in atoms.into_iter().zip(["X", "Y"]) {
                    let operands = atomic
                        .edges()
                        .iter()
                        .filter(|(_, edge)| edge.formula() == formula_id)
                        .map(|(_, edge)| {
                            let SourceAtomicTermTarget::Primary(term) = edge.target() else {
                                panic!("primitive operand");
                            };
                            primary.terms().get(term).unwrap().spelling()
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        operands,
                        [
                            if text == &ordinary_legacy {
                                "miz_core"
                            } else if text == &escape_shadow {
                                "core"
                            } else {
                                "z"
                            },
                            container
                        ]
                    );
                }
            }
            assert!(
                TermFormulaChecker::check_source_predicate_statements(
                    &source,
                    &fresh_symbols,
                    &nodes
                )
                .is_err()
            );
            assert!(
                TermFormulaChecker::check_source_predicate_statements(
                    &source,
                    &symbols,
                    &fresh_nodes
                )
                .is_err()
            );
        }
    }

    #[test]
    fn tg_embedded_source_binding_refuses_hidden_foreign_and_unmapped_roots() {
        use mizar_checker::type_checker::TermFormulaChecker;
        let case = build_test_plan(&config())
            .unwrap()
            .cases
            .into_iter()
            .find(|case| case.id.0 == "pass_proof_verification_pred_symbolic_infix_001")
            .unwrap();
        let original = std::fs::read_to_string(&case.source_path).unwrap();
        let qualified = original.replace("z in", "z core.in");
        let alias = format!("import core as C;\n{}", original.replace("z in", "z C.in"));
        let ids = mizar_session::InMemorySessionIdAllocator::new();
        for text in [
            qualified
                .replace("for z being", "for core being")
                .replace("z core.in", "core core.in"),
            alias
                .replace("for z being", "for C being")
                .replace("z C.in", "C C.in"),
            qualified.replace("core.in", "Unknown.in"),
            qualified.replace("core.in", "miz_core.in"),
            alias.replace("import core", "import miz_core"),
            qualified.replace("core.in", "core.sub.in"),
            alias.replace("as C", "as X").replace("C.in", "X.in"),
            format!("import core as C;\n{alias}"),
            format!("import core as core;\n{qualified}"),
            original.replace("<<=", "in"),
            original.replace("z in X", "X in z"),
            qualified.replace("z core.in X", "z does not core.in X"),
            format!("synonym X contains z for z core.in X;\n{qualified}"),
            original.replace("let X, Y be set", "let X, Y be object"),
            alias.replace("import core", "import foundation"),
        ] {
            let (source, nodes, symbols) = tg_source_inputs(&text, &case, &ids);
            assert!(
                TermFormulaChecker::check_source_predicate_statements(&source, &symbols, &nodes)
                    .is_err(),
                "{text}"
            );
        }
    }

    #[test]
    fn tg_embedded_source_binding_rechecks_changed_operands_and_neutral_payload() {
        use mizar_checker::{type_checker::TermFormulaChecker, typed_ast::TypedArena};
        let case = build_test_plan(&config())
            .unwrap()
            .cases
            .into_iter()
            .find(|case| case.id.0 == "pass_proof_verification_pred_symbolic_infix_001")
            .unwrap();
        let original = std::fs::read_to_string(&case.source_path).unwrap();
        let ids = mizar_session::InMemorySessionIdAllocator::new();
        let (source, nodes, symbols) = tg_source_inputs(&original, &case, &ids);
        let mut changed = nodes
            .iter()
            .map(|(_, node)| node.clone())
            .collect::<Vec<_>>();
        changed[0].kind = "changed".into();
        let changed = TypedArena::try_new(nodes.root(), changed).unwrap();
        assert!(
            TermFormulaChecker::check_source_predicate_statements(&source, &symbols, &changed)
                .is_err()
        );
        let swapped = original.replace("z in X", "X in z");
        let (changed_source, changed_nodes, changed_symbols) =
            tg_source_inputs(&swapped, &case, &ids);
        assert!(
            TermFormulaChecker::check_source_predicate_statements(
                &changed_source,
                &changed_symbols,
                &nodes
            )
            .is_err()
        );
        assert!(
            TermFormulaChecker::check_source_predicate_statements(
                &changed_source,
                &changed_symbols,
                &changed_nodes
            )
            .is_err()
        );
    }
}
