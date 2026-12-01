use super::*;
use crate::{
    backend::{
        BackendCandidatePayload, BackendCommand, BackendCounterexample, BackendDiagnostic,
        BackendKind, BackendObservation, BackendProfile, BackendProfileId, BackendResourceLimits,
        EncodedBackendProblem, EncodedBackendProblemParts, classify_backend_observation,
        synthetic_backend_result, synthetic_backend_result_with_diagnostics,
    },
    problem::{
        AtpAtom, AtpDeclaration, AtpDeclarationId, AtpDeclarationKind, AtpFingerprint, AtpFormula,
        AtpFormulaId, AtpFormulaTree, AtpProblemParts, AtpProvenance, AtpProvenanceId,
        AtpSourceBinding, AtpSourceRef, AtpSymbolMapEntry, AtpSymbolSource, AtpTypeContext,
        ConcreteFormat, EqualitySupport, ExpectedBackendResult, LogicFragment, LogicProfile,
        NativePropertySupport, QuantifierPolicy, SoftTypeStrategy,
    },
};
use std::collections::BTreeSet;

#[test]
fn plans_are_deterministic_under_shuffled_run_order() {
    let fixture = Fixture::new();
    let first = plan_portfolio(fixture.input(vec![
        fixture.run("run-b", "profile-b", 20, b"b"),
        fixture.run("run-a", "profile-a", 10, b"a"),
    ]))
    .expect("first plan");
    let second = plan_portfolio(fixture.input(vec![
        fixture.run("run-a", "profile-a", 10, b"a"),
        fixture.run("run-b", "profile-b", 20, b"b"),
    ]))
    .expect("second plan");

    assert_eq!(first.plan_hash(), second.plan_hash());
    assert_eq!(
        run_ids(first.scheduled_runs()),
        vec!["run-a".to_owned(), "run-b".to_owned()]
    );
    assert_eq!(
        run_ids(first.scheduled_runs()),
        run_ids(second.scheduled_runs())
    );
}

#[test]
fn shuffled_completion_produces_identical_candidate_sets_and_order() {
    let fixture = Fixture::new();
    let run_a = fixture.run("run-a", "profile-a", 20, b"a");
    let run_b = fixture.run("run-b", "profile-b", 10, b"b");
    let plan_a = plan_portfolio(fixture.input(vec![run_a.clone(), run_b.clone()])).expect("plan a");
    let plan_b = plan_portfolio(fixture.input(vec![run_b.clone(), run_a.clone()])).expect("plan b");
    let result_a = fixture.proved_result(run_a);
    let result_b = fixture.proved_result(run_b);

    let evidence_a = collect_portfolio_results(plan_a, vec![result_a.clone(), result_b.clone()])
        .expect("evidence a");
    let evidence_b =
        collect_portfolio_results(plan_b, vec![result_b, result_a]).expect("evidence b");

    assert_eq!(candidate_ids(&evidence_a), candidate_ids(&evidence_b));
    assert_eq!(
        candidate_ids(&evidence_a),
        vec![
            "run-b:candidate-run-b".to_owned(),
            "run-a:candidate-run-a".to_owned()
        ]
    );
    assert_eq!(
        evidence_a.evidence_set_hash(),
        evidence_b.evidence_set_hash()
    );
    assert_eq!(
        evidence_a.stop_summary().reason(),
        PortfolioStopReason::AllRunsCollected
    );
}

#[test]
fn cancellation_returns_no_partial_candidates_or_missing_result_error() {
    let fixture = Fixture::new();
    let cancellation = BackendCancellationToken::new();
    let run_a = fixture.run_with_cancellation("run-a", "profile-a", 10, b"a", &cancellation);
    let run_b = fixture.run_with_cancellation("run-b", "profile-b", 20, b"b", &cancellation);
    let plan = plan_portfolio(
        fixture.input_with_cancellation(vec![run_a.clone(), run_b], cancellation.clone()),
    )
    .expect("plan");
    let partial_result = fixture.proved_result(run_a);
    cancellation.cancel();

    let evidence =
        collect_portfolio_results(plan, vec![partial_result]).expect("cancelled evidence");

    assert_eq!(
        evidence.stop_summary().reason(),
        PortfolioStopReason::Cancelled
    );
    assert!(evidence.candidates().is_empty());
    assert_eq!(evidence.backend_results().len(), 1);
}

#[test]
fn collection_fail_closes_for_missing_unknown_and_duplicate_results() {
    let fixture = Fixture::new();
    let run_a = fixture.run("run-a", "profile-a", 10, b"a");
    let run_b = fixture.run("run-b", "profile-b", 20, b"b");
    let plan = plan_portfolio(fixture.input(vec![run_a.clone(), run_b.clone()])).expect("plan");
    let missing =
        collect_portfolio_results(plan.clone(), vec![fixture.proved_result(run_a.clone())]);
    assert!(matches!(
        missing,
        Err(PortfolioError::MissingBackendResult { run_id }) if run_id == "run-b"
    ));

    let unknown_run = fixture.run("run-z", "profile-z", 30, b"z");
    let unknown = collect_portfolio_results(
        plan.clone(),
        vec![
            fixture.proved_result(run_a.clone()),
            fixture.proved_result(run_b.clone()),
            fixture.proved_result(unknown_run),
        ],
    );
    assert!(matches!(
        unknown,
        Err(PortfolioError::UnknownBackendResult { run_id }) if run_id == "run-z"
    ));

    let duplicate_result = fixture.proved_result(run_b);
    let duplicate =
        collect_portfolio_results(plan, vec![duplicate_result.clone(), duplicate_result]);
    assert!(matches!(
        duplicate,
        Err(PortfolioError::DuplicateBackendResult { run_id }) if run_id == "run-b"
    ));
}

#[test]
fn planning_rejects_backend_runs_outside_the_target_problem() {
    let fixture = Fixture::new();
    let other_problem = minimal_problem_with_vc(8);
    let problem_mismatch = fixture.run_with_encoded_problem(
        "run-problem",
        "profile-a",
        10,
        fixture.encoded_problem_for(
            b"a",
            other_problem.problem_id(),
            fixture.problem.target_binding().clone(),
            ExpectedBackendResult::Unsat,
            ConcreteFormat::Tptp,
        ),
        ConcreteFormat::Tptp,
        &BackendCancellationToken::new(),
    );
    assert!(matches!(
        plan_portfolio(fixture.input(vec![problem_mismatch])),
        Err(PortfolioError::BackendRunProblemMismatch { run_id }) if run_id == "run-problem"
    ));

    let target_mismatch = fixture.run_with_encoded_problem(
        "run-target",
        "profile-a",
        10,
        fixture.encoded_problem_for(
            b"a",
            fixture.problem.problem_id(),
            target_binding(9),
            ExpectedBackendResult::Unsat,
            ConcreteFormat::Tptp,
        ),
        ConcreteFormat::Tptp,
        &BackendCancellationToken::new(),
    );
    assert!(matches!(
        plan_portfolio(fixture.input(vec![target_mismatch])),
        Err(PortfolioError::BackendRunTargetMismatch { run_id }) if run_id == "run-target"
    ));

    let format_mismatch = fixture.run_with_encoded_problem(
        "run-format",
        "profile-smt",
        10,
        fixture.encoded_problem_for(
            b"(assert true)",
            fixture.problem.problem_id(),
            fixture.problem.target_binding().clone(),
            ExpectedBackendResult::Unsat,
            ConcreteFormat::SmtLib,
        ),
        ConcreteFormat::SmtLib,
        &BackendCancellationToken::new(),
    );
    assert!(matches!(
        plan_portfolio(fixture.input(vec![format_mismatch])),
        Err(PortfolioError::BackendRunFormatMismatch { run_id }) if run_id == "run-format"
    ));
}

#[test]
fn result_metadata_mismatch_is_rejected() {
    let fixture = Fixture::new();
    let scheduled = fixture.run("run-a", "profile-a", 10, b"a");
    let mismatched_same_id = fixture.run("run-a", "profile-a", 10, b"different");
    let plan = plan_portfolio(fixture.input(vec![scheduled])).expect("plan");

    let error = collect_portfolio_results(plan, vec![fixture.proved_result(mismatched_same_id)]);

    assert!(matches!(
        error,
        Err(PortfolioError::BackendResultMetadataMismatch { run_id }) if run_id == "run-a"
    ));

    let scheduled = fixture.run("run-b", "profile-a", 10, b"a");
    let mismatched_command =
        fixture.run_with_command_id("run-b", "profile-a", 10, b"a", "different-command");
    let plan = plan_portfolio(fixture.input(vec![scheduled])).expect("plan");

    let error = collect_portfolio_results(plan, vec![fixture.proved_result(mismatched_command)]);

    assert!(matches!(
        error,
        Err(PortfolioError::BackendResultMetadataMismatch { run_id }) if run_id == "run-b"
    ));
}

#[test]
fn no_schedulable_or_budget_exhausted_plan_has_no_candidates() {
    let fixture = Fixture::new();
    let empty_plan = plan_portfolio(fixture.input(Vec::new())).expect("empty plan");
    let empty_evidence = collect_portfolio_results(empty_plan, Vec::new()).expect("empty evidence");
    assert_eq!(
        empty_evidence.stop_summary().reason(),
        PortfolioStopReason::NoSchedulableProfile
    );
    assert!(empty_evidence.candidates().is_empty());

    let over_budget = plan_portfolio(fixture.input_with_obligation_budget(
        vec![
            fixture.run("run-a", "profile-a", 10, b"a"),
            fixture.run("run-b", "profile-b", 20, b"b"),
        ],
        PortfolioBudget::with_max_scheduled_runs(1),
    ))
    .expect("budget plan");
    assert_eq!(
        over_budget.stop_summary().reason(),
        PortfolioStopReason::BudgetExhausted
    );
    assert!(over_budget.scheduled_runs().is_empty());
}

#[test]
fn stopped_plans_still_reject_unexpected_results() {
    let fixture = Fixture::new();
    let empty_plan = plan_portfolio(fixture.input(Vec::new())).expect("empty plan");
    let unexpected = fixture.run("run-z", "profile-z", 30, b"z");

    let error = collect_portfolio_results(empty_plan, vec![fixture.proved_result(unexpected)]);

    assert!(matches!(
        error,
        Err(PortfolioError::UnknownBackendResult { run_id }) if run_id == "run-z"
    ));

    let cancellation = BackendCancellationToken::new();
    cancellation.cancel();
    let cancelled_plan = plan_portfolio(fixture.input_with_cancellation(
        vec![fixture.run_with_cancellation("run-a", "profile-a", 10, b"a", &cancellation)],
        cancellation,
    ))
    .expect("cancelled plan");
    let unexpected = fixture.run("run-z", "profile-z", 30, b"z");

    let error = collect_portfolio_results(cancelled_plan, vec![fixture.proved_result(unexpected)]);

    assert!(matches!(
        error,
        Err(PortfolioError::UnknownBackendResult { run_id }) if run_id == "run-z"
    ));
}

#[test]
fn candidate_metadata_mismatch_fails_before_evidence_set() {
    let fixture = Fixture::new();
    for (index, reason) in [
        "unsupported_candidate_payload",
        "candidate_target_mismatch",
        "candidate_input_hash_mismatch",
        "candidate_provenance_mismatch",
        "candidate_label_mismatch",
        "candidate_symbol_mismatch",
    ]
    .into_iter()
    .enumerate()
    {
        let run_id = format!("run-{index}");
        let run = fixture.run(&run_id, "profile-a", 10, b"a");
        let candidate = candidate_with_mismatch(run.encoded_problem(), reason);
        let plan = plan_portfolio(fixture.input(vec![run.clone()])).expect("plan");
        let result = fixture.proved_result_with_unchecked_candidate(run, candidate);

        let error = collect_portfolio_results(plan, vec![result]);

        assert!(matches!(
            error,
            Err(PortfolioError::CandidateMetadataMismatch {
                run_id: rejected_run_id,
                reason: rejected_reason,
            }) if rejected_run_id == run_id && rejected_reason == reason
        ));
    }
}

#[test]
fn non_proof_backend_statuses_are_collected_without_formula_candidates() {
    let fixture = Fixture::new();
    let timeout = fixture.run("run-timeout", "profile-a", 10, b"a");
    let error = fixture.run("run-error", "profile-b", 20, b"b");
    let unknown = fixture.run("run-unknown", "profile-c", 30, b"c");
    let malformed = fixture.run("run-malformed", "profile-d", 40, b"d");
    let plan = plan_portfolio(fixture.input(vec![
        timeout.clone(),
        error.clone(),
        unknown.clone(),
        malformed.clone(),
    ]))
    .expect("plan");

    let evidence = collect_portfolio_results(
        plan,
        vec![
            fixture.status_result_with_diagnostic(
                timeout,
                BackendRunStatus::Timeout,
                "backend_timeout",
            ),
            fixture.status_result_with_diagnostic(error, BackendRunStatus::Error, "backend_error"),
            fixture.observed_unknown_result(unknown),
            fixture.malformed_result(malformed),
        ],
    )
    .expect("evidence");

    assert_eq!(
        evidence.stop_summary().reason(),
        PortfolioStopReason::AllRunsCollected
    );
    assert!(evidence.candidates().is_empty());
    assert_eq!(evidence.backend_results().len(), 4);
    assert_eq!(
        result_status(&evidence, "run-timeout"),
        BackendRunStatus::Timeout
    );
    assert_eq!(
        result_status(&evidence, "run-error"),
        BackendRunStatus::Error
    );
    assert_eq!(
        result_status(&evidence, "run-unknown"),
        BackendRunStatus::Unknown
    );
    assert_eq!(
        result_status(&evidence, "run-malformed"),
        BackendRunStatus::Error
    );
    assert!(result_has_diagnostic(
        &evidence,
        "run-timeout",
        "backend_timeout"
    ));
    assert!(result_has_diagnostic(
        &evidence,
        "run-error",
        "backend_error"
    ));
    assert!(result_has_diagnostic(
        &evidence,
        "run-unknown",
        "backend_result_unknown"
    ));
    assert!(result_has_diagnostic(
        &evidence,
        "run-malformed",
        "backend_result_malformed"
    ));
}

#[test]
fn counterexample_status_produces_untrusted_counterexample_candidate() {
    let fixture = Fixture::new();
    let run = fixture.run("run-counterexample", "profile-a", 10, b"a");
    let plan = plan_portfolio(fixture.input(vec![run.clone()])).expect("plan");

    let evidence = collect_portfolio_results(plan, vec![fixture.counterexample_result(run)])
        .expect("evidence");

    assert_eq!(evidence.candidates().len(), 1);
    assert_eq!(
        evidence.candidates()[0].candidate_kind(),
        PortfolioCandidateKind::Counterexample
    );
    assert_eq!(
        evidence.candidates()[0].evidence_format(),
        PortfolioEvidenceFormat::Counterexample
    );
}

#[test]
fn portfolio_source_excludes_trusted_or_downstream_boundary_strings() {
    let source = include_str!("../portfolio.rs");
    let prohibited = [
        ["mizar_", "kernel::"].concat(),
        ["kernel", "_verified"].concat(),
        ["Kernel", "CheckResult"].concat(),
        ["Proof", "Witness"].concat(),
        ["Proof", "WitnessDraft"].concat(),
        ["ProofPolicy", "Evaluator"].concat(),
        ["proof", "_cache"].concat(),
        ["cache", "_promotion"].concat(),
        ["accepted", "_proof_status"].concat(),
        ["caller", "_supplied"].concat(),
        ["instantiated", "_formulas"].concat(),
        ["Sat", "Problem"].concat(),
        ["DI", "MACS"].concat(),
        ["real", "_output_extraction"].concat(),
        ["Resolution", "Trace"].concat(),
        ["Mini", "SAT"].concat(),
    ];
    for prohibited in prohibited {
        assert!(
            !source.contains(&prohibited),
            "portfolio source must not contain prohibited boundary string {prohibited}"
        );
    }
}

#[derive(Clone)]
struct Fixture {
    problem: AtpProblem,
    vc_hash: Hash,
    provenance_hash: Hash,
}

impl Fixture {
    fn new() -> Self {
        Self {
            problem: minimal_problem(),
            vc_hash: hash_with_seed(3),
            provenance_hash: hash_with_seed(9),
        }
    }

    fn input(&self, backend_runs: Vec<BackendRunInput>) -> PortfolioInput {
        self.input_with_obligation_budget(backend_runs, PortfolioBudget::unbounded())
    }

    fn input_with_obligation_budget(
        &self,
        backend_runs: Vec<BackendRunInput>,
        obligation_budget: PortfolioBudget,
    ) -> PortfolioInput {
        self.input_parts(
            backend_runs,
            obligation_budget,
            BackendCancellationToken::new(),
        )
    }

    fn input_with_cancellation(
        &self,
        backend_runs: Vec<BackendRunInput>,
        cancellation: BackendCancellationToken,
    ) -> PortfolioInput {
        self.input_parts(backend_runs, PortfolioBudget::unbounded(), cancellation)
    }

    fn input_parts(
        &self,
        backend_runs: Vec<BackendRunInput>,
        obligation_budget: PortfolioBudget,
        cancellation: BackendCancellationToken,
    ) -> PortfolioInput {
        PortfolioInput::new(PortfolioInputParts {
            portfolio_id: PortfolioId::new("portfolio").expect("portfolio id"),
            vc_hash: self.vc_hash,
            atp_problem: self.problem.clone(),
            backend_runs,
            obligation_budget,
            scheduler_budget: PortfolioBudget::unbounded(),
            policy_constraints: PortfolioPolicyConstraints::new(),
            cancellation,
        })
    }

    fn run(
        &self,
        run_id: &str,
        profile_id: &str,
        priority: u32,
        input_text: &[u8],
    ) -> BackendRunInput {
        self.run_with_cancellation(
            run_id,
            profile_id,
            priority,
            input_text,
            &BackendCancellationToken::new(),
        )
    }

    fn run_with_cancellation(
        &self,
        run_id: &str,
        profile_id: &str,
        priority: u32,
        input_text: &[u8],
        cancellation: &BackendCancellationToken,
    ) -> BackendRunInput {
        BackendRunInput::new(
            BackendRunId::new(run_id).expect("run id"),
            self.encoded_problem(input_text),
            BackendProfile::new(
                BackendProfileId::new(profile_id).expect("profile id"),
                BackendKind::new("mock").expect("backend kind"),
                ConcreteFormat::Tptp,
            )
            .with_deterministic_priority(priority),
            BackendCommand::new("mock-backend", Vec::new()).expect("command"),
            BackendResourceLimits::new(),
            BackendIoMode::Stdin,
            cancellation.clone(),
        )
    }

    fn run_with_command_id(
        &self,
        run_id: &str,
        profile_id: &str,
        priority: u32,
        input_text: &[u8],
        command_id: &str,
    ) -> BackendRunInput {
        BackendRunInput::new(
            BackendRunId::new(run_id).expect("run id"),
            self.encoded_problem(input_text),
            BackendProfile::new(
                BackendProfileId::new(profile_id).expect("profile id"),
                BackendKind::new("mock").expect("backend kind"),
                ConcreteFormat::Tptp,
            )
            .with_deterministic_priority(priority),
            BackendCommand::new("mock-backend", Vec::new())
                .expect("command")
                .with_semantic_executable_id(command_id)
                .expect("semantic command id"),
            BackendResourceLimits::new(),
            BackendIoMode::Stdin,
            BackendCancellationToken::new(),
        )
    }

    fn run_with_encoded_problem(
        &self,
        run_id: &str,
        profile_id: &str,
        priority: u32,
        encoded_problem: EncodedBackendProblem,
        profile_format: ConcreteFormat,
        cancellation: &BackendCancellationToken,
    ) -> BackendRunInput {
        BackendRunInput::new(
            BackendRunId::new(run_id).expect("run id"),
            encoded_problem,
            BackendProfile::new(
                BackendProfileId::new(profile_id).expect("profile id"),
                BackendKind::new("mock").expect("backend kind"),
                profile_format,
            )
            .with_deterministic_priority(priority),
            BackendCommand::new("mock-backend", Vec::new()).expect("command"),
            BackendResourceLimits::new(),
            BackendIoMode::Stdin,
            cancellation.clone(),
        )
    }

    fn encoded_problem(&self, input_text: &[u8]) -> EncodedBackendProblem {
        self.encoded_problem_for(
            input_text,
            self.problem.problem_id(),
            self.problem.target_binding().clone(),
            self.problem.expected_result(),
            ConcreteFormat::Tptp,
        )
    }

    fn encoded_problem_for(
        &self,
        input_text: &[u8],
        problem_id: AtpProblemId,
        target_binding: AtpTargetBinding,
        expected_result: ExpectedBackendResult,
        concrete_format: ConcreteFormat,
    ) -> EncodedBackendProblem {
        EncodedBackendProblem::new(EncodedBackendProblemParts {
            problem_id,
            target_binding,
            expected_result,
            concrete_format,
            logic_profile_name: self.problem.logic_profile().name().as_str().to_owned(),
            logic_fragment: match concrete_format {
                ConcreteFormat::Tptp => "Fof",
                ConcreteFormat::SmtLib => "QF_UF",
            }
            .to_owned(),
            input_text: input_text.to_vec(),
            formula_labels: vec!["ax_1".to_owned(), "conj_1".to_owned()],
            symbol_bindings: vec!["P".to_owned()],
            provenance_hash: self.provenance_hash,
        })
        .expect("encoded problem")
    }

    fn proved_result(&self, run: BackendRunInput) -> BackendRunResult {
        let candidate = matching_candidate(
            run.encoded_problem(),
            format!("candidate-{}", run.run_id().as_str()),
        );
        self.proved_result_with_candidate(run, candidate)
    }

    fn proved_result_with_candidate(
        &self,
        run: BackendRunInput,
        candidate: BackendCandidateEvidence,
    ) -> BackendRunResult {
        let base = synthetic_backend_result(&run, BackendRunStatus::Unknown);
        classify_backend_observation(
            base,
            BackendObservation::new(BackendObservedResult::Unsat)
                .with_candidate_evidence(candidate),
        )
    }

    fn proved_result_with_unchecked_candidate(
        &self,
        run: BackendRunInput,
        candidate: BackendCandidateEvidence,
    ) -> BackendRunResult {
        classify_backend_observation(
            synthetic_backend_result(&run, BackendRunStatus::Proved),
            BackendObservation::new(BackendObservedResult::Unsat)
                .with_candidate_evidence(candidate),
        )
    }

    fn status_result_with_diagnostic(
        &self,
        run: BackendRunInput,
        status: BackendRunStatus,
        diagnostic_key: &'static str,
    ) -> BackendRunResult {
        synthetic_backend_result_with_diagnostics(
            &run,
            status,
            vec![BackendDiagnostic::new(
                diagnostic_key,
                "synthetic diagnostic",
            )],
        )
    }

    fn observed_unknown_result(&self, run: BackendRunInput) -> BackendRunResult {
        classify_backend_observation(
            synthetic_backend_result(&run, BackendRunStatus::Unknown),
            BackendObservation::new(BackendObservedResult::Unknown),
        )
    }

    fn malformed_result(&self, run: BackendRunInput) -> BackendRunResult {
        classify_backend_observation(
            synthetic_backend_result(&run, BackendRunStatus::Unknown),
            BackendObservation::new(BackendObservedResult::Malformed),
        )
    }

    fn counterexample_result(&self, run: BackendRunInput) -> BackendRunResult {
        classify_backend_observation(
            synthetic_backend_result(&run, BackendRunStatus::Unknown),
            BackendObservation::new(BackendObservedResult::Sat).with_counterexample(
                BackendCounterexample::new(b"model".to_vec(), true).expect("counterexample"),
            ),
        )
    }
}

fn run_ids(runs: &[BackendRunInput]) -> Vec<String> {
    runs.iter()
        .map(|run| run.run_id().as_str().to_owned())
        .collect()
}

fn candidate_ids(evidence: &PortfolioEvidenceSet) -> Vec<String> {
    evidence
        .candidates()
        .iter()
        .map(|candidate| candidate.candidate_id().as_str().to_owned())
        .collect()
}

fn result_status(evidence: &PortfolioEvidenceSet, run_id: &str) -> BackendRunStatus {
    evidence
        .backend_results()
        .iter()
        .find(|result| result.run_id().as_str() == run_id)
        .map(BackendRunResult::status)
        .expect("result exists")
}

fn result_has_diagnostic(
    evidence: &PortfolioEvidenceSet,
    run_id: &str,
    diagnostic_key: &str,
) -> bool {
    evidence
        .backend_results()
        .iter()
        .find(|result| result.run_id().as_str() == run_id)
        .expect("result exists")
        .diagnostics()
        .iter()
        .any(|diagnostic| diagnostic.key() == diagnostic_key)
}

fn matching_candidate(
    problem: &EncodedBackendProblem,
    candidate_id: impl Into<String>,
) -> BackendCandidateEvidence {
    BackendCandidateEvidence::new(
        candidate_id,
        BackendCandidatePayload::FormulaSubstitutionBytes(b"candidate".to_vec()),
        problem.target_binding().clone(),
        problem.input_hash(),
        problem.provenance_hash(),
        problem.formula_labels().to_vec(),
        problem.symbol_bindings().to_vec(),
    )
    .expect("candidate")
}

fn candidate_with_mismatch(
    problem: &EncodedBackendProblem,
    reason: &'static str,
) -> BackendCandidateEvidence {
    let payload = if reason == "unsupported_candidate_payload" {
        BackendCandidatePayload::BackendLog(vec![1])
    } else {
        BackendCandidatePayload::FormulaSubstitutionBytes(b"candidate".to_vec())
    };
    let target_binding = if reason == "candidate_target_mismatch" {
        target_binding(99)
    } else {
        problem.target_binding().clone()
    };
    let encoded_problem_hash = if reason == "candidate_input_hash_mismatch" {
        hash_with_seed(99)
    } else {
        problem.input_hash()
    };
    let provenance_hash = if reason == "candidate_provenance_mismatch" {
        hash_with_seed(98)
    } else {
        problem.provenance_hash()
    };
    let formula_label_refs = if reason == "candidate_label_mismatch" {
        vec!["different_label".to_owned()]
    } else {
        problem.formula_labels().to_vec()
    };
    let symbol_binding_refs = if reason == "candidate_symbol_mismatch" {
        vec!["DifferentSymbol".to_owned()]
    } else {
        problem.symbol_bindings().to_vec()
    };
    BackendCandidateEvidence::new(
        format!("candidate-{reason}"),
        payload,
        target_binding,
        encoded_problem_hash,
        provenance_hash,
        formula_label_refs,
        symbol_binding_refs,
    )
    .expect("candidate")
}

fn minimal_problem() -> AtpProblem {
    minimal_problem_with_vc(7)
}

fn minimal_problem_with_vc(vc_index: u32) -> AtpProblem {
    AtpProblem::try_new(AtpProblemParts {
        vc_id: VcId::new(vc_index as usize),
        target_binding: target_binding(vc_index),
        logic_profile: LogicProfile::try_new(
            "fof-fixture",
            LogicFragment::Fof,
            EqualitySupport::Supported,
            QuantifierPolicy::PropositionalOnly,
            SoftTypeStrategy::BackendSorts,
            NativePropertySupport::Unsupported,
            BTreeSet::from([ConcreteFormat::Tptp]),
        )
        .expect("logic profile"),
        expected_result: ExpectedBackendResult::Unsat,
        declarations: vec![AtpDeclaration::new(
            AtpDeclarationId::new(1),
            AtpDeclarationKind::Predicate,
            "P",
            0,
            AtpProvenanceId::new(1),
        )],
        axioms: vec![AtpFormula::new(
            AtpFormulaId::new(1),
            AtpFormulaTree::Atom(AtpAtom::new("P", Vec::new())),
            AtpProvenanceId::new(2),
        )],
        conjecture: AtpFormula::new(
            AtpFormulaId::new(2),
            AtpFormulaTree::Atom(AtpAtom::new("P", Vec::new())),
            AtpProvenanceId::new(3),
        ),
        type_context: AtpTypeContext::new(Vec::new()),
        properties: Vec::new(),
        symbol_map: vec![AtpSymbolMapEntry::new(
            "P",
            AtpSymbolSource::MizarSymbol(AtpSourceBinding::new("pred:P")),
        )],
        provenance: vec![
            AtpProvenance::new(
                AtpProvenanceId::new(1),
                AtpSourceRef::LocalHypothesis(AtpSourceBinding::new("decl:P")),
                "decl",
            ),
            AtpProvenance::new(
                AtpProvenanceId::new(2),
                AtpSourceRef::CitedPremise(AtpSourceBinding::new("premise:1")),
                "premise",
            ),
            AtpProvenance::new(
                AtpProvenanceId::new(3),
                AtpSourceRef::GeneratedVcFact(AtpSourceBinding::new("goal:1")),
                "goal",
            ),
        ],
        diagnostics: Vec::new(),
    })
    .expect("minimal problem")
}

fn target_binding(vc_index: u32) -> AtpTargetBinding {
    AtpTargetBinding::new(
        AtpFingerprint::new(18, format!("target-vc-{vc_index}").into_bytes()).expect("fingerprint"),
        AtpSourceBinding::new(format!("vc:{vc_index}")),
    )
    .expect("target binding")
}

fn hash_with_seed(seed: u8) -> Hash {
    Hash::from_bytes([seed; Hash::BYTE_LEN])
}

#[cfg(unix)]
fn process_run(
    fixture: &mut Fixture,
    id: &str,
    command: BackendCommand,
    timeout: Duration,
    cancellation: &BackendCancellationToken,
) -> BackendRunInput {
    let problem = &fixture.problem;
    fixture.problem = AtpProblem::try_new(AtpProblemParts {
        vc_id: problem.vc_id(),
        target_binding: problem.target_binding().clone(),
        logic_profile: LogicProfile::try_new(
            "fof-process-fixture",
            LogicFragment::Fof,
            EqualitySupport::Supported,
            QuantifierPolicy::PropositionalOnly,
            SoftTypeStrategy::GuardPredicates,
            NativePropertySupport::Unsupported,
            BTreeSet::from([ConcreteFormat::Tptp]),
        )
        .expect("supported FOF profile"),
        expected_result: problem.expected_result(),
        declarations: problem.declarations().to_vec(),
        axioms: problem.axioms().to_vec(),
        conjecture: problem.conjecture().clone(),
        type_context: AtpTypeContext::new(vec![crate::problem::AtpTypeGuard::new(
            crate::problem::AtpTypeGuardId::new(1),
            AtpFormulaTree::Atom(AtpAtom::new("P", vec![])),
            AtpProvenanceId::new(2),
        )]),
        properties: problem.properties().to_vec(),
        symbol_map: problem.symbol_map().to_vec(),
        provenance: problem.provenance().to_vec(),
        diagnostics: problem.diagnostics().to_vec(),
    })
    .expect("supported process fixture");
    BackendRunInput::new(
        BackendRunId::new(id).expect("run id"),
        EncodedBackendProblem::encode(&fixture.problem, ConcreteFormat::Tptp)
            .expect("real encoding"),
        BackendProfile::new(
            BackendProfileId::new(id).expect("profile id"),
            BackendKind::new("local-child-diagnostic").expect("backend kind"),
            ConcreteFormat::Tptp,
        ),
        command,
        BackendResourceLimits::new().with_wall_timeout(timeout),
        BackendIoMode::Stdin,
        cancellation.clone(),
    )
    .with_random_seed(17)
}

#[cfg(unix)]
#[test]
fn execute_portfolio_dispatches_encoded_bytes_in_canonical_order_and_replays() {
    let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut fixture = Fixture::new();
    let marker = std::env::temp_dir().join(format!("atp-portfolio-order-{}", std::process::id()));
    let cancellation = BackendCancellationToken::new();
    let runs = [
        (
            "a",
            "[ ! -s \"$1\" ] || exit 1; printf 'a' >> \"$1\"; /bin/cat",
        ),
        (
            "b",
            "[ \"$(/bin/cat \"$1\")\" = a ] || exit 1; printf 'b' >> \"$1\"; printf 'unsat\\n'",
        ),
    ]
    .map(|(id, script)| {
        process_run(
            &mut fixture,
            id,
            BackendCommand::new(
                "/bin/sh",
                vec![
                    "-c".into(),
                    script.into(),
                    "--".into(),
                    marker.to_string_lossy().into_owned(),
                ],
            )
            .expect("command"),
            Duration::from_secs(5),
            &cancellation,
        )
    });
    let first = plan_portfolio(fixture.input(runs.iter().rev().cloned().collect())).expect("plan");
    let replay = plan_portfolio(fixture.input(runs.to_vec())).expect("replay plan");
    assert_eq!(first.plan_hash(), replay.plan_hash());
    std::fs::write(&marker, b"").expect("reset order marker");
    let evidence = execute_portfolio(first.clone()).expect("execution");
    assert_eq!(std::fs::read(&marker).expect("dispatch order"), b"ab");
    assert_eq!(
        evidence.stop_summary().reason(),
        PortfolioStopReason::AllRunsCollected
    );
    assert_eq!(evidence.backend_results().len(), 2);
    for (result, run) in evidence
        .backend_results()
        .iter()
        .zip(first.scheduled_runs())
    {
        assert_eq!(result.run_id(), run.run_id());
        assert_eq!(
            result.command_fingerprint(),
            backend_run_command_fingerprint(run)
        );
        assert_eq!(result.encoded_problem(), run.encoded_problem());
        assert_eq!(result.status(), BackendRunStatus::Unknown);
        assert_eq!(result.observed_result(), None);
        assert!(result.candidate_evidence().is_none());
        assert!(result.child_reaped());
    }
    assert_eq!(
        evidence.backend_results()[0].stdout().retained_bytes(),
        runs[0].encoded_problem().input_text()
    );
    assert_eq!(
        evidence.backend_results()[1].stdout().retained_bytes(),
        b"unsat\n"
    );
    assert!(evidence.candidates().is_empty());
    let collected = collect_portfolio_results(
        first,
        evidence.backend_results().iter().rev().cloned().collect(),
    )
    .expect("unchanged collector");
    assert_eq!(evidence, collected);
    std::fs::write(&marker, b"").expect("reset order marker");
    let repeated = execute_portfolio(replay).expect("replay execution");
    assert_eq!(std::fs::read(&marker).expect("replay order"), b"ab");
    assert_eq!(evidence.evidence_set_hash(), repeated.evidence_set_hash());
    std::fs::remove_file(marker).expect("remove order marker");
}

#[cfg(unix)]
#[test]
fn execute_portfolio_continues_after_actual_spawn_error_exit_timeout_and_run_cancel() {
    let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut fixture = Fixture::new();
    let cancelled_run = BackendCancellationToken::new();
    cancelled_run.cancel();
    let independent = BackendCancellationToken::new();
    let runs = [
        (
            "a-spawn",
            BackendCommand::new("/dev/null/absent-atp-backend", vec![]).expect("missing command"),
            &independent,
        ),
        (
            "b-exit",
            BackendCommand::new("/bin/sh", vec!["-c".into(), "exit 7".into()])
                .expect("exit command"),
            &independent,
        ),
        (
            "c-timeout",
            BackendCommand::new("/bin/sh", vec!["-c".into(), "while :; do :; done".into()])
                .expect("timeout command"),
            &independent,
        ),
        (
            "d-cancel",
            BackendCommand::new("/bin/sh", vec!["-c".into(), "exit 99".into()])
                .expect("cancel command"),
            &cancelled_run,
        ),
        (
            "e-last",
            BackendCommand::new("/bin/sh", vec!["-c".into(), "printf 'unsat\\n'".into()])
                .expect("last command"),
            &independent,
        ),
    ]
    .map(|(id, command, token)| {
        process_run(&mut fixture, id, command, Duration::from_millis(200), token)
    });
    let evidence = execute_portfolio(plan_portfolio(fixture.input(runs.to_vec())).expect("plan"))
        .expect("execution");
    assert_eq!(
        evidence.stop_summary().reason(),
        PortfolioStopReason::AllRunsCollected
    );
    assert_eq!(
        evidence
            .backend_results()
            .iter()
            .map(BackendRunResult::status)
            .collect::<Vec<_>>(),
        vec![
            BackendRunStatus::Error,
            BackendRunStatus::Error,
            BackendRunStatus::Timeout,
            BackendRunStatus::Cancelled,
            BackendRunStatus::Unknown
        ]
    );
    for index in [1, 2, 4] {
        assert!(evidence.backend_results()[index].child_reaped());
    }
    assert!(
        evidence.backend_results()[0]
            .diagnostics()
            .iter()
            .any(|d| d.key() == "spawn_failed")
    );
    assert_eq!(
        evidence.backend_results()[1]
            .exit_status()
            .expect("exit status")
            .code(),
        Some(7)
    );
    assert_eq!(
        evidence.backend_results()[4].stdout().retained_bytes(),
        b"unsat\n"
    );
    assert!(
        evidence
            .backend_results()
            .iter()
            .all(|result| result.candidate_evidence().is_none()
                && result.observed_result().is_none())
    );
    assert!(evidence.candidates().is_empty());
}

#[cfg(unix)]
#[test]
fn execute_portfolio_never_launches_stopped_or_cancelled_plans() {
    let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut fixture = Fixture::new();
    let marker = std::env::temp_dir().join(format!("atp-portfolio-stopped-{}", std::process::id()));
    let _ = std::fs::remove_file(&marker);
    let token = BackendCancellationToken::new();
    let run = process_run(
        &mut fixture,
        "a",
        BackendCommand::new(
            "/bin/sh",
            vec![
                "-c".into(),
                "printf launched > \"$1\"".into(),
                "--".into(),
                marker.to_string_lossy().into_owned(),
            ],
        )
        .expect("command"),
        Duration::from_secs(5),
        &token,
    );
    let mut scheduler_stopped = fixture.input(vec![run.clone()]);
    scheduler_stopped.scheduler_budget = PortfolioBudget::with_max_scheduled_runs(0);
    let pre_cancel = BackendCancellationToken::new();
    pre_cancel.cancel();
    for (input, reason) in [
        (
            fixture.input(vec![]),
            PortfolioStopReason::NoSchedulableProfile,
        ),
        (
            fixture.input_with_cancellation(vec![run.clone()], pre_cancel),
            PortfolioStopReason::Cancelled,
        ),
        (
            fixture.input_with_obligation_budget(
                vec![run.clone()],
                PortfolioBudget::with_max_scheduled_runs(0),
            ),
            PortfolioStopReason::BudgetExhausted,
        ),
        (scheduler_stopped, PortfolioStopReason::BudgetExhausted),
    ] {
        let evidence = execute_portfolio(plan_portfolio(input).expect("stopped plan"))
            .expect("stopped execution");
        assert_eq!(evidence.stop_summary().reason(), reason);
        assert!(evidence.backend_results().is_empty());
        assert!(evidence.candidates().is_empty());
    }
    let plan = plan_portfolio(fixture.input_with_cancellation(vec![run], token.clone()))
        .expect("active plan");
    assert_eq!(plan.scheduled_runs().len(), 1);
    token.cancel();
    let evidence = execute_portfolio(plan).expect("cancelled execution");
    assert_eq!(
        evidence.stop_summary().reason(),
        PortfolioStopReason::Cancelled
    );
    assert!(evidence.backend_results().is_empty());
    assert!(evidence.candidates().is_empty());
    assert!(!marker.exists());
}

#[cfg(unix)]
#[test]
fn execute_portfolio_preserves_shared_and_distinct_inflight_cancellation() {
    let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut fixture = Fixture::new();
    for (label, shared, release, status) in [
        ("shared", true, false, BackendRunStatus::Cancelled),
        ("distinct-complete", false, true, BackendRunStatus::Unknown),
        ("distinct-timeout", false, false, BackendRunStatus::Timeout),
    ] {
        let marker =
            std::env::temp_dir().join(format!("atp-portfolio-{label}-{}", std::process::id()));
        let released = marker.with_extension("release");
        let _ = std::fs::remove_file(&marker);
        let _ = std::fs::remove_file(&released);
        let portfolio_token = BackendCancellationToken::new();
        let run_token = if shared {
            portfolio_token.clone()
        } else {
            BackendCancellationToken::new()
        };
        let runs = [
            (
                "a",
                "printf ready > \"$1\"; while [ ! -f \"$2\" ]; do :; done; printf done",
            ),
            ("b", "printf following >> \"$1\""),
        ]
        .map(|(id, script)| {
            process_run(
                &mut fixture,
                id,
                BackendCommand::new(
                    "/bin/sh",
                    vec![
                        "-c".into(),
                        script.into(),
                        "--".into(),
                        marker.to_string_lossy().into_owned(),
                        released.to_string_lossy().into_owned(),
                    ],
                )
                .expect("command"),
                if label == "distinct-timeout" {
                    Duration::from_secs(1)
                } else {
                    Duration::from_secs(5)
                },
                &run_token,
            )
        });
        let plan =
            plan_portfolio(fixture.input_with_cancellation(runs.to_vec(), portfolio_token.clone()))
                .expect("plan");
        let worker = std::thread::spawn(move || execute_portfolio(plan));
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut started = false;
        while std::time::Instant::now() < deadline {
            if std::fs::read(&marker).is_ok_and(|bytes| bytes == b"ready") {
                started = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        portfolio_token.cancel();
        if release {
            std::fs::write(&released, b"").expect("release independent child");
        }
        let evidence = worker
            .join()
            .expect("execution thread")
            .expect("cancelled evidence");
        assert!(
            started,
            "child must signal readiness before cancellation: {label}"
        );
        assert_eq!(
            evidence.stop_summary().reason(),
            PortfolioStopReason::Cancelled
        );
        assert_eq!(evidence.backend_results().len(), 1, "{label}");
        assert_eq!(evidence.backend_results()[0].status(), status, "{label}");
        assert!(evidence.backend_results()[0].child_reaped());
        assert_eq!(std::fs::read(&marker).expect("launch marker"), b"ready");
        assert!(evidence.candidates().is_empty());
        assert_eq!(run_token.is_cancelled(), shared);
        if release {
            assert_eq!(
                evidence.backend_results()[0].stdout().retained_bytes(),
                b"done"
            );
            std::fs::remove_file(released).expect("remove release marker");
        }
        std::fs::remove_file(marker).expect("remove readiness marker");
    }
}

mod guarded_vampire_composition {
    use super::*;
    use crate::backend::{BackendTermination, BackendVersionProbe, run_vampire_backend};
    use mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff;

    fn input(ids: &[&str]) -> (PortfolioInput, VcKernelEvidenceHandoff) {
        let (problem, handoff) = crate::translator::backend_extraction_fixture();
        let executable = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.tools/provers/vampire-4.9/vampire");
        let command = BackendCommand::new(
            &executable,
            [
                "--mode",
                "vampire",
                "--input_syntax",
                "tptp",
                "--proof",
                "tptp",
                "--output_axiom_names",
                "on",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        )
        .expect("pinned command");
        let profile = BackendProfile::new(
            BackendProfileId::new("portfolio-vampire").unwrap(),
            BackendKind::new("vampire").unwrap(),
            ConcreteFormat::Tptp,
        )
        .with_version_probe(
            BackendVersionProbe::new(executable, vec!["--version".into()], Duration::from_secs(5))
                .unwrap(),
        );
        let encoded = EncodedBackendProblem::encode(&problem, ConcreteFormat::Tptp).unwrap();
        let runs = ids
            .iter()
            .map(|id| {
                BackendRunInput::new(
                    BackendRunId::new(*id).unwrap(),
                    encoded.clone(),
                    profile
                        .clone()
                        .with_deterministic_priority(u32::from(id.as_bytes()[0])),
                    command.clone(),
                    BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(20)),
                    BackendIoMode::PrivateProblemFile,
                    BackendCancellationToken::new(),
                )
            })
            .collect();
        (
            PortfolioInput::new(PortfolioInputParts {
                portfolio_id: PortfolioId::new("guarded-portfolio").unwrap(),
                vc_hash: hash_with_seed(3),
                atp_problem: problem,
                backend_runs: runs,
                obligation_budget: PortfolioBudget::unbounded(),
                scheduler_budget: PortfolioBudget::unbounded(),
                policy_constraints: PortfolioPolicyConstraints::new(),
                cancellation: BackendCancellationToken::new(),
            }),
            handoff,
        )
    }

    #[test]
    fn genuine_portfolio_matches_manual_composition_and_kernel_accepts_bytes() {
        let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (input, handoff) = input(&["a"]);
        let problem = input.atp_problem.clone();
        let plan = plan_portfolio(input.clone()).unwrap();
        let results = plan
            .scheduled_runs()
            .iter()
            .cloned()
            .map(|run| run_vampire_backend(run, &problem, &handoff, Some([1, 2, 0, 2])))
            .collect();
        let manual = collect_portfolio_results(plan, results).unwrap();
        let composed = execute_vampire_portfolio(input, &handoff, Some([1, 2, 0, 2])).unwrap();
        assert_eq!(composed.plan_hash(), manual.plan_hash());
        assert_eq!(composed.candidates(), manual.candidates());
        assert_eq!(composed.stop_summary(), manual.stop_summary());
        assert_eq!(composed.candidates().len(), 1);
        assert_eq!(
            composed.candidates()[0].evidence_format(),
            PortfolioEvidenceFormat::FormulaSubstitutionBytes
        );
        let result = &composed.backend_results()[0];
        assert_eq!(result.status(), BackendRunStatus::Proved);
        assert_eq!(result.observed_result(), Some(BackendObservedResult::Unsat));
        assert!(result.child_reaped());
        let candidate = result.candidate_evidence().unwrap();
        assert_eq!(
            Some(candidate),
            manual.backend_results()[0].candidate_evidence()
        );
        assert!(
            matches!(candidate.payload(), BackendCandidatePayload::FormulaSubstitutionBytes(bytes) if !bytes.is_empty())
        );
        crate::translator::assert_kernel_accepts_instance_candidate(candidate, &handoff);
    }

    #[test]
    fn shuffled_genuine_runs_keep_stable_order_and_collect_after_success() {
        let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (mut input, handoff) = input(&["b", "a"]);
        let first = execute_vampire_portfolio(input.clone(), &handoff, Some([1, 2, 0, 2])).unwrap();
        input.backend_runs.reverse();
        let second = execute_vampire_portfolio(input, &handoff, Some([1, 2, 0, 2])).unwrap();
        assert_eq!(first.plan_hash(), second.plan_hash());
        assert_eq!(first.candidates(), second.candidates());
        assert_eq!(first.candidates().len(), 2);
        assert_eq!(
            first
                .backend_results()
                .iter()
                .map(|run| run.run_id().as_str())
                .collect::<Vec<_>>(),
            vec!["a", "b"]
        );
        assert_eq!(
            first
                .candidates()
                .iter()
                .map(|candidate| candidate.source_run_id().as_str())
                .collect::<Vec<_>>(),
            vec!["a", "b"]
        );
        for evidence in [&first, &second] {
            assert_eq!(
                evidence.stop_summary().reason(),
                PortfolioStopReason::AllRunsCollected
            );
            assert_eq!(evidence.backend_results().len(), 2);
            for run in evidence.backend_results() {
                assert_eq!(run.status(), BackendRunStatus::Proved);
                crate::translator::assert_kernel_accepts_instance_candidate(
                    run.candidate_evidence().unwrap(),
                    &handoff,
                );
            }
        }
    }

    #[test]
    fn literal_zero_and_exhausted_finder_limits_preserve_unsat_without_candidates() {
        let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (input, handoff) = input(&["a"]);
        for limits in [None, Some([0; 4]), Some([1, 1, 0, 2])] {
            let evidence = execute_vampire_portfolio(input.clone(), &handoff, limits).unwrap();
            assert_eq!(evidence.backend_results().len(), 1);
            let run = &evidence.backend_results()[0];
            assert_eq!(run.observed_result(), Some(BackendObservedResult::Unsat));
            assert_ne!(run.status(), BackendRunStatus::Proved);
            assert!(run.candidate_evidence().is_none());
            assert!(evidence.candidates().is_empty());
        }
    }

    #[test]
    fn local_guard_refusal_continues_and_foreign_handoff_cannot_supply_evidence() {
        let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (input, handoff) = input(&["a", "b"]);
        for foreign_bytes in [true, false] {
            let mut input = input.clone();
            let run = &input.backend_runs[0];
            let encoded = run.encoded_problem();
            let foreign = EncodedBackendProblem::new(EncodedBackendProblemParts {
                problem_id: encoded.problem_id(),
                target_binding: encoded.target_binding().clone(),
                expected_result: encoded.expected_result(),
                concrete_format: encoded.concrete_format(),
                logic_profile_name: encoded.logic_profile_name().into(),
                logic_fragment: encoded.logic_fragment().into(),
                input_text: b"fof(foreign,axiom,$false).".to_vec(),
                formula_labels: encoded.formula_labels().to_vec(),
                symbol_bindings: encoded.symbol_bindings().to_vec(),
                provenance_hash: encoded.provenance_hash(),
            })
            .unwrap();
            input.backend_runs[0] = BackendRunInput::new(
                run.run_id().clone(),
                if foreign_bytes {
                    foreign
                } else {
                    encoded.clone()
                },
                run.profile().clone(),
                if foreign_bytes {
                    run.command().clone()
                } else {
                    BackendCommand::new("/bin/false", vec![]).unwrap()
                },
                run.resource_limits().clone(),
                run.io_mode(),
                BackendCancellationToken::new(),
            );
            let evidence = execute_vampire_portfolio(input, &handoff, Some([1, 2, 0, 2])).unwrap();
            let refused = &evidence.backend_results()[0];
            assert_eq!(refused.termination(), BackendTermination::NotStarted);
            assert!(refused.version_record().is_none());
            assert!(refused.candidate_evidence().is_none());
            assert!(
                refused
                    .diagnostics()
                    .iter()
                    .any(|d| d.key() == "vampire_guarded_input_rejected")
            );
            assert_eq!(
                evidence.backend_results()[1].status(),
                BackendRunStatus::Proved
            );
            assert_eq!(evidence.candidates().len(), 1);
            assert_eq!(evidence.candidates()[0].source_run_id().as_str(), "b");
        }
        // Rebind the genuine formula problem to a different VC; the original
        // handoff is now foreign even though the solver still finds refutation.
        let mut foreign = input;
        let problem = &foreign.atp_problem;
        foreign.atp_problem = AtpProblem::try_new(AtpProblemParts {
            vc_id: problem.vc_id(),
            target_binding: AtpTargetBinding::new(
                AtpFingerprint::new(18, vec![99; 32]).unwrap(),
                "foreign-vc",
            )
            .unwrap(),
            logic_profile: problem.logic_profile().clone(),
            expected_result: problem.expected_result(),
            declarations: problem.declarations().to_vec(),
            axioms: problem.axioms().to_vec(),
            conjecture: problem.conjecture().clone(),
            type_context: problem.type_context().clone(),
            properties: problem.properties().to_vec(),
            symbol_map: problem.symbol_map().to_vec(),
            provenance: problem.provenance().to_vec(),
            diagnostics: problem.diagnostics().to_vec(),
        })
        .unwrap();
        let run = &foreign.backend_runs[0];
        foreign.backend_runs = vec![BackendRunInput::new(
            run.run_id().clone(),
            EncodedBackendProblem::encode(&foreign.atp_problem, ConcreteFormat::Tptp).unwrap(),
            run.profile().clone(),
            run.command().clone(),
            run.resource_limits().clone(),
            run.io_mode(),
            BackendCancellationToken::new(),
        )];
        let evidence = execute_vampire_portfolio(foreign, &handoff, Some([1, 2, 0, 2])).unwrap();
        assert_eq!(
            evidence.backend_results()[0].observed_result(),
            Some(BackendObservedResult::Unsat)
        );
        assert_ne!(
            evidence.backend_results()[0].status(),
            BackendRunStatus::Proved
        );
        assert!(evidence.backend_results()[0].candidate_evidence().is_none());
        assert!(evidence.candidates().is_empty());
    }

    #[test]
    fn stopped_plans_launch_nothing_and_independent_cancelled_run_does_not_stop_success() {
        let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (input, handoff) = input(&["a", "b"]);
        for reason in [
            PortfolioStopReason::NoSchedulableProfile,
            PortfolioStopReason::BudgetExhausted,
            PortfolioStopReason::Cancelled,
        ] {
            let mut stopped = input.clone();
            match reason {
                PortfolioStopReason::NoSchedulableProfile => stopped.backend_runs.clear(),
                PortfolioStopReason::BudgetExhausted => {
                    stopped.obligation_budget = PortfolioBudget::with_max_scheduled_runs(0)
                }
                PortfolioStopReason::Cancelled => {
                    stopped.cancellation = {
                        let token = BackendCancellationToken::new();
                        token.cancel();
                        token
                    }
                }
                _ => unreachable!(),
            }
            let evidence = execute_vampire_portfolio(stopped, &handoff, None).unwrap();
            assert_eq!(evidence.stop_summary().reason(), reason);
            assert!(evidence.backend_results().is_empty());
            assert!(evidence.candidates().is_empty());
        }
        let mut input = input;
        let token = BackendCancellationToken::new();
        token.cancel();
        let run = &input.backend_runs[0];
        input.backend_runs[0] = BackendRunInput::new(
            run.run_id().clone(),
            run.encoded_problem().clone(),
            run.profile().clone(),
            run.command().clone(),
            run.resource_limits().clone(),
            run.io_mode(),
            token.clone(),
        );
        let evidence = execute_vampire_portfolio(input, &handoff, Some([1, 2, 0, 2])).unwrap();
        assert_eq!(
            evidence.backend_results()[0].status(),
            BackendRunStatus::Cancelled
        );
        assert_eq!(
            evidence.backend_results()[0].termination(),
            BackendTermination::Cancelled
        );
        assert!(!evidence.backend_results()[0].child_reaped());
        assert!(evidence.backend_results()[0].version_record().is_none());
        assert_eq!(
            evidence.backend_results()[1].status(),
            BackendRunStatus::Proved
        );
        assert_eq!(evidence.candidates().len(), 1);
        assert!(token.is_cancelled());
        assert_eq!(
            evidence.stop_summary().reason(),
            PortfolioStopReason::AllRunsCollected
        );
    }

    #[test]
    fn bounded_genuine_caps_match_sequential_and_measure_supplied_pool() {
        let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (input, handoff) = input(&["c", "a", "b"]);
        let start = std::time::Instant::now();
        let sequential =
            execute_vampire_portfolio(input.clone(), &handoff, Some([1, 2, 0, 2])).unwrap();
        println!("PERF-D05 sequential wall={:?}", start.elapsed());
        for cap in [1, 2, 8] {
            let mut shuffled = input.clone();
            shuffled.backend_runs.reverse();
            let start = std::time::Instant::now();
            let bounded = execute_vampire_portfolio_bounded(
                shuffled,
                &handoff,
                Some([1, 2, 0, 2]),
                std::num::NonZeroUsize::new(cap).unwrap(),
            )
            .unwrap();
            println!("PERF-D05 bounded cap={cap} wall={:?}", start.elapsed());
            assert_eq!(bounded.plan_hash(), sequential.plan_hash());
            assert_eq!(bounded.candidates(), sequential.candidates());
            assert_eq!(bounded.stop_summary(), sequential.stop_summary());
            assert_eq!(bounded.backend_results().len(), 3);
            for (run, expected) in bounded
                .backend_results()
                .iter()
                .zip(sequential.backend_results())
            {
                assert_eq!(run.run_id(), expected.run_id());
                assert_eq!(run.status(), expected.status());
                assert_eq!(run.observed_result(), expected.observed_result());
                assert!(run.child_reaped());
                crate::translator::assert_kernel_accepts_instance_candidate(
                    run.candidate_evidence().unwrap(),
                    &handoff,
                );
                println!(
                    "PERF-D05 cap={cap} run={} runner_elapsed={:?} status={:?} independent_kernel=accepted",
                    run.run_id().as_str(),
                    run.elapsed(),
                    run.status()
                );
            }
        }
        for run in sequential.backend_results() {
            crate::translator::assert_kernel_accepts_instance_candidate(
                run.candidate_evidence().unwrap(),
                &handoff,
            );
        }
        let (_, ranked) = input.atp_problem.rank_axioms().unwrap();
        let ids = ranked
            .iter()
            .map(|formula| formula.id())
            .collect::<Vec<_>>();
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let (_, ranked) = std::hint::black_box(&input.atp_problem)
                .rank_axioms()
                .unwrap();
            assert_eq!(
                ranked
                    .iter()
                    .map(|formula| formula.id())
                    .collect::<Vec<_>>(),
                ids
            );
        }
        println!(
            "PERF-D05 supplied_pool={} ranking_scans=1000 wall={:?}; probe/startup/search/extraction splits unavailable",
            input.atp_problem.axioms().len(),
            start.elapsed()
        );
    }

    #[test]
    fn bounded_stopped_plans_and_total_run_budget_minimum() {
        let (input, handoff) = input(&["b", "a"]);
        let cap = std::num::NonZeroUsize::new(2).unwrap();
        for reason in [
            PortfolioStopReason::NoSchedulableProfile,
            PortfolioStopReason::BudgetExhausted,
            PortfolioStopReason::Cancelled,
        ] {
            let mut stopped = input.clone();
            match reason {
                PortfolioStopReason::NoSchedulableProfile => stopped.backend_runs.clear(),
                PortfolioStopReason::BudgetExhausted => {
                    stopped.scheduler_budget = PortfolioBudget::with_max_scheduled_runs(0);
                }
                PortfolioStopReason::Cancelled => {
                    stopped.cancellation = BackendCancellationToken::new();
                    stopped.cancellation.cancel();
                }
                _ => unreachable!(),
            }
            let evidence = execute_vampire_portfolio_bounded(stopped, &handoff, None, cap).unwrap();
            assert_eq!(evidence.stop_summary().reason(), reason);
            assert!(evidence.backend_results().is_empty());
        }
        for (obligation, scheduler) in [(0, 2), (1, 2), (2, 1)] {
            let mut limited = input.clone();
            limited.obligation_budget = PortfolioBudget::with_max_scheduled_runs(obligation);
            limited.scheduler_budget = PortfolioBudget::with_max_scheduled_runs(scheduler);
            let plan = plan_portfolio(limited.clone()).unwrap();
            assert!(plan.scheduled_runs().is_empty());
            let evidence = execute_vampire_portfolio_bounded(limited, &handoff, None, cap).unwrap();
            assert_eq!(
                evidence.stop_summary().reason(),
                PortfolioStopReason::BudgetExhausted
            );
            assert!(evidence.backend_results().is_empty());
        }
    }

    #[test]
    fn bounded_guard_resource_finder_failures_continue_to_valid_work() {
        let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (input, handoff) = input(&["a", "b"]);
        let cap = std::num::NonZeroUsize::new(2).unwrap();
        for resources in [false, true] {
            let mut refused = input.clone();
            let run = &refused.backend_runs[0];
            refused.backend_runs[0] = BackendRunInput::new(
                run.run_id().clone(),
                run.encoded_problem().clone(),
                run.profile().clone(),
                if resources {
                    run.command().clone()
                } else {
                    BackendCommand::new("/bin/false", vec![]).unwrap()
                },
                if resources {
                    run.resource_limits()
                        .clone()
                        .with_unsupported_platform_limit(
                            "perf-d05-required",
                            BackendLimitRequirement::Required,
                        )
                        .unwrap()
                } else {
                    run.resource_limits().clone()
                },
                run.io_mode(),
                BackendCancellationToken::new(),
            );
            let start = std::time::Instant::now();
            let sequential =
                execute_vampire_portfolio(refused.clone(), &handoff, Some([1, 2, 0, 2])).unwrap();
            println!(
                "PERF-D05 mixed sequential required_resources={resources} wall={:?} results={:?}",
                start.elapsed(),
                sequential
                    .backend_results()
                    .iter()
                    .map(|run| (run.run_id().as_str(), run.status(), run.elapsed()))
                    .collect::<Vec<_>>()
            );
            let start = std::time::Instant::now();
            let evidence =
                execute_vampire_portfolio_bounded(refused, &handoff, Some([1, 2, 0, 2]), cap)
                    .unwrap();
            let bounded_wall = start.elapsed();
            assert_eq!(evidence.plan_hash(), sequential.plan_hash());
            assert_eq!(evidence.candidates(), sequential.candidates());
            assert_eq!(
                evidence
                    .backend_results()
                    .iter()
                    .map(|run| run.status())
                    .collect::<Vec<_>>(),
                sequential
                    .backend_results()
                    .iter()
                    .map(|run| run.status())
                    .collect::<Vec<_>>(),
            );
            crate::translator::assert_kernel_accepts_instance_candidate(
                sequential.backend_results()[1]
                    .candidate_evidence()
                    .unwrap(),
                &handoff,
            );
            let first = &evidence.backend_results()[0];
            assert!(first.candidate_evidence().is_none());
            assert!(!first.child_reaped());
            assert_eq!(
                evidence.backend_results()[1].status(),
                BackendRunStatus::Proved
            );
            assert_eq!(evidence.candidates().len(), 1);
            crate::translator::assert_kernel_accepts_instance_candidate(
                evidence.backend_results()[1].candidate_evidence().unwrap(),
                &handoff,
            );
            println!(
                "PERF-D05 mixed refusal required_resources={resources} wall={:?} results={:?}",
                bounded_wall,
                evidence
                    .backend_results()
                    .iter()
                    .map(|run| (run.run_id().as_str(), run.status(), run.elapsed()))
                    .collect::<Vec<_>>()
            );
        }
        let zero =
            execute_vampire_portfolio_bounded(input.clone(), &handoff, Some([0; 4]), cap).unwrap();
        assert!(zero.candidates().is_empty());
        for run in zero.backend_results() {
            assert_eq!(run.observed_result(), Some(BackendObservedResult::Unsat));
            assert!(run.candidate_evidence().is_none());
            assert!(run.child_reaped());
        }
        let mut cancelled = input;
        let token = BackendCancellationToken::new();
        token.cancel();
        let run = &cancelled.backend_runs[0];
        cancelled.backend_runs[0] = BackendRunInput::new(
            run.run_id().clone(),
            run.encoded_problem().clone(),
            run.profile().clone(),
            run.command().clone(),
            run.resource_limits().clone(),
            run.io_mode(),
            token.clone(),
        );
        let evidence =
            execute_vampire_portfolio_bounded(cancelled, &handoff, Some([1, 2, 0, 2]), cap)
                .unwrap();
        assert_eq!(
            evidence.backend_results()[0].status(),
            BackendRunStatus::Cancelled
        );
        assert_eq!(
            evidence.backend_results()[1].status(),
            BackendRunStatus::Proved
        );
        assert_eq!(evidence.candidates().len(), 1);
        assert!(token.is_cancelled());
        assert_eq!(
            evidence.stop_summary().reason(),
            PortfolioStopReason::AllRunsCollected
        );
    }
}

#[cfg(unix)]
#[test]
fn bounded_workers_overlap_refill_and_collect_after_local_error() {
    let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    use std::sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    };
    let mut fixture = Fixture::new();
    let runs = ["c", "b", "a"].map(|id| {
        process_run(
            &mut fixture,
            id,
            BackendCommand::new(
                if id == "b" {
                    "/nonexistent/perf-d05-local-error"
                } else {
                    "/bin/false"
                },
                vec![],
            )
            .unwrap(),
            Duration::from_secs(2),
            &BackendCancellationToken::new(),
        )
    });
    let plan = plan_portfolio(fixture.input(runs.to_vec())).unwrap();
    let active = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            execute_plan(plan, std::num::NonZeroUsize::new(2).unwrap(), |run, _| {
                let count = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(count, Ordering::SeqCst);
                started_tx.send(run.run_id().as_str().to_owned()).unwrap();
                if run.run_id().as_str() == "a" {
                    release_rx
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_secs(5))
                        .unwrap();
                }
                let result = crate::backend::run_backend(run.clone());
                active.fetch_sub(1, Ordering::SeqCst);
                result
            })
            .unwrap()
        });
        let starts = (0..3)
            .map(|_| started_rx.recv_timeout(Duration::from_secs(3)))
            .collect::<Vec<_>>();
        release_tx.send(()).unwrap();
        let evidence = worker.join().unwrap();
        let starts = starts.into_iter().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(
            BTreeSet::from_iter(starts),
            BTreeSet::from(["a".into(), "b".into(), "c".into()])
        );
        assert_eq!(peak.load(Ordering::SeqCst), 2);
        assert_eq!(active.load(Ordering::SeqCst), 0);
        assert_eq!(
            evidence
                .backend_results()
                .iter()
                .map(|run| run.run_id().as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(
            evidence.backend_results()[1].status(),
            BackendRunStatus::Error
        );
        assert!(evidence.backend_results()[0].child_reaped());
        assert!(evidence.backend_results()[2].child_reaped());
        assert!(evidence.candidates().is_empty());
        assert_eq!(
            evidence.stop_summary().reason(),
            PortfolioStopReason::AllRunsCollected
        );
    });
}

#[cfg(unix)]
#[test]
fn bounded_cancellation_reaps_active_children_and_preserves_original_tokens() {
    let _guard = crate::backend::PRIVATE_TEMP_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for shared in [false, true] {
        let mut fixture = Fixture::new();
        let portfolio_token = BackendCancellationToken::new();
        let run_token = if shared {
            portfolio_token.clone()
        } else {
            BackendCancellationToken::new()
        };
        let markers = ["a", "b"].map(|id| {
            std::env::temp_dir().join(format!(
                "atp-bounded-cancel-{}-{shared}-{id}",
                std::process::id()
            ))
        });
        for marker in &markers {
            let _ = std::fs::remove_file(marker);
        }
        let runs = ["a", "b", "c"].map(|id| {
            let marker = if id == "a" { &markers[0] } else { &markers[1] };
            process_run(
                &mut fixture,
                id,
                BackendCommand::new(
                    "/bin/sh",
                    vec![
                        "-c".into(),
                        "printf ready > \"$1\"; while :; do :; done".into(),
                        "--".into(),
                        marker.to_string_lossy().into_owned(),
                    ],
                )
                .unwrap(),
                Duration::from_secs(5),
                &run_token,
            )
        });
        let plan =
            plan_portfolio(fixture.input_with_cancellation(runs.to_vec(), portfolio_token.clone()))
                .unwrap();
        let starts = std::sync::atomic::AtomicUsize::new(0);
        let evidence = std::thread::scope(|scope| {
            let worker = scope.spawn(|| {
                execute_plan(
                    plan,
                    std::num::NonZeroUsize::new(2).unwrap(),
                    |run, token| {
                        starts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        crate::backend::run_backend(run.clone().with_portfolio_cancellation(token))
                    },
                )
                .unwrap()
            });
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            while !markers
                .iter()
                .all(|marker| std::fs::read(marker).is_ok_and(|bytes| bytes == b"ready"))
                && std::time::Instant::now() < deadline
            {
                std::thread::sleep(Duration::from_millis(1));
            }
            let ready = markers.iter().all(|marker| marker.exists());
            portfolio_token.cancel();
            let evidence = worker.join().unwrap();
            assert!(ready, "both active children must start before cancellation");
            evidence
        });
        assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert_eq!(evidence.backend_results().len(), 2);
        for run in evidence.backend_results() {
            assert_eq!(run.status(), BackendRunStatus::Cancelled);
            assert!(run.child_reaped());
        }
        assert!(evidence.candidates().is_empty());
        assert_eq!(
            evidence.stop_summary().reason(),
            PortfolioStopReason::Cancelled
        );
        assert_eq!(run_token.is_cancelled(), shared);
        for marker in markers {
            std::fs::remove_file(marker).unwrap();
        }
    }
}
