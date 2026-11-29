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
    theorem_with_e(text, case, variant, route, iteration, None)
}

fn theorem_with_e(
    text: &str,
    case: &str,
    variant: &str,
    route: &str,
    iteration: usize,
    mut e: Option<&mut EReadiness>,
) -> Value {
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
                "finder_exhausted" | "vampire_exhausted" | "e_resident_exhausted" => {
                    Some([0, 0, 0, 0])
                }
                _ => Some([1, 0, 1, 2]),
            };
            row["finder_limits"] = json!(limits);
            let phase = Instant::now();
            let candidate = if route == "direct" {
                None
            } else if let Some(e) = e.as_mut() {
                let candidate = if e.prove(&encoded, route, &mut row) {
                    find_instance_evidence(&problem, &encoded, &handoff, limits, None)?
                } else {
                    None
                };
                if candidate.is_none() && row["backend_status"] == "Proved" {
                    row["backend_status"] = json!("ResourceExhausted");
                    row["outcome"] = json!("resource_exhausted");
                }
                row["phase_ns"]["e_and_search_inclusive"] = json!(phase.elapsed().as_nanos());
                candidate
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
            if e.as_ref().is_some_and(|e| e.cancelled()) {
                row["outcome"] = json!("cancelled");
                e.as_mut().unwrap().reset();
                return Ok(());
            }
            assert_eq!(
                candidate.is_some(),
                matches!(
                    route,
                    "finder_sufficient"
                        | "vampire"
                        | "e_isolated"
                        | "e_server_fresh"
                        | "e_resident"
                ) && (!route.starts_with('e') && route != "vampire"
                    || row["backend_status"] == "Proved")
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
                if e.as_ref().is_some_and(|e| e.cancelled()) {
                    row["outcome"] = json!("cancelled");
                    e.as_mut().unwrap().reset();
                    return Ok(());
                }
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

// This private fixture exercises E's retained parsed axiom sets. Each RUN still
// forks an isolated search; it does not retain a saturation state.
struct EReadiness {
    prover: std::path::PathBuf,
    server: std::path::PathBuf,
    child: Option<std::process::Child>,
    connection: Option<std::net::TcpStream>,
    staged_input: Vec<u8>,
    context_key: String,
    generation: usize,
    deadline: Duration,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Drop for EReadiness {
    fn drop(&mut self) {
        self.reset();
    }
}

impl EReadiness {
    fn reset(&mut self) {
        self.connection = None;
        self.staged_input.clear();
        self.context_key.clear();
        if let Some(mut child) = self.child.take() {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.wait();
        }
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn frame(&mut self, text: &str) -> std::io::Result<()> {
        use std::io::Write;
        let connection = self.connection.as_mut().unwrap();
        connection.write_all(&(u32::try_from(text.len()).unwrap() + 4).to_be_bytes())?;
        connection.write_all(text.as_bytes())
    }

    fn response(&mut self, terminal: &str) -> std::io::Result<String> {
        let deadline = Instant::now() + self.deadline;
        let mut response = Vec::new();
        loop {
            let connection = self.connection.as_mut().unwrap();
            let mut header = [0; 4];
            Self::read(connection, &mut header, deadline, &self.cancel)?;
            let length = u32::from_be_bytes(header) as usize;
            if !(4..=1_048_576).contains(&length) || response.len() + length > 1_048_576 {
                return Err(std::io::Error::other("E response size limit"));
            }
            let mut frame = vec![0; length - 4];
            Self::read(connection, &mut frame, deadline, &self.cancel)?;
            let finished = frame == terminal.as_bytes();
            response.extend(frame);
            if finished {
                return String::from_utf8(response).map_err(std::io::Error::other);
            }
            if response.windows(7).any(|bytes| bytes == b" Err : ") {
                return Err(std::io::Error::other("E protocol error"));
            }
        }
    }

    fn read(
        connection: &mut std::net::TcpStream,
        mut bytes: &mut [u8],
        deadline: Instant,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> std::io::Result<()> {
        use std::io::Read;
        while !bytes.is_empty() {
            if cancel.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "caller cancelled",
                ));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "E response deadline",
                ));
            }
            connection.set_read_timeout(Some(remaining.min(Duration::from_millis(25))))?;
            match connection.read(bytes) {
                Ok(0) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "E response closed",
                    ));
                }
                Ok(count) => bytes = &mut bytes[count..],
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::TimedOut
                            | std::io::ErrorKind::WouldBlock
                            | std::io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    #[cfg(not(unix))]
    fn run(&mut self, _: &[u8], _: &str) -> std::io::Result<String> {
        Err(std::io::Error::other(
            "E readiness requires Unix process isolation",
        ))
    }

    #[cfg(unix)]
    fn run(&mut self, input: &[u8], route: &str) -> std::io::Result<String> {
        use std::io::Write;
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};
        let input = std::str::from_utf8(input).map_err(std::io::Error::other)?;
        if route == "e_isolated" {
            let mut child = Command::new("timeout")
                .args(["--kill-after=1", "4", "prlimit", "--as=536870912", "--"])
                .arg(&self.prover)
                .args([
                    "--auto",
                    "--cpu-limit=2",
                    "--memory-limit=256",
                    "--tstp-format",
                    "--proof-object",
                    "-",
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .process_group(0)
                .spawn()?;
            child.stdin.take().unwrap().write_all(input.as_bytes())?;
            let output = child.wait_with_output()?;
            if !output.status.success() {
                return Err(std::io::Error::other(format!(
                    "E isolated failed: {:?}",
                    output.status
                )));
            }
            return String::from_utf8(output.stdout).map_err(std::io::Error::other);
        }
        if self.connection.is_none() {
            self.generation += 1;
            let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
            let port = listener.local_addr()?.port();
            drop(listener);
            self.child = Some(
                Command::new("prlimit")
                    .args(["--as=536870912", "--"])
                    .arg(&self.server)
                    .arg(&self.prover)
                    .args(["-p", &port.to_string(), "-w", "2"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .process_group(0)
                    .spawn()?,
            );
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                match std::net::TcpStream::connect(("127.0.0.1", port)) {
                    Ok(connection) => {
                        connection.set_nodelay(true)?;
                        connection.set_write_timeout(Some(Duration::from_secs(2)))?;
                        self.connection = Some(connection);
                        break;
                    }
                    Err(error) if Instant::now() >= deadline => return Err(error),
                    Err(_) => std::thread::sleep(Duration::from_millis(10)),
                }
            }
            self.frame("ADD context\n")?;
            for line in input.lines().filter(|line| !line.contains(", conjecture,")) {
                self.frame(&format!("{line}\n"))?;
            }
            self.frame("GO\n")?;
            self.response("205 ok : added\n")?;
            self.frame("STAGE context\n")?;
            self.response("201 ok : staged\n")?;
            self.staged_input = input.as_bytes().to_vec();
        }
        if self.staged_input != input.as_bytes() {
            return Err(std::io::Error::other(
                "E context changed; fresh session required",
            ));
        }
        let goals = input
            .lines()
            .filter(|line| line.contains(", conjecture,"))
            .collect::<Vec<_>>();
        if goals.len() != 1 {
            return Err(std::io::Error::other("one E conjecture required"));
        }
        self.frame("RUN target\n")?;
        self.frame(&format!("{}\n", goals[0]))?;
        self.frame("GO\n")?;
        self.response("200 ok : success\n")
    }

    fn unsat(output: &str) -> bool {
        let statuses = output
            .lines()
            .filter_map(|line| {
                line.strip_prefix("# SZS status ")
                    .or_else(|| line.strip_prefix("% SZS status "))
                    .and_then(|line| line.split_whitespace().next())
            })
            .collect::<Vec<_>>();
        matches!(
            statuses.as_slice(),
            ["Theorem" | "Unsatisfiable" | "ContradictoryAxioms"]
        )
    }

    fn prove(
        &mut self,
        encoded: &mizar_atp::backend::EncodedBackendProblem,
        route: &str,
        row: &mut Value,
    ) -> bool {
        let start = Instant::now();
        let key = format!(
            "{:?}|{:?}|{}|{}|{}",
            encoded.metadata_hash(),
            encoded.target_binding(),
            row["policy"],
            row["source_sha256"],
            row["finder_limits"]
        );
        let restart =
            !self.context_key.is_empty() && (route == "e_server_fresh" || self.context_key != key);
        if route == "e_server_fresh" || restart {
            self.reset();
        }
        row["e_context_action"] = json!(if route == "e_isolated" {
            "isolated"
        } else if restart {
            "restarted"
        } else if self.connection.is_some() {
            "reused"
        } else {
            "new"
        });
        row["encoded_metadata_hash"] = json!(format!("{:?}", encoded.metadata_hash()));
        row["encoded_target_binding"] = json!(format!("{:?}", encoded.target_binding()));
        row["encoded_input"] = json!(std::str::from_utf8(encoded.input_text()).unwrap());
        row["e_plan"] = json!(if route == "e_isolated" {
            "cli_auto"
        } else {
            "deduction_server_fixed_portfolio_tcp_nodelay"
        });
        row["backend_limits"] = json!({"inherited_address_space_bytes":536_870_912,"cli_cpu_seconds":2,"cli_memory_mib":256,"server_wall_seconds":2,"server_internal_memory_mib":2048,"server_internal_max_processes":8,"ipc_deadline_ms":self.deadline.as_millis(),"aggregate_memory":"unavailable"});
        if self.cancelled() {
            self.reset();
            row["backend_status"] = json!("Cancelled");
            row["outcome"] = json!("cancelled");
            return false;
        }
        let result = self.run(encoded.input_text(), route);
        row["e_command"] = if route == "e_isolated" {
            json!([
                "timeout",
                "--kill-after=1",
                "4",
                "prlimit",
                "--as=536870912",
                "--",
                self.prover,
                "--auto",
                "--cpu-limit=2",
                "--memory-limit=256",
                "--tstp-format",
                "--proof-object",
                "-"
            ])
        } else {
            json!([
                "prlimit",
                "--as=536870912",
                "--",
                self.server,
                self.prover,
                "-p",
                self.connection
                    .as_ref()
                    .and_then(|connection| connection.peer_addr().ok())
                    .map(|address| address.port().to_string()),
                "-w",
                "2"
            ])
        };
        row["phase_ns"]["e_transport_and_search_inclusive"] = json!(start.elapsed().as_nanos());
        if route != "e_isolated" {
            row["e_session_generation"] = json!(self.generation);
        }
        self.context_key = key;
        let output = match result {
            Ok(output) => output,
            Err(error) => {
                self.reset();
                row["backend_status"] = json!(if self.cancelled() {
                    "Cancelled"
                } else {
                    "TransportFailure"
                });
                row["e_diagnostics"] = json!(error.to_string());
                row["outcome"] = json!(if self.cancelled() {
                    "cancelled"
                } else {
                    "backend_transport_failure"
                });
                return false;
            }
        };
        row["e_output"] = json!(output);
        if self.cancelled() {
            self.reset();
            row["backend_status"] = json!("Cancelled");
            row["outcome"] = json!("cancelled");
            return false;
        }
        let proved = Self::unsat(&output);
        row["backend_observed_result"] = json!(if proved { "Unsat" } else { "Unknown" });
        row["backend_status"] = json!(if proved { "Proved" } else { "Unknown" });
        if !proved {
            self.reset();
            row["outcome"] = json!("backend_unknown");
        }
        if matches!(route, "e_server_fresh" | "e_resident_exhausted") {
            let cleanup = Instant::now();
            self.reset();
            row["phase_ns"]["e_fresh_group_cleanup_inclusive"] =
                json!(cleanup.elapsed().as_nanos());
        }
        proved
    }
}

#[test]
#[cfg(unix)]
fn persistent_atp_interfaces_readiness() {
    let Some(prover) = std::env::var_os("MIZAR_PERF_D10_E") else {
        println!("PERF_D10_UNAVAILABLE: opt-in E executable not configured");
        return;
    };
    assert_eq!(
        std::env::var("MIZAR_PERF_D10_ISOLATED_NETWORK").as_deref(),
        Ok("1")
    );
    let server = std::env::var_os("MIZAR_PERF_D10_E_SERVER").expect("pinned E deduction server");
    let mut e = EReadiness {
        prover: prover.into(),
        server: server.into(),
        child: None,
        connection: None,
        staged_input: Vec::new(),
        context_key: String::new(),
        generation: 0,
        deadline: Duration::from_secs(5),
        cancel: Default::default(),
    };
    let mut fresh = EReadiness {
        prover: e.prover.clone(),
        server: e.server.clone(),
        child: None,
        connection: None,
        staged_input: Vec::new(),
        context_key: String::new(),
        generation: 0,
        deadline: Duration::from_secs(5),
        cancel: Default::default(),
    };
    let version = std::process::Command::new(&e.prover)
        .arg("--version")
        .output()
        .unwrap();
    let version = std::str::from_utf8(&version.stdout).unwrap();
    assert!(version.contains("f2fdf7577243e03bc6f2eaec3d8d9630e6cb881d"));
    let iterations = std::env::var("MIZAR_PERF_D10_ITERATIONS")
        .map(|value| value.parse::<usize>().unwrap())
        .unwrap_or(2);
    assert!(iterations > 0);
    let text = "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";
    let baseline = theorem(
        text,
        "native_theorem_reflexivity",
        "base",
        "finder_sufficient",
        0,
    );
    for iteration in 0..iterations {
        for route in [
            "direct",
            "finder_sufficient",
            "vampire",
            "e_isolated",
            "e_server_fresh",
            "e_resident",
            "e_resident_exhausted",
        ] {
            if route == "vampire" && std::env::var_os("MIZAR_PERF_A08_VAMPIRE").is_none() {
                continue;
            }
            let row = theorem_with_e(
                text,
                "native_theorem_reflexivity",
                "base",
                route,
                iteration,
                if matches!(route, "e_server_fresh" | "e_resident_exhausted") {
                    Some(&mut fresh)
                } else if route.starts_with("e_") {
                    Some(&mut e)
                } else {
                    None
                },
            );
            for key in [
                "source_sha256",
                "vc_ids",
                "allowed_premises",
                "context_identity",
                "target_identity",
                "formula_identity",
                "encoded_problem_hash",
                "policy",
            ] {
                assert_eq!(row[key], baseline[key], "matched A08 input: {key}");
            }
            if route == "e_resident_exhausted" {
                assert_eq!(row["accepted_count"], 0);
                assert_eq!(row["outcome"], "resource_exhausted");
            } else {
                assert_eq!(row["accepted_count"], 1);
                if route == "e_resident" && iteration > 0 {
                    assert_eq!(row["e_context_action"], "reused");
                }
            }
            println!("PERF_D10_ROW:{row}");
        }
    }
    let mut controls = json!({"context_edits":{},"exhausted":true});
    for (name, edited, variant) in [
        ("comment", format!(":: owner context edit\n{text}"), "base"),
        (
            "name",
            text.replace("theorem T:", "theorem Renamed:"),
            "base",
        ),
        ("symbol", text.replace('X', "Y"), "base"),
        ("policy", text.to_owned(), "policy_rejected"),
    ] {
        let previous = e.generation;
        let row = theorem_with_e(
            &edited,
            "native_theorem_reflexivity",
            variant,
            "e_resident",
            0,
            Some(&mut e),
        );
        assert!(e.generation > previous);
        assert_eq!(row["e_context_action"], "restarted");
        assert_eq!(row["accepted_count"], if name == "policy" { 0 } else { 1 });
        controls["context_edits"][name] = json!({"outcome":row["outcome"],"accepted_count":row["accepted_count"],"session_generation":e.generation});
    }
    assert!(!EReadiness::unsat("% SZS status Unknown\n"));
    assert!(!EReadiness::unsat(
        "% SZS status Theorem\n% SZS status Unknown\n"
    ));
    assert!(!EReadiness::unsat("% SZS status ResourceOut\n"));
    controls["unknown_output"] = json!(true);
    e.reset();
    // Raw protocol controls exercise retained premise/goal isolation only;
    // they neither manufacture native obligations nor produce Kernel evidence.
    let protocol_positive = e
        .run(
            b"fof(ax, axiom, p(a)).\nfof(goal, conjecture, p(a)).\n",
            "e_resident",
        )
        .unwrap();
    assert!(EReadiness::unsat(&protocol_positive));
    controls["protocol_edits"] = json!({"kind":"raw_fof_transport_only","positive_unsat":true,"candidate_count":0,"accepted_count":0});
    for (name, input) in [
        ("premise_removed", "fof(goal, conjecture, p(a)).\n"),
        (
            "goal_changed",
            "fof(ax, axiom, p(a)).\nfof(goal, conjecture, q(a)).\n",
        ),
    ] {
        let previous = e.generation;
        assert!(e.run(input.as_bytes(), "e_resident").is_err());
        e.reset();
        let output = e.run(input.as_bytes(), "e_resident").unwrap();
        assert!(!EReadiness::unsat(&output));
        assert!(e.generation > previous);
        controls["protocol_edits"][name] = json!({"stale_refused":true,"unsat":false,"candidate_count":0,"accepted_count":0,"session_generation":e.generation,"e_output":output});
    }
    e.reset();
    let unsupported = theorem(
        "open theorem T: for X being set holds X = X;",
        "native_theorem_unsupported",
        "open_declaration",
        "prepare_unsupported",
        0,
    );
    assert_eq!(unsupported["accepted_count"], 0);
    controls["unsupported_source"] = json!(true);
    let recovery = theorem_with_e(
        text,
        "native_theorem_reflexivity",
        "base",
        "e_resident",
        0,
        Some(&mut e),
    );
    assert_eq!(recovery["accepted_count"], 1);
    for kind in ["ipc_deadline", "cancellation", "crash"] {
        let pid = e.child.as_ref().unwrap().id();
        assert!(
            std::process::Command::new("kill")
                .args([
                    if kind == "crash" { "-KILL" } else { "-STOP" },
                    "--",
                    &format!("-{pid}")
                ])
                .status()
                .unwrap()
                .success()
        );
        let cancellation = if kind == "cancellation" {
            let cancel = e.cancel.clone();
            Some(std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(30));
                cancel.store(true, std::sync::atomic::Ordering::SeqCst);
            }))
        } else {
            None
        };
        e.deadline = Duration::from_millis(150);
        let start = Instant::now();
        let row = theorem_with_e(
            text,
            "native_theorem_reflexivity",
            "base",
            "e_resident",
            0,
            Some(&mut e),
        );
        if let Some(cancellation) = cancellation {
            cancellation.join().unwrap();
        }
        assert_eq!(row["accepted_count"], 0);
        assert_eq!(row["candidate_count"], 0);
        assert_eq!(
            row["outcome"],
            if kind == "cancellation" {
                "cancelled"
            } else {
                "backend_transport_failure"
            }
        );
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(e.child.is_none() && e.connection.is_none());
        controls[kind] = json!({"outcome":row["outcome"],"accepted_count":0,"candidate_count":0,"elapsed_ms":start.elapsed().as_millis(),"kind":if kind == "ipc_deadline" { "paused_worker_ipc_deadline" } else { kind }});
        e.cancel.store(false, std::sync::atomic::Ordering::SeqCst);
        e.deadline = Duration::from_secs(5);
        let recovery = theorem_with_e(
            text,
            "native_theorem_reflexivity",
            "base",
            "e_resident",
            0,
            Some(&mut e),
        );
        assert_eq!(recovery["accepted_count"], 1);
    }
    e.reset();
    assert!(e.child.is_none() && e.connection.is_none());
    controls["reset"] = json!(true);
    let recovery = theorem_with_e(
        text,
        "native_theorem_reflexivity",
        "base",
        "e_resident",
        0,
        Some(&mut e),
    );
    assert_eq!(recovery["accepted_count"], 1);
    controls["recovery"] = json!(true);
    println!("PERF_D10_CONTROL:{controls}");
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
