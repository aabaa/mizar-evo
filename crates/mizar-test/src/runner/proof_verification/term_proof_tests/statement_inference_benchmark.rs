use super::*;
use mizar_kernel::checker::KernelCheckStatus;
use mizar_proof::policy::VerifierPolicy;
use mizar_vc::vc_ir::{GenerationSchemaVersion, VcSchemaVersion};
use serde_json::{Value, json};
use sha2::Digest as _;
use std::time::{Duration, Instant};

fn row(text: &str, case: &str, variant: &str, route: &str, iteration: usize) -> Value {
    json!({
        "case": case, "variant": variant, "iteration": iteration, "route": route,
        "outcome": "unsupported", "candidate_count": 0, "accepted_count": 0,
        "vc_ids": [], "selected_vc_ids": [], "anchors": [], "context_identity": [],
        "target_identity": [], "allowed_premises": [], "finder_limits": null,
        "source_sha256": sha2::Sha256::digest(text.as_bytes()).iter()
            .map(|byte| format!("{byte:02x}")).collect::<String>(),
        "policy": format!("{:?}", VerifierPolicy::default()),
        "phase_ns": {}, "total_ns": 0,
    })
}

fn theorem(text: &str, case: &str, variant: &str, route: &str, iteration: usize) -> Value {
    use super::super::super::tests::source_registration_owner_inputs as inputs;
    use mizar_atp::{backend::*, instance_finder::find_instance_evidence, problem::*};
    use mizar_core::elaborator::lower_source_theorem_skeletons as lower;
    use mizar_proof::status::check_source_theorem_candidate;
    use mizar_vc::{
        discharge::{ComputationLimit, DischargeInput, DischargePolicy, try_discharge},
        generator::generate_source_theorem_vcs,
        kernel_evidence_handoff::build_source_theorem_discharge_kernel_handoff,
        vc_ir::PolicyKey,
    };
    let start = Instant::now();
    let mut row = row(text, case, variant, route, iteration);
    let (frontend, source, collected) = inputs(text, "owner-test", "owners", 0);
    assert!(frontend.diagnostics.is_empty());
    assert!(collected.diagnostics().is_empty());
    if case == "native_theorem_distinct_equality" {
        row["phase_ns"]["source_preparation_inclusive"] = json!(start.elapsed().as_nanos());
        use mizar_checker::type_checker::TermFormulaChecker;
        use mizar_resolve::names::{SourceVariableScopeInput, SourceVariableScopeResolver};
        let phase = Instant::now();
        let scope =
            SourceVariableScopeResolver::resolve_proof_occurrences(SourceVariableScopeInput::new(
                frontend.ast.as_ref().unwrap(),
                source.module(),
                collected.env(),
            ))
            .unwrap();
        let (_, inference, _) =
            TermFormulaChecker::check_source_theorem_equalities(&source, collected.env(), &scope)
                .unwrap();
        assert!(inference.formulas().iter().any(|(_, formula)| {
            let references = formula
                .terms
                .iter()
                .map(|site| {
                    inference
                        .terms()
                        .iter()
                        .find(|(_, term)| &term.site == site)
                        .unwrap()
                        .1
                        .reference
                        .clone()
                })
                .collect::<Vec<_>>();
            references[0] != references[1]
        }));
        row["phase_ns"]["typed_preparation"] = json!(phase.elapsed().as_nanos());
        row["typed_equality_outcome"] = json!("checked_unproved");
        let phase = Instant::now();
        let diagnostic = with_source_theorem_check(
            frontend.ast.as_ref().unwrap(),
            &source,
            collected.env(),
            |_| Ok(()),
        )
        .unwrap_err();
        row["phase_ns"]["source_check_inclusive"] = json!(phase.elapsed().as_nanos());
        assert_eq!(diagnostic, "theorems.source.invalid");
        row["diagnostic"] = json!(diagnostic);
        row["diagnostic_phase"] = json!("source_check");
        row["outcome"] = json!("unsupported_theorem_skeleton");
        row["total_ns"] = json!(start.elapsed().as_nanos());
        return row;
    }
    let setup = with_source_theorem_check(
        frontend.ast.as_ref().unwrap(),
        &source,
        collected.env(),
        |check| {
            row["phase_ns"]["source_preparation_inclusive"] = json!(start.elapsed().as_nanos());
            let phase = Instant::now();
            let core = lower(check, None);
            row["phase_ns"]["lower"] = json!(phase.elapsed().as_nanos());
            let core = core?;
            let generation = GenerationSchemaVersion::new("source-theorem-local-v1");
            let schema = VcSchemaVersion::new("vc-v1");
            let phase = Instant::now();
            let vcs = generate_source_theorem_vcs(&core, snapshot_id(777), &generation, &schema)?;
            row["phase_ns"]["vc_generation"] = json!(phase.elapsed().as_nanos());
            row["vc_ids"] = json!(
                vcs.vcs()
                    .iter()
                    .map(|vc| format!("{:?}", vc.id))
                    .collect::<Vec<_>>()
            );
            row["anchors"] = json!(
                vcs.vcs()
                    .iter()
                    .map(|vc| format!("{:?}", vc.anchor))
                    .collect::<Vec<_>>()
            );
            row["allowed_premises"] = json!(
                vcs.vcs()
                    .iter()
                    .map(|vc| format!("{:?}", vc.premises))
                    .collect::<Vec<_>>()
            );
            row["seed_accounting"] = json!(format!("{:?}", vcs.seed_accounting()));
            let [vc] = vcs.vcs() else {
                panic!("one selected genuine theorem VC")
            };
            row["selected_vc_ids"] = json!([format!("{:?}", vc.id)]);
            let mut policy = VerifierPolicy::default();
            if variant == "policy_rejected" {
                policy = policy.with_kernel_evidence_formats([]);
            }
            row["policy"] = json!(format!("{policy:?}"));
            let discharge_policy = DischargePolicy {
                computation_limit: ComputationLimit {
                    policy: PolicyKey::new("explicit"),
                    max_steps: 64,
                },
            };
            row["discharge_policy"] = json!(format!("{discharge_policy:?}"));
            let phase = Instant::now();
            let discharge = try_discharge(DischargeInput {
                vc_set: &vcs,
                policy: &discharge_policy,
            })
            .map_err(|e| e.to_string())?;
            row["phase_ns"]["discharge"] = json!(phase.elapsed().as_nanos());
            let phase = Instant::now();
            let handoff = build_source_theorem_discharge_kernel_handoff(
                &core,
                &vcs,
                vc.id,
                &discharge,
                &discharge_policy,
            )?;
            row["phase_ns"]["discharge_handoff"] = json!(phase.elapsed().as_nanos());
            row["context_identity"] = json!([format!("{:?}", handoff.context_identity_hash())]);
            row["target_identity"] =
                json!([format!("{:?}", handoff.canonical_evidence().target_vc())]);
            let envelope = handoff.canonical_evidence();
            row["formula_identity"] = json!(
                envelope
                    .formula_evidence()
                    .iter()
                    .map(|entry| format!("{:?}", entry.formula_fingerprint()))
                    .chain(std::iter::once(format!(
                        "{:?}",
                        envelope.final_goal().formula_fingerprint
                    )))
                    .collect::<Vec<_>>()
            );
            let profile = LogicProfile::try_new(
                "source-finder",
                LogicFragment::Fof,
                EqualitySupport::Supported,
                QuantifierPolicy::FirstOrder,
                SoftTypeStrategy::ScopedGuardPredicates,
                NativePropertySupport::Supported,
                [ConcreteFormat::Tptp].into_iter().collect(),
            )
            .map_err(|e| e.to_string())?;
            let phase = Instant::now();
            let problem = mizar_atp::translator::translate_source_theorem_sequent(
                &core,
                &vcs,
                vc.id,
                &discharge,
                &discharge_policy,
                profile.clone(),
            )?;
            row["phase_ns"]["translation"] = json!(phase.elapsed().as_nanos());
            let phase = Instant::now();
            let encoded = EncodedBackendProblem::encode(&problem, ConcreteFormat::Tptp)?;
            row["phase_ns"]["encoding"] = json!(phase.elapsed().as_nanos());
            row["encoded_problem_hash"] = json!(format!("{:?}", encoded.input_hash()));
            let limits = match route {
                "finder_absent" | "direct" => None,
                "finder_exhausted" | "vampire_exhausted" => Some([0, 0, 0, 0]),
                _ => Some([1, 0, 1, 2]),
            };
            row["finder_limits"] = json!(limits);
            let phase = Instant::now();
            let candidate = if route == "direct" {
                None
            } else if route.starts_with("vampire") {
                let executable =
                    std::path::PathBuf::from(std::env::var_os("MIZAR_PERF_A08_VAMPIRE").unwrap());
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
                .unwrap();
                let backend_profile = BackendProfile::new(
                    BackendProfileId::new("perf-a08").unwrap(),
                    BackendKind::new("vampire").unwrap(),
                    ConcreteFormat::Tptp,
                )
                .with_version_probe(
                    BackendVersionProbe::new(
                        &executable,
                        vec!["--version".into()],
                        Duration::from_secs(2),
                    )
                    .unwrap(),
                );
                let input = BackendRunInput::new(
                    BackendRunId::new("perf-a08").unwrap(),
                    encoded.clone(),
                    backend_profile,
                    command,
                    BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(2)),
                    BackendIoMode::PrivateProblemFile,
                    Default::default(),
                );
                let result = run_vampire_backend(input, &problem, &handoff, limits);
                row["phase_ns"]["backend_adapter_inclusive"] = json!(phase.elapsed().as_nanos());
                row["backend_status"] = json!(format!("{:?}", result.status()));
                row["backend_observed_result"] = json!(format!("{:?}", result.observed_result()));
                row["backend_termination"] = json!(format!("{:?}", result.termination()));
                row["backend_limits"] = json!({"wall_timeout_ms": 2000, "probe_timeout_ms": 2000, "cpu_budget": "unavailable_existing_adapter"});
                row["backend_diagnostics"] = json!(format!("{:?}", result.diagnostics()));
                if result.candidate_evidence().is_none() {
                    row["outcome"] = json!(if route == "vampire_exhausted"
                        && result.observed_result() == Some(BackendObservedResult::Unsat)
                    {
                        "resource_exhausted".to_owned()
                    } else {
                        format!("backend_{:?}", result.status())
                    });
                }
                result.candidate_evidence().cloned()
            } else {
                let candidate = find_instance_evidence(&problem, &encoded, &handoff, limits, None)?;
                row["phase_ns"]["search_inclusive"] = json!(phase.elapsed().as_nanos());
                if candidate.is_none() {
                    row["outcome"] = json!(if limits.is_none() {
                        "open"
                    } else {
                        "resource_exhausted"
                    });
                }
                candidate
            };
            assert_eq!(
                candidate.is_some(),
                matches!(route, "finder_sufficient" | "vampire")
                    && (route != "vampire" || row["backend_status"] == "Proved")
            );
            if candidate.is_some() || route == "direct" {
                let phase = Instant::now();
                let checked = check_source_theorem_candidate(
                    &source,
                    check,
                    collected.env(),
                    snapshot_id(777),
                    vc.id,
                    (&generation, &schema, profile, ConcreteFormat::Tptp),
                    (&discharge_policy, &policy),
                );
                row["phase_ns"]["independent_check_inclusive"] = json!(phase.elapsed().as_nanos());
                if variant == "policy_rejected" {
                    assert_eq!(
                        checked.unwrap_err(),
                        "theorem.candidate.proof.kernel_policy_rejected"
                    );
                    row["candidate_count"] = json!(1);
                    row["outcome"] = json!("rejected");
                    return Ok(());
                }
                let (
                    checked_core,
                    checked_vcs,
                    checked_discharge,
                    checked_encoded,
                    checked_candidate,
                    result,
                    _,
                ) = checked?;
                // This recheck regenerates source inputs; exact bytes bind its Kernel acceptance to the finder payload.
                assert_eq!(
                    (
                        &checked_core,
                        &checked_vcs,
                        &checked_discharge,
                        &checked_encoded
                    ),
                    (&core, &vcs, &discharge, &encoded)
                );
                if let Some(candidate) = candidate {
                    assert_eq!(checked_candidate.payload(), candidate.payload());
                    assert_eq!(candidate.target_binding(), encoded.target_binding());
                    assert_eq!(candidate.encoded_problem_hash(), encoded.input_hash());
                }
                assert_eq!(result.status(), KernelCheckStatus::Accepted);
                row["candidate_count"] = json!(1);
                row["accepted_count"] = json!(1);
                row["outcome"] = json!("accepted");
            }
            Ok(())
        },
    );
    if route == "prepare_unsupported" {
        if row["phase_ns"]["source_preparation_inclusive"].is_null() {
            row["phase_ns"]["source_preparation_inclusive"] = json!(start.elapsed().as_nanos());
            row["diagnostic_phase"] = json!("source_preparation");
        } else {
            row["diagnostic_phase"] = json!("lower");
        }
        let diagnostic = setup.unwrap_err();
        assert_eq!(diagnostic, "theorems.core.status_unsupported");
        row["diagnostic"] = json!(diagnostic);
        assert_eq!(row["accepted_count"], 0);
    } else {
        setup.unwrap();
    }
    row["total_ns"] = json!(start.elapsed().as_nanos());
    row
}

fn algorithm(
    config: &crate::harness::DiscoveryConfig,
    case: &crate::harness::TestCase,
    text: &str,
    route: &str,
    iteration: usize,
) -> Value {
    use super::super::super::{
        formula_statement::step5c8_test_frontend as frontend, source_registration_inputs as inputs,
    };
    use mizar_checker::type_checker::check_source_algorithm_types;
    use mizar_core::elaborator::lower_source_algorithms;
    use mizar_kernel::clause::VariableId;
    use mizar_proof::status::{
        check_source_algorithm_state_transitivity as explicit,
        try_check_source_algorithm_state_transitivity as search,
    };
    use mizar_vc::{
        generator::generate_source_algorithm_postconditions,
        kernel_evidence_handoff::build_source_algorithm_state_kernel_handoff, vc_ir::SeedVcMapping,
    };
    let start = Instant::now();
    let mut row = row(
        text,
        "native_algorithm_state",
        "assert_removed",
        route,
        iteration,
    );
    let (source, nodes, symbols) = inputs(&config.workspace_root, case, frontend(text)).unwrap();
    row["phase_ns"]["source_preparation_inclusive"] = json!(start.elapsed().as_nanos());
    let phase = Instant::now();
    let check = check_source_algorithm_types(&source, &nodes, &symbols).unwrap();
    row["phase_ns"]["source_check"] = json!(phase.elapsed().as_nanos());
    let phase = Instant::now();
    let core = lower_source_algorithms(&check).unwrap();
    row["phase_ns"]["lower"] = json!(phase.elapsed().as_nanos());
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-state-v1");
    let phase = Instant::now();
    let vcs = generate_source_algorithm_postconditions(
        &core,
        snapshot_id(777),
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-state-v1"),
    )
    .unwrap();
    row["phase_ns"]["vc_generation"] = json!(phase.elapsed().as_nanos());
    row["vc_ids"] = json!(
        vcs.vcs()
            .iter()
            .map(|vc| format!("{:?}", vc.id))
            .collect::<Vec<_>>()
    );
    row["anchors"] = json!(
        vcs.vcs()
            .iter()
            .map(|vc| format!("{:?}", vc.anchor))
            .collect::<Vec<_>>()
    );
    row["allowed_premises"] = json!(
        vcs.vcs()
            .iter()
            .map(|vc| format!("{:?}", vc.premises))
            .collect::<Vec<_>>()
    );
    row["seed_accounting"] = json!(format!("{:?}", vcs.seed_accounting()));
    let [termination, contract] = vcs.seed_accounting() else {
        panic!("state and termination seeds")
    };
    assert!(matches!(
        termination.mapping,
        SeedVcMapping::NoConcreteVc { .. }
    ));
    let [vc] = vcs.vcs() else {
        panic!("one genuine state VC")
    };
    assert!(matches!(contract.mapping, SeedVcMapping::One { vc: id } if id == vc.id));
    if route == "deferred_termination" {
        row["outcome"] = json!("unsupported_deferred");
    } else {
        row["selected_vc_ids"] = json!([format!("{:?}", vc.id)]);
        let phase = Instant::now();
        let handoff =
            build_source_algorithm_state_kernel_handoff(&core, &vcs, vc.id, &generation).unwrap();
        row["phase_ns"]["handoff"] = json!(phase.elapsed().as_nanos());
        row["context_identity"] = json!([format!("{:?}", handoff.context_identity_hash())]);
        row["target_identity"] = json!([format!("{:?}", handoff.canonical_evidence().target_vc())]);
        let limits = match route {
            "search_absent" => None,
            "search_exhausted" => Some([0, 0, 2, 0]),
            _ => Some([0, 0, 3, 0]),
        };
        let policy = VerifierPolicy::default().with_instance_search_limits(limits);
        row["finder_limits"] = json!(limits);
        row["policy"] = json!(format!("{policy:?}"));
        let phase = Instant::now();
        let candidate = if route == "direct" {
            Some(
                explicit(
                    &source,
                    &nodes,
                    &symbols,
                    snapshot_id(777),
                    vc.id,
                    VariableId(2),
                    &policy,
                )
                .unwrap(),
            )
        } else {
            search(&source, &nodes, &symbols, snapshot_id(777), vc.id, &policy).unwrap()
        };
        row["phase_ns"][if route == "direct" {
            "independent_check_inclusive"
        } else {
            "search_and_check_inclusive"
        }] = json!(phase.elapsed().as_nanos());
        assert_eq!(
            candidate.is_some(),
            matches!(route, "direct" | "search_sufficient")
        );
        if let Some(candidate) = candidate {
            assert_eq!(candidate.0.status(), KernelCheckStatus::Accepted);
            if route != "direct" {
                let phase = Instant::now();
                assert_eq!(
                    explicit(
                        &source,
                        &nodes,
                        &symbols,
                        snapshot_id(777),
                        vc.id,
                        VariableId(2),
                        &policy
                    )
                    .unwrap(),
                    candidate
                );
                row["phase_ns"]["independent_check_inclusive"] = json!(phase.elapsed().as_nanos());
            }
            row["candidate_count"] = json!(1);
            row["accepted_count"] = json!(1);
            row["outcome"] = json!("accepted");
        } else {
            row["outcome"] = json!(if limits.is_none() {
                "open"
            } else {
                "resource_exhausted"
            });
        }
    }
    row["total_ns"] = json!(start.elapsed().as_nanos());
    row
}

#[test]
fn statement_inference_benchmark() {
    let iterations = std::env::var("MIZAR_PERF_A08_ITERATIONS")
        .map(|value| value.parse::<usize>().expect("positive iteration count"))
        .unwrap_or(1);
    assert!(iterations > 0, "positive iteration count");
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let config = config();
    let plan = crate::harness::build_test_plan(&config).unwrap();
    let case = plan
        .cases
        .iter()
        .find(|case| case.id.0 == "pass_proof_verification_algorithm_var_const_assert_001")
        .unwrap();
    let original = fs::read_to_string(&case.source_path).unwrap();
    assert_eq!(original.matches("    assert x = a;\n").count(), 1);
    let algorithm_text = original.replacen("    assert x = a;\n", "", 1);
    let mut baseline = std::collections::BTreeMap::new();
    let mut bindings = std::collections::BTreeMap::new();
    for iteration in 0..iterations {
        for (variant, text) in [
            ("base", text.to_owned()),
            ("fresh_repeat", text.to_owned()),
            ("comment_edit", format!(":: benchmark comment\n{text}")),
        ] {
            for route in [
                "direct",
                "finder_sufficient",
                "finder_absent",
                "finder_exhausted",
                "vampire",
                "vampire_exhausted",
            ] {
                if route.starts_with("vampire")
                    && (variant != "base" || std::env::var_os("MIZAR_PERF_A08_VAMPIRE").is_none())
                {
                    continue;
                }
                let row = theorem(
                    &text,
                    "native_theorem_reflexivity",
                    variant,
                    route,
                    iteration,
                );
                let semantic = json!([
                    row["outcome"],
                    row["candidate_count"],
                    row["accepted_count"],
                    row["formula_identity"],
                    row["allowed_premises"]
                ]);
                let binding = json!([row["context_identity"], row["target_identity"]]);
                let binding_variant = if variant == "fresh_repeat" {
                    "base"
                } else {
                    variant
                };
                if let Some(prior) = bindings.get(binding_variant) {
                    assert_eq!(&binding, prior);
                } else {
                    bindings.insert(binding_variant, binding);
                }
                if !route.starts_with("vampire") {
                    if let Some(prior) = baseline.get(route) {
                        assert_eq!(&semantic, prior);
                    } else {
                        baseline.insert(route, semantic);
                    }
                }
                println!("PERF_A08_ROW:{row}");
            }
        }
        for row in [
            theorem(
                text,
                "native_theorem_reflexivity",
                "policy_rejected",
                "direct",
                iteration,
            ),
            theorem(
                "theorem Different: for A, B being set holds A = B proof let L, R be set; thus L = R; end;",
                "native_theorem_distinct_equality",
                "base",
                "prepare_unsupported",
                iteration,
            ),
            theorem(
                "open theorem T: for X being set holds X = X;",
                "native_theorem_unsupported",
                "open_declaration",
                "prepare_unsupported",
                iteration,
            ),
        ] {
            println!("PERF_A08_ROW:{row}");
        }
        for route in [
            "direct",
            "search_sufficient",
            "search_absent",
            "search_exhausted",
            "deferred_termination",
        ] {
            println!(
                "PERF_A08_ROW:{}",
                algorithm(&config, case, &algorithm_text, route, iteration)
            );
        }
    }
}
