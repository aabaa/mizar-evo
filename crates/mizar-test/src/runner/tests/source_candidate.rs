use super::*;

// CaDiCaL 3.0.0, text LRAT with factoring disabled, saved by SAT-EVAL.
const SAVED_REGISTRATION_LRAT: &[u8] =
    b"29 d 15 0\n30 -11 12 0 1 26 0\n30 d 26 0\n31 12 0 27 30 0\n\
                  32 13 0 31 19 0\n33 14 0 31 23 0\n34 -4 0 28 33 22 0\n35 0 34 29 0\n";

#[test]
fn registration_lrat_replays_the_current_source_without_search() {
    use mizar_atp::backend::BackendCancellationToken;
    use mizar_driver::driver::prove_registration_sat;
    use mizar_proof::{policy::VerifierPolicy, status::RegistrationSatProblem};
    use mizar_vc::{kernel_evidence_handoff::build_source_existential_kernel_handoff, vc_ir::VcId};

    let proof = SAVED_REGISTRATION_LRAT;
    let text = std::fs::read_to_string(step5c3_registration_case().source_path).unwrap();
    let (source, nodes, symbols) = step5c3_registration_inputs(&text).unwrap();
    let (core, _, vcs) = source_candidate_core_and_vcs(false, &text);
    let id = VcId::new(1);
    let handoff = build_source_existential_kernel_handoff(&core, &vcs, id).unwrap();
    let wire = source_candidate_wire(&handoff);
    let policy = VerifierPolicy::release();
    let prepare = |candidate: &[u8], id, policy: &VerifierPolicy| {
        RegistrationSatProblem::reconstruct(
            &source,
            &nodes,
            &symbols,
            vcs.snapshot(),
            id,
            candidate,
            policy,
        )
    };
    let current = || prepare(&wire, id, &policy).unwrap();
    let saved = current().check(proof).unwrap();
    assert_eq!(saved.proof(), proof);
    saved.replay(&current()).unwrap();
    assert!(current().check(&proof[..proof.len() - 3]).is_err());
    assert!(prepare(&wire, VcId::new(0), &policy).is_err());
    assert!(prepare(&wire, id, &policy.clone().with_kernel_evidence_formats([])).is_err());
    assert!(prepare(&wire, id, &policy.clone().with_checker_schema_version(2)).is_err());
    assert!(prepare(&handoff.encode_local_evidence(None).unwrap(), id, &policy).is_err());

    let negative = text.replacen("means X = X", "means not X = X", 1);
    let (changed, typed, env) = step5c3_registration_inputs(&negative).unwrap();
    let (core, _, changed_vcs) = source_candidate_core_and_vcs(false, &negative);
    let original = build_source_existential_kernel_handoff(&core, &changed_vcs, id).unwrap();
    let changed_wire = source_candidate_wire(&original);
    let changed_input = RegistrationSatProblem::reconstruct(
        &changed,
        &typed,
        &env,
        changed_vcs.snapshot(),
        id,
        &changed_wire,
        &policy,
    )
    .unwrap();
    assert!(saved.replay(&changed_input).is_err());
    assert!(changed_input.check(proof).is_err());
    assert!(prepare(&changed_wire, id, &policy).is_err());

    let cancel = BackendCancellationToken::default();
    assert!(prove_registration_sat(current(), &std::env::current_exe().unwrap(), &cancel).is_err());
    if let Some(path) = std::env::var_os("MIZAR_SAT_CHECK_CADICAL") {
        let live = prove_registration_sat(current(), path.as_ref(), &cancel).unwrap();
        assert_eq!(live.proof(), proof);
        live.replay(&current()).unwrap();
    }
}

#[test]
fn registration_lrat_binds_generated_context_polarity_and_substitution() {
    use mizar_proof::{policy::VerifierPolicy, status::RegistrationSatProblem};
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelFormulaSource, KernelGoalPolarity, build_source_existential_kernel_handoff,
        },
        vc_ir::VcId,
    };

    let text = std::fs::read_to_string(step5c3_registration_case().source_path).unwrap();
    let (source, nodes, symbols) = step5c3_registration_inputs(&text).unwrap();
    let (core, _, vcs) = source_candidate_core_and_vcs(false, &text);
    let id = VcId::new(1);
    let handoff = build_source_existential_kernel_handoff(&core, &vcs, id).unwrap();
    let envelope = handoff.canonical_evidence();
    let mut sources: Vec<_> = envelope
        .formula_evidence()
        .iter()
        .map(|row| (row.formula_id(), row.source().clone()))
        .collect();
    let wire = source_candidate_wire(&handoff);
    // One reflexivity name, framed after the last (goal) section.
    let name = wire[wire.len() - 19..].to_vec();
    let encode = |polarity, rows: &[_], name| {
        handoff
            .encode_local_candidate_evidence(polarity, rows, Some(&[name]))
            .unwrap()
    };
    let polarity = KernelGoalPolarity::AssertFalseForRefutation;
    assert_eq!(encode(polarity, &sources, name.clone()), wire);
    let prepare = |candidate: &[u8]| {
        RegistrationSatProblem::reconstruct(
            &source,
            &nodes,
            &symbols,
            vcs.snapshot(),
            id,
            candidate,
            &VerifierPolicy::release(),
        )
    };
    assert!(prepare(&wire).is_ok());
    let rejected = |candidate: &[u8]| {
        assert!(
            matches!(prepare(candidate), Err(reason) if reason == "registration.sat.invalid_candidate")
        );
    };
    rejected(&encode(
        KernelGoalPolarity::AssertTrueForConsistency,
        &sources,
        name.clone(),
    ));
    for field in [
        &envelope.substitutions()[0].binder_context_encoding,
        &envelope.provenance()[0].payload,
    ] {
        let mut changed = wire.clone();
        let offset = changed
            .windows(field.len())
            .position(|part| part == field)
            .unwrap();
        changed[offset + field.len() - 1] ^= 1;
        rejected(&changed);
    }
    // A different, well-formed reflexivity instance over the declared formal.
    let mut variable = name[..9].to_vec();
    variable.push(1);
    variable.extend(&envelope.variable_manifest()[0].payload);
    rejected(&encode(polarity, &sources, variable));
    let mut wrong = name.clone();
    wrong[..4].copy_from_slice(&2u32.to_be_bytes());
    rejected(&encode(polarity, &sources, wrong));
    sources[0].1 = KernelFormulaSource::LocalHypothesis {
        local_context_id: 1,
    };
    rejected(&encode(polarity, &sources, name));
}

#[test]
fn registration_lrat_keeps_shared_contradictions_separate() {
    use mizar_atp::{
        backend::{
            BackendCancellationToken, BackendCandidatePayload,
            build_source_registration_candidate_inputs,
        },
        problem::ConcreteFormat,
    };
    use mizar_proof::{
        policy::VerifierPolicy,
        status::{RegistrationRefutation, RegistrationSatProblem},
    };
    use mizar_vc::{
        kernel_evidence_handoff::build_source_existential_kernel_handoff, vc_ir::VcStatus,
    };
    let joint = b"58 d 28 0\n59 -17 18 0 1 39 0\n59 d 39 0\n60 18 0 40 59 0\n61 19 0 60 32 0\n\
                  62 20 0 60 36 0\n62 d 41 0\n63 -21 22 0 1 52 0\n63 d 52 0\n64 22 0 53 63 0\n\
                  65 23 0 64 45 0\n66 24 0 64 49 0\n67 3 0 58 62 35 0\n68 4 0 58 66 48 0\n69 0 67 68 57 56 0\n";
    let base = std::fs::read_to_string(step5c13_registration_case().source_path).unwrap();
    let edited = base.replacen("means X = X", "means not X = X", 1);
    assert_ne!(base, edited);
    let mut first: Option<RegistrationRefutation> = None;
    let mut seen = Vec::new();
    for text in [&base, &edited] {
        let (source, nodes, symbols) = step5c13_registration_inputs(text).unwrap();
        let (core, _, vcs) = source_candidate_core_and_vcs(true, text);
        for vc in vcs
            .vcs()
            .iter()
            .filter(|vc| vc.status == VcStatus::NeedsAtp)
        {
            let handoff = build_source_existential_kernel_handoff(&core, &vcs, vc.id).unwrap();
            let format = ConcreteFormat::Tptp;
            let (_, candidate) = build_source_registration_candidate_inputs(
                &core,
                &vcs,
                vc.id,
                source_candidate_profile("sat-check", format),
                format,
            )
            .unwrap();
            let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload()
            else {
                unreachable!()
            };
            assert_eq!(*bytes, source_candidate_wire(&handoff));
            let prepare = || {
                RegistrationSatProblem::reconstruct(
                    &source,
                    &nodes,
                    &symbols,
                    vcs.snapshot(),
                    vc.id,
                    bytes,
                    &VerifierPolicy::release(),
                )
                .unwrap()
            };
            let input = prepare();
            let proof: &[u8] = if vc.id.index() == 5 {
                joint
            } else {
                SAVED_REGISTRATION_LRAT
            };
            let expected = text == &base || vc.id.index() == 3;
            if let Some(saved) = &first {
                assert_eq!(
                    saved.replay(&input).unwrap_err(),
                    "registration.sat.foreign_refutation"
                );
            }
            if let Some(path) = std::env::var_os("MIZAR_SAT_CHECK_CADICAL") {
                let result = mizar_driver::driver::prove_registration_sat(
                    prepare(),
                    path.as_ref(),
                    &BackendCancellationToken::default(),
                );
                if expected {
                    result.unwrap().replay(&input).unwrap();
                } else {
                    assert!(matches!(result, Err(error) if error.contains("did not finish UNSAT")));
                }
            }
            let result = input.check(proof);
            assert_eq!(result.is_ok(), expected);
            if first.is_none() {
                first = Some(result.unwrap());
            }
            seen.push(vc.id.index());
        }
    }
    assert_eq!(seen, [1, 3, 5, 1, 3, 5]);
}

#[test]
fn source_candidate_sat_screen_preserves_original_pair_and_fresh_kernel_oracle() {
    use mizar_atp::{
        backend::{
            BackendCandidatePayload, build_source_registration_candidate_inputs as build,
            screen_source_registration_candidate as screen,
        },
        problem::ConcreteFormat,
    };
    use mizar_kernel::checker::KernelCheckStatus;
    use mizar_proof::policy::VerifierPolicy;
    use mizar_vc::{
        kernel_evidence_handoff::build_source_existential_kernel_handoff, vc_ir::VcStatus,
    };
    let policy = VerifierPolicy::release().with_instance_search_limits(Some([u64::MAX; 4]));
    for (multiple, case) in [
        (false, step5c3_registration_case()),
        (true, step5c13_registration_case()),
    ] {
        let original = std::fs::read_to_string(case.source_path).unwrap();
        let renamed = original.replace("marked", "retagged").replace("X", "Value");
        for (renamed_source, base) in [(false, &original), (true, &renamed)] {
            let formal = if renamed_source { "Value" } else { "X" };
            let negative = base.replacen(
                &format!("means {formal} = {formal}"),
                &format!("means not {formal} = {formal}"),
                1,
            );
            assert_ne!(&negative, base);
            for (false_source, text) in [(false, base), (true, &negative)] {
                let (core, _, vcs) = source_candidate_core_and_vcs(multiple, text);
                let before = (core.clone(), vcs.clone());
                for vc in vcs
                    .vcs()
                    .iter()
                    .filter(|vc| vc.status == VcStatus::NeedsAtp)
                {
                    let handoff =
                        build_source_existential_kernel_handoff(&core, &vcs, vc.id).unwrap();
                    for format in [ConcreteFormat::Tptp, ConcreteFormat::SmtLib] {
                        let profile = source_candidate_profile("source-sat-screen", format);
                        let original_pair =
                            build(&core, &vcs, vc.id, profile.clone(), format).unwrap();
                        let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) =
                            original_pair.1.payload()
                        else {
                            panic!("actual candidate bytes")
                        };
                        let normal = source_candidate_check_bytes(
                            &handoff,
                            bytes,
                            original_pair.1.target_binding(),
                        )
                        .unwrap();
                        let rejected = false_source && vc.id.index() != 3;
                        assert_eq!(
                            normal,
                            if rejected {
                                KernelCheckStatus::Rejected
                            } else {
                                KernelCheckStatus::Accepted
                            }
                        );
                        let actual = screen(
                            &core,
                            &vcs,
                            vc.id,
                            profile.clone(),
                            format,
                            policy.instance_search_limits(),
                        )
                        .unwrap();
                        assert_eq!(actual, if rejected { None } else { Some(original_pair) });
                        assert_eq!(
                            screen(
                                &core,
                                &vcs,
                                vc.id,
                                profile,
                                format,
                                policy.instance_search_limits()
                            )
                            .unwrap(),
                            actual
                        );
                    }
                }
                assert_eq!((core, vcs), before);
            }
        }
    }
}

#[test]
fn source_candidate_sat_screen_uses_explicit_policy_bounds_and_actual_record_counts() {
    use mizar_atp::{
        backend::{
            build_source_registration_candidate_inputs as build,
            screen_source_registration_candidate as screen,
        },
        problem::ConcreteFormat,
        translator::translate_source_existential_registration,
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_proof::policy::VerifierPolicy;
    use mizar_vc::{
        kernel_evidence_handoff::build_source_existential_kernel_handoff, vc_ir::VcStatus,
    };
    let mut substitution_counts = std::collections::BTreeSet::new();
    for (multiple, case) in [
        (false, step5c3_registration_case()),
        (true, step5c13_registration_case()),
    ] {
        let text = std::fs::read_to_string(case.source_path).unwrap();
        let (core, _, vcs) = source_candidate_core_and_vcs(multiple, &text);
        let before = (core.clone(), vcs.clone());
        for vc in vcs
            .vcs()
            .iter()
            .filter(|vc| vc.status == VcStatus::NeedsAtp)
        {
            let handoff = build_source_existential_kernel_handoff(&core, &vcs, vc.id).unwrap();
            let envelope = handoff.canonical_evidence();
            let target = envelope.target_vc();
            let mut context = FormulaEvidenceParseContext::v1(
                Fingerprint::new(target.algorithm_id, target.digest.clone()),
                KernelProfileRecord::v1(
                    envelope.kernel_profile().profile_id,
                    ClauseTautologyPolicy::Reject,
                ),
            );
            context.accepted_schema_versions.insert(2);
            let parsed =
                parse_formula_evidence(&source_candidate_wire(&handoff), &context).unwrap();
            substitution_counts.insert(parsed.substitutions().len());
            for format in [ConcreteFormat::Tptp, ConcreteFormat::SmtLib] {
                let profile = source_candidate_profile("source-sat-bounds", format);
                let problem =
                    translate_source_existential_registration(&core, &vcs, vc.id, profile.clone())
                        .unwrap();
                let exact = [
                    u64::try_from(problem.observed_ground_terms().unwrap().len()).unwrap(),
                    u64::try_from(parsed.substitutions().len()).unwrap(),
                    u64::try_from(parsed.equality_instances().len()).unwrap(),
                    1,
                ];
                assert!(exact.into_iter().all(|count| count > 0));
                let pair = build(&core, &vcs, vc.id, profile.clone(), format).unwrap();
                let policy = VerifierPolicy::release();
                assert_eq!(
                    screen(
                        &core,
                        &vcs,
                        vc.id,
                        profile.clone(),
                        format,
                        policy.instance_search_limits()
                    )
                    .unwrap(),
                    None
                );
                for bounds in [exact, [u64::MAX; 4]] {
                    let configured = policy.clone().with_instance_search_limits(Some(bounds));
                    assert_eq!(
                        screen(
                            &core,
                            &vcs,
                            vc.id,
                            profile.clone(),
                            format,
                            configured.instance_search_limits()
                        )
                        .unwrap(),
                        Some(pair.clone())
                    );
                }
                for coordinate in 0..4 {
                    let mut below = exact;
                    below[coordinate] -= 1;
                    let configured = policy.clone().with_instance_search_limits(Some(below));
                    assert_eq!(
                        screen(
                            &core,
                            &vcs,
                            vc.id,
                            profile.clone(),
                            format,
                            configured.instance_search_limits()
                        )
                        .unwrap(),
                        None,
                        "coordinate={coordinate}, exact={exact:?}"
                    );
                }
                let zero = policy.clone().with_instance_search_limits(Some([0; 4]));
                assert_eq!(
                    screen(
                        &core,
                        &vcs,
                        vc.id,
                        profile.clone(),
                        format,
                        zero.instance_search_limits()
                    )
                    .unwrap(),
                    None
                );
            }
        }
        assert_eq!((core, vcs), before);
    }
    assert!(substitution_counts.len() > 1);
}

#[test]
fn source_candidate_sat_screen_preserves_lower_refusals_before_optional_limits() {
    use mizar_atp::{
        backend::{
            build_source_registration_candidate_inputs as build,
            screen_source_registration_candidate as screen,
        },
        problem::*,
    };
    use mizar_core::core_ir::{CoreIr, CoreIrParts};
    use mizar_vc::vc_ir::*;
    for (multiple, case) in [
        (false, step5c3_registration_case()),
        (true, step5c13_registration_case()),
    ] {
        let text = std::fs::read_to_string(case.source_path).unwrap();
        let (core, open, vcs) = source_candidate_core_and_vcs(multiple, &text);
        let (foreign, _, foreign_vcs) =
            source_candidate_core_and_vcs(multiple, &text.replace("marked", "foreignmarked"));
        let selected = vcs
            .vcs()
            .iter()
            .find(|vc| vc.status == VcStatus::NeedsAtp)
            .unwrap()
            .id;
        let discharged = vcs
            .vcs()
            .iter()
            .find(|vc| matches!(vc.status, VcStatus::Discharged { .. }))
            .unwrap()
            .id;
        let absent = VcId::new(vcs.vcs().len());
        let mut parts = CoreIrParts {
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
        };
        let id = core.generated().iter().next().unwrap().0;
        parts.generated.get_mut(id).unwrap().evidence.clear();
        let changed_core = CoreIr::try_new(parts).unwrap();
        let unsupported = LogicProfile::try_new(
            "unsupported",
            LogicFragment::TffLike,
            EqualitySupport::Supported,
            QuantifierPolicy::FirstOrder,
            SoftTypeStrategy::GuardPredicates,
            NativePropertySupport::Unsupported,
            [ConcreteFormat::Tptp].into_iter().collect(),
        )
        .unwrap();
        for mutation in 0..8 {
            let mut parts = VcSetParts {
                schema_version: vcs.schema_version().clone(),
                snapshot: vcs.snapshot(),
                source: vcs.source(),
                module: vcs.module().clone(),
                generated_formulas: vcs.generated_formulas().to_vec(),
                vcs: vcs.vcs().to_vec(),
                seed_accounting: vcs.seed_accounting().to_vec(),
            };
            match mutation {
                0 => parts.vcs[selected.index()].status = VcStatus::Open,
                1 => {
                    parts.vcs[selected.index()].status = vcs.vc(discharged).unwrap().status.clone()
                }
                2 => {
                    parts.vcs[discharged.index()].provenance.pop();
                }
                3 => parts.vcs[discharged.index()].status = VcStatus::Open,
                4 => parts.vcs[selected.index()].source.related.clear(),
                5 => {
                    parts.vcs[selected.index()].premises.pop();
                }
                6 => parts.vcs[selected.index()].goal = vcs.vc(discharged).unwrap().goal,
                _ => parts.generated_formulas[0].shape = VcGeneratedFormulaShape::True,
            }
            let changed_vcs = VcSet::try_new(parts).unwrap();
            for format in [ConcreteFormat::Tptp, ConcreteFormat::SmtLib] {
                let profile = source_candidate_profile("source-sat-refusals", format);
                let other_format = if format == ConcreteFormat::Tptp {
                    ConcreteFormat::SmtLib
                } else {
                    ConcreteFormat::Tptp
                };
                for (c, v, id, p) in [
                    (&core, &open, selected, profile.clone()),
                    (&core, &vcs, discharged, profile.clone()),
                    (&core, &vcs, absent, profile.clone()),
                    (&foreign, &vcs, selected, profile.clone()),
                    (&core, &foreign_vcs, selected, profile.clone()),
                    (&changed_core, &vcs, selected, profile.clone()),
                    (&core, &vcs, selected, unsupported.clone()),
                    (
                        &core,
                        &vcs,
                        selected,
                        source_candidate_profile("wrong-format", other_format),
                    ),
                ]
                .into_iter()
                .filter(|_| mutation == 0)
                .chain([
                    (&core, &changed_vcs, selected, profile.clone()),
                    (&core, &changed_vcs, absent, profile.clone()),
                ]) {
                    let before = (c.clone(), v.clone());
                    let old_error = build(c, v, id, p.clone(), format).unwrap_err();
                    for limits in [None, Some([0; 4]), Some([u64::MAX; 4])] {
                        assert_eq!(
                            screen(c, v, id, p.clone(), format, limits).unwrap_err(),
                            old_error
                        );
                    }
                    assert_eq!((c.clone(), v.clone()), before);
                }
            }
        }
    }
}

mod certificate_evaluation {
    use super::*;
    use mizar_atp::backend::{BackendCandidateEvidence, BackendCandidatePayload};
    use mizar_kernel::sat_encoding::EncodedSatProblem;
    use mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff;
    use std::{collections::BTreeMap, fmt::Write as _, time::Instant};

    const LIMITS: [usize; 4] = [4 * 1024 * 1024, 100_000, 1_000_000, 10_000_000];

    fn admitted_problem(
        handoff: &VcKernelEvidenceHandoff,
        candidate: &BackendCandidateEvidence,
    ) -> Result<EncodedSatProblem, String> {
        use mizar_kernel::{
            certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
            checker::KernelCheckStatus,
            formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
            sat_encoding::{SatEncodingContext, encode_formula_evidence},
        };
        let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload() else {
            return Err("unsupported candidate".into());
        };
        if source_candidate_check_result(handoff, bytes, candidate.target_binding())?.status()
            != KernelCheckStatus::Accepted
        {
            return Err("normal admission rejected".into());
        }
        let target = candidate.target_binding().fingerprint();
        let mut context = FormulaEvidenceParseContext::v1(
            Fingerprint::new(target.algorithm_id(), target.digest().to_vec()),
            KernelProfileRecord::v1(
                handoff.canonical_evidence().kernel_profile().profile_id,
                ClauseTautologyPolicy::Reject,
            ),
        );
        context.accepted_schema_versions.insert(2);
        let parsed = parse_formula_evidence(bytes, &context).map_err(|e| format!("{e:?}"))?;
        encode_formula_evidence(&parsed, &SatEncodingContext::v1()).map_err(|e| format!("{e:?}"))
    }

    fn dimacs(problem: &EncodedSatProblem) -> (String, Vec<Vec<i64>>, usize) {
        let clauses: Vec<Vec<i64>> = problem
            .clauses()
            .iter()
            .map(|clause| {
                clause
                    .literals
                    .iter()
                    .map(|literal| {
                        i64::from(literal.variable.0) * if literal.positive { 1 } else { -1 }
                    })
                    .collect()
            })
            .collect();
        let variables = clauses
            .iter()
            .flatten()
            .map(|lit| lit.unsigned_abs() as usize)
            .max()
            .unwrap_or(0);
        let mut text = format!("p cnf {variables} {}\n", clauses.len());
        for clause in &clauses {
            for lit in clause {
                write!(text, "{lit} ").unwrap();
            }
            text.push_str("0\n");
        }
        (text, clauses, variables)
    }

    // Limits: proof bytes, records, retained clause/literal slots, literal visits.
    fn replay(
        original: &[Vec<i64>],
        variables: usize,
        proof: &[u8],
        limits: [usize; 4],
    ) -> Result<(), &'static str> {
        let [bytes, records, storage, mut visits] = limits;
        if proof.len() > bytes || !proof.is_ascii() || variables > storage {
            return Err("resource/binary input");
        }
        let proof = std::str::from_utf8(proof).map_err(|_| "invalid text")?;
        let number = |token: &str| -> Result<i64, &'static str> {
            let n = token
                .parse::<i64>()
                .map_err(|_| "invalid/overflow decimal")?;
            if token != n.to_string() {
                return Err("noncanonical decimal");
            }
            Ok(n)
        };
        let mut active = BTreeMap::new();
        let mut used = 0usize;
        for (index, clause) in original.iter().enumerate() {
            used = used
                .checked_add(clause.len() + 1)
                .ok_or("storage overflow")?;
            if used > storage {
                return Err("storage exhausted");
            }
            for lit in clause {
                if *lit == 0
                    || usize::try_from(lit.unsigned_abs()).map_err(|_| "literal overflow")?
                        > variables
                {
                    return Err("invalid original");
                }
            }
            active.insert(
                i64::try_from(index + 1).map_err(|_| "ID overflow")?,
                clause.clone(),
            );
        }
        let mut last = i64::try_from(original.len()).map_err(|_| "ID overflow")?;
        let mut empty = false;
        for (record, line) in proof.lines().enumerate() {
            if record >= records {
                return Err("records exhausted");
            }
            let mut tokens = line.split_ascii_whitespace();
            let id = number(tokens.next().ok_or("missing ID")?)?;
            let first = tokens.next().ok_or("truncated record")?;
            if first == "d" {
                if id != last {
                    return Err("deletion anchor");
                }
                loop {
                    let deleted = number(tokens.next().ok_or("truncated deletion")?)?;
                    if deleted == 0 {
                        break;
                    }
                    let clause = active.remove(&deleted).ok_or("unknown/deleted deletion")?;
                    used -= clause.len() + 1;
                }
                if tokens.next().is_some() {
                    return Err("extra deletion tokens");
                }
                continue;
            }
            if id <= last {
                return Err("nonincreasing addition ID");
            }
            let mut clause = Vec::new();
            let mut assignment = BTreeMap::new();
            let mut token = first;
            loop {
                let lit = number(token)?;
                if lit == 0 {
                    break;
                }
                let var = lit.unsigned_abs();
                if usize::try_from(var).map_err(|_| "literal overflow")? > variables
                    || assignment.insert(var, lit < 0).is_some()
                {
                    return Err("invalid/duplicate/complementary literal");
                }
                if used
                    .checked_add(clause.len() + 2)
                    .ok_or("storage overflow")?
                    > storage
                {
                    return Err("storage exhausted");
                }
                clause.push(lit);
                token = tokens.next().ok_or("truncated literals")?;
            }
            let mut conflict = false;
            loop {
                let hint = number(tokens.next().ok_or("truncated hints")?)?;
                if hint == 0 {
                    break;
                }
                if hint < 0 {
                    return Err("unsupported RAT");
                }
                if conflict {
                    return Err("hint following conflict");
                }
                let reason = active.get(&hint).ok_or("unknown/deleted hint")?;
                let mut unit = None;
                for lit in reason {
                    visits = visits.checked_sub(1).ok_or("propagation exhausted")?;
                    match assignment.get(&lit.unsigned_abs()) {
                        Some(value) if *value == (*lit > 0) => return Err("satisfied hint"),
                        Some(_) => {}
                        None if unit.is_some() => return Err("nonunit hint"),
                        None => unit = Some(*lit),
                    }
                }
                if let Some(lit) = unit {
                    assignment.insert(lit.unsigned_abs(), lit > 0);
                } else {
                    conflict = true;
                }
            }
            if tokens.next().is_some() || !conflict {
                return Err("extra tokens/absent conflict");
            }
            used = used
                .checked_add(clause.len() + 1)
                .ok_or("storage overflow")?;
            if used > storage {
                return Err("storage exhausted");
            }
            empty |= clause.is_empty();
            active.insert(id, clause);
            last = id;
        }
        if empty {
            Ok(())
        } else {
            Err("missing checked empty clause")
        }
    }

    fn replay_bound(
        expected: (
            &VcKernelEvidenceHandoff,
            &BackendCandidateEvidence,
            &EncodedSatProblem,
        ),
        actual: (
            &VcKernelEvidenceHandoff,
            &BackendCandidateEvidence,
            &EncodedSatProblem,
        ),
        proof: &[u8],
        limits: [usize; 4],
    ) -> Result<(), String> {
        if expected != actual || admitted_problem(actual.0, actual.1)? != *actual.2 {
            return Err("target/profile/candidate/context/CNF binding mismatch".into());
        }
        let (_, clauses, variables) = dimacs(actual.2);
        replay(&clauses, variables, proof, limits).map_err(str::to_owned)
    }

    fn produce(solver: &std::ffi::OsStr, dir: &std::path::Path) -> Result<Vec<u8>, String> {
        use std::{
            fs,
            process::{Command, Stdio},
        };
        let log = fs::File::create(dir.join("solver.log")).map_err(|e| e.to_string())?;
        // Positional arguments preserve paths; the shell only installs a hard file-size cap.
        let mut child = Command::new("sh")
            .args([
                "-c",
                "ulimit -f 4096 || exit 1; exec timeout --signal=KILL 35s \"$@\"",
                "perf-d07",
            ])
            .arg(solver)
            .args(["--lrat", "--no-binary", "-t", "30"])
            .arg(dir.join("input.cnf"))
            .arg(dir.join("proof.lrat"))
            .stdout(Stdio::from(log.try_clone().map_err(|e| e.to_string())?))
            .stderr(Stdio::from(log))
            .spawn()
            .map_err(|e| e.to_string())?;
        let status = child.wait().map_err(|e| e.to_string())?;
        if status.code() != Some(20) {
            return Err(format!("producer failure: {status}"));
        }
        let path = dir.join("proof.lrat");
        if fs::metadata(&path).map_err(|e| e.to_string())?.len() > LIMITS[0] as u64 {
            return Err("producer output exhausted".into());
        }
        fs::read(path).map_err(|e| e.to_string())
    }

    mod rup_controls {
        use super::*;

        #[test]
        fn ordered_rup_accepts_checked_chains_and_consumes_the_entire_proof() {
            let original = vec![vec![1], vec![-1]];
            for (name, proof) in [
                ("original IDs", "3 0 1 2 0\n"),
                (
                    "nonempty addition then deletion",
                    "3 1 0 1 0\n3 d 1 0\n4 0 3 2 0\n",
                ),
                ("skipped addition ID", "7 0 1 2 0\n"),
                ("later valid addition", "3 0 1 2 0\n4 1 0 3 0\n"),
                ("later valid deletion", "3 0 1 2 0\n3 d 1 2 0\n"),
                ("initial deletion anchor", "2 d 0\n3 0 1 2 0\n"),
                ("final line without newline", "3 0 1 2 0"),
            ] {
                assert_eq!(
                    replay(&original, 1, proof.as_bytes(), LIMITS),
                    Ok(()),
                    "{name}"
                );
            }
            let original = vec![vec![1, 2], vec![-1], vec![-2]];
            assert_eq!(replay(&original, 2, b"4 0 2 3 1 0\n", LIMITS), Ok(()));
            assert!(replay(&original, 2, b"4 0 1 2 3 0\n", LIMITS).is_err());
            let satisfiable = vec![vec![1, 2], vec![-1]];
            assert!(replay(&satisfiable, 2, b"3 0 2 1 0\n", LIMITS).is_err());
        }

        #[test]
        fn early_conflict_still_reserves_every_original_id() {
            let original = vec![vec![1], vec![-1], vec![2]];
            assert_eq!(replay(&original, 2, b"4 0 1 2 0\n", LIMITS), Ok(()));
            assert_eq!(
                replay(&original, 2, b"3 0 1 2 0\n", LIMITS),
                Err("nonincreasing addition ID")
            );
        }

        #[test]
        fn ordered_rup_rejects_invalid_records_references_and_propagation() {
            let original = vec![vec![1], vec![-1]];
            for (name, proof) in [
                ("absent proof", ""),
                ("UNSAT flag", "UNSAT\n"),
                ("missing checked empty", "3 1 0 1 0\n"),
                ("empty clause without conflict", "3 0 0\n"),
                ("unit without final conflict", "3 0 1 0\n"),
                ("satisfied repeated hint", "3 0 1 1 2 0\n"),
                ("satisfied hint under negated addition", "3 1 0 2 1 0\n"),
                ("hint after conflict", "3 0 1 2 1 0\n"),
                ("unknown hint", "3 0 9 0\n"),
                ("self reference", "3 0 3 0\n"),
                ("forward reference", "3 0 4 0\n4 0 1 2 0\n"),
                ("deleted hint", "2 d 1 0\n3 0 1 2 0\n"),
                ("unknown deletion", "2 d 9 0\n3 0 1 2 0\n"),
                ("repeated deletion", "2 d 1 1 0\n3 0 1 2 0\n"),
                ("wrong deletion anchor", "1 d 0\n3 0 1 2 0\n"),
                ("future deletion anchor", "3 d 0\n3 0 1 2 0\n"),
                ("stale deletion anchor", "3 1 0 1 0\n2 d 1 0\n4 0 3 2 0\n"),
                ("original ID reuse", "2 0 1 2 0\n"),
                ("addition ID reuse", "3 1 0 1 0\n3 0 1 2 0\n"),
                (
                    "deleted addition ID reuse",
                    "3 1 0 1 0\n3 d 3 0\n3 0 1 2 0\n",
                ),
                ("decreasing ID", "4 1 0 1 0\n3 0 1 2 0\n"),
                ("zero addition ID", "0 0 1 2 0\n"),
                ("negative addition ID", "-3 0 1 2 0\n"),
                ("out of range literal", "3 2 0 1 2 0\n"),
                ("negative out of range literal", "3 -2 0 1 2 0\n"),
                (
                    "minimum integer literal",
                    "3 -9223372036854775808 0 1 2 0\n",
                ),
                ("duplicate literal", "3 1 1 0 1 0\n"),
                ("complementary literals", "3 1 -1 0 1 2 0\n"),
                ("literal zero ends clause", "3 0 0 1 2 0\n"),
                ("unsupported RAT", "3 0 -1 2 0\n"),
                ("nondecimal", "x 0 1 2 0\n"),
                ("decimal overflow", "9223372036854775808 0 1 2 0\n"),
                ("hint overflow", "3 0 9223372036854775808 0\n"),
                ("noncanonical leading zero", "03 0 1 2 0\n"),
                ("noncanonical positive sign", "+3 0 1 2 0\n"),
                ("noncanonical negative zero", "3 -0 1 2 0\n"),
                ("missing record body", "3\n"),
                ("missing literal terminator", "3 1\n"),
                ("missing hint terminator", "3 0 1 2\n"),
                ("missing deletion terminator", "2 d 1\n"),
                ("truncated final record", "3 0 1 2 0\n4\n"),
                ("extra addition token", "3 0 1 2 0 0\n"),
                ("extra deletion token", "2 d 0 1\n3 0 1 2 0\n"),
                ("garbage after empty", "3 0 1 2 0\ngarbage\n"),
                ("invalid later addition", "3 0 1 2 0\n4 0 9 0\n"),
                ("invalid later deletion", "3 0 1 2 0\n3 d 9 0\n"),
                ("blank later record", "3 0 1 2 0\n\n"),
            ] {
                assert!(
                    replay(&original, 1, proof.as_bytes(), LIMITS).is_err(),
                    "{name}"
                );
            }
            for proof in [b"3 0 1 2 0\n\xff".as_slice(), b"3 0 1 2 0\n\0"] {
                assert!(replay(&original, 1, proof, LIMITS).is_err());
            }
        }

        #[test]
        fn replay_resource_limits_include_exact_boundaries_and_deleted_storage() {
            let original = vec![vec![1], vec![-1]];
            let proof = b"3 0 1 2 0\n";
            let exact = [proof.len(), 1, 5, 2];
            assert_eq!(replay(&original, 1, proof, exact), Ok(()));
            for (name, dimension) in [("bytes", 0), ("records", 1), ("storage", 2), ("visits", 3)] {
                let mut limits = exact;
                limits[dimension] -= 1;
                assert!(replay(&original, 1, proof, limits).is_err(), "{name}");
            }
            assert!(replay(&original, 1, proof, [proof.len(), 1, 3, 2]).is_err());
            assert!(replay(&original, 6, proof, exact).is_err());
            let chain = b"3 1 0 1 0\n3 d 1 0\n4 0 3 2 0\n";
            assert_eq!(replay(&original, 1, chain, [chain.len(), 3, 6, 3]), Ok(()));
            assert!(replay(&original, 1, chain, [chain.len(), 2, 6, 3]).is_err());
            assert!(replay(&original, 1, chain, [chain.len(), 3, 5, 3]).is_err());
            assert!(replay(&original, 1, chain, [chain.len(), 3, 6, 2]).is_err());
            let retained = b"3 1 0 1 0\n4 0 3 2 0\n";
            assert!(replay(&original, 1, retained, [retained.len(), 2, 6, 3]).is_err());
            assert_eq!(
                replay(&original, 1, retained, [retained.len(), 2, 7, 3]),
                Ok(())
            );
            let after_empty = b"3 0 1 2 0\n3 d 1 0\n";
            assert!(replay(&original, 1, after_empty, [after_empty.len(), 1, 5, 2]).is_err());
        }
    }

    mod source_controls {
        use super::*;
        use mizar_atp::{
            backend::build_source_registration_candidate_inputs as build, problem::ConcreteFormat,
        };
        use mizar_vc::{
            kernel_evidence_handoff::build_source_existential_kernel_handoff, vc_ir::VcStatus,
        };

        #[test]
        fn replay_registration_witnesses_without_sat_screen_or_admission() {
            use mizar_kernel::{
                certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
                formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
                sat_encoding::{SatEncodingContext, encode_formula_evidence},
            };
            // SAT-EVAL, WMarkedExists. Unmodified text LRAT from CaDiCaL 3.0.0
            // (--no-factor) and Varisat 0.2.2. Neither result authorizes a claim.
            let cadical = b"29 d 15 0\n30 -11 12 0 1 26 0\n30 d 26 0\n31 12 0 27 30 0\n\
                            32 13 0 31 19 0\n33 14 0 31 23 0\n34 -4 0 28 33 22 0\n35 0 34 29 0\n";
            let varisat = b"15 d 15 0\n30 12 0 1 27 26 0\n31 13 0 28 16 0\n\
                            32 -14 0 28 29 22 0\n33 0 30 32 23 0\n";
            let source = std::fs::read_to_string(step5c3_registration_case().source_path).unwrap();
            let negative = source.replacen("means X = X", "means not X = X", 1);
            for (text, expected) in [(&source, Ok(())), (&negative, Err("satisfied hint"))] {
                let (core, _, vcs) = source_candidate_core_and_vcs(false, text);
                let mut open = vcs.vcs().iter().filter(|vc| vc.status == VcStatus::NeedsAtp);
                let id = open.next().unwrap().id;
                assert!(open.next().is_none());
                let handoff = build_source_existential_kernel_handoff(&core, &vcs, id).unwrap();
                let format = ConcreteFormat::Tptp;
                let (input, candidate) = build(
                    &core,
                    &vcs,
                    id,
                    source_candidate_profile("sat-eval", format),
                    format,
                )
                .unwrap();
                assert_eq!(candidate.target_binding(), input.target_binding());
                let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload()
                else {
                    panic!("expected registration evidence")
                };
                assert_eq!(bytes, &source_candidate_wire(&handoff));
                let envelope = handoff.canonical_evidence();
                let target = envelope.target_vc();
                let mut context = FormulaEvidenceParseContext::v1(
                    Fingerprint::new(target.algorithm_id, target.digest.clone()),
                    KernelProfileRecord::v1(
                        envelope.kernel_profile().profile_id,
                        ClauseTautologyPolicy::Reject,
                    ),
                );
                context.accepted_schema_versions.insert(2);
                let parsed = parse_formula_evidence(bytes, &context).unwrap();
                let problem = encode_formula_evidence(&parsed, &SatEncodingContext::v1()).unwrap();
                let (_, clauses, variables) = dimacs(&problem);
                assert_eq!(replay(&clauses, variables, cadical, LIMITS), expected);
                assert_eq!(
                    replay(&clauses, variables, varisat, LIMITS),
                    Err("deletion anchor")
                );
            }
        }

        #[test]
        fn source_candidate_rup_measurements() {
            use mizar_kernel::sat_checker::{SatCheckContext, check_sat_problem};
            use std::io::Write as _;
            let Some(solver) = std::env::var_os("MIZAR_PERF_D07_CADICAL") else {
                eprintln!("PERF-D07 measurements unavailable: MIZAR_PERF_D07_CADICAL unset");
                return;
            };
            let iterations = std::env::var("MIZAR_PERF_D07_ITERATIONS")
                .map(|n| n.parse::<usize>().expect("integer iteration count"))
                .unwrap_or(1);
            assert!((1..=100).contains(&iterations));
            let root = std::path::PathBuf::from(
                std::env::var_os("MIZAR_PERF_D07_OUT").expect("MIZAR_PERF_D07_OUT"),
            );
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            std::fs::create_dir_all(&root).unwrap();
            let run = root.join(format!("measurements-{}-{stamp}", std::process::id()));
            std::fs::create_dir(&run).unwrap();
            let mut report = std::fs::File::create(run.join("measurements.jsonl")).unwrap();
            let (mut attempts, mut supported) = (0, 0);
            for (multiple, case) in [
                (false, step5c3_registration_case()),
                (true, step5c13_registration_case()),
            ] {
                let original = std::fs::read_to_string(case.source_path).unwrap();
                let renamed = original.replace("marked", "retagged").replace("X", "Value");
                assert_ne!(original, renamed);
                for (edit, source) in [("base", &original), ("rename-edit", &renamed)] {
                    for repetition in 0..iterations {
                        // Rebuild source-derived owners each time; no resident solver or reuse claim.
                        let (core, _, vcs) = source_candidate_core_and_vcs(multiple, source);
                        for vc in vcs
                            .vcs()
                            .iter()
                            .filter(|vc| vc.status == VcStatus::NeedsAtp)
                        {
                            let handoff =
                                build_source_existential_kernel_handoff(&core, &vcs, vc.id)
                                    .unwrap();
                            let (_, candidate) = build(
                                &core,
                                &vcs,
                                vc.id,
                                source_candidate_profile("perf-d07", ConcreteFormat::Tptp),
                                ConcreteFormat::Tptp,
                            )
                            .unwrap();
                            let dir = run.join(format!("attempt-{attempts}"));
                            std::fs::create_dir(&dir).unwrap();
                            std::fs::write(dir.join("source.miz"), source).unwrap();
                            std::fs::write(dir.join("candidate.txt"), format!("{candidate:#?}"))
                                .unwrap();
                            std::fs::write(dir.join("context.txt"), format!("{handoff:#?}"))
                                .unwrap();
                            let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) =
                                candidate.payload()
                            else {
                                unreachable!()
                            };
                            std::fs::write(dir.join("candidate.evidence"), bytes).unwrap();
                            let start = Instant::now();
                            let problem = admitted_problem(&handoff, &candidate)
                                .expect("normal admission and encoding");
                            let admission_encoding_ns = start.elapsed().as_nanos();
                            let start = Instant::now();
                            let baseline = check_sat_problem(&problem, &SatCheckContext::v1());
                            let research_ns = start.elapsed().as_nanos();
                            assert!(baseline.is_unsat());
                            let start = Instant::now();
                            let (cnf, clauses, variables) = dimacs(&problem);
                            std::fs::write(dir.join("kernel.cnf"), problem.canonical_bytes())
                                .unwrap();
                            std::fs::write(dir.join("input.cnf"), &cnf).unwrap();
                            let export_ns = start.elapsed().as_nanos();
                            let start = Instant::now();
                            let produced = produce(&solver, &dir);
                            let production_transfer_ns = start.elapsed().as_nanos();
                            let (mut replay_ns, mut bound_admission_replay_ns) = (None, None);
                            let (proof_bytes, diagnostic) = match produced {
                                Ok(proof) => {
                                    let start = Instant::now();
                                    let checked = replay(&clauses, variables, &proof, LIMITS);
                                    replay_ns = Some(start.elapsed().as_nanos());
                                    let start = Instant::now();
                                    let bound = replay_bound(
                                        (&handoff, &candidate, &problem),
                                        (&handoff, &candidate, &problem),
                                        &proof,
                                        LIMITS,
                                    );
                                    bound_admission_replay_ns = Some(start.elapsed().as_nanos());
                                    let outcome = checked.map_err(str::to_owned).and(bound);
                                    (Some(proof.len()), outcome.err())
                                }
                                Err(error) => (None, Some(error)),
                            };
                            let accepted = diagnostic.is_none();
                            supported += usize::from(accepted);
                            let resources =
                                std::fs::read_to_string(dir.join("proof.lrat.resources")).ok();
                            let row = serde_json::json!({
                                "attempt": attempts, "fixture": if multiple { "multiple" } else { "single" },
                                "edit": edit, "vc": vc.id.index(), "repetition": repetition,
                                "process_phase": if attempts == 0 { "process-first" } else { "repeated-process" },
                                "case_phase": if repetition == 0 { "first-for-case" } else { "repeated-for-case" },
                                "normal_admission": "Accepted", "normal_unsat": true,
                                "supported": usize::from(accepted), "unsupported_or_failed": usize::from(!accepted),
                                "diagnostic": diagnostic, "admission_encoding_inclusive_search_ns": admission_encoding_ns,
                                "same_problem_research_ns": research_ns, "export_and_write_ns": export_ns,
                                "production_transfer_inclusive_spawn_ns": production_transfer_ns,
                                "replay_only_ns": replay_ns, "bound_admission_replay_inclusive_search_ns": bound_admission_replay_ns,
                                "cnf_bytes": cnf.len(), "canonical_problem_bytes": problem.canonical_bytes().len(),
                                "proof_bytes": proof_bytes, "raw_proof_retained": proof_bytes.is_some(),
                                "resources": resources, "evidence_directory": dir,
                                "os_cache_cold": "unavailable", "resident_solver": false,
                                "exclusive_search_proof_timing": "unavailable", "c03_c04_reuse": "not evaluated",
                                "certificate_result": "private diagnostic only; normal admission still uses trusted SAT"
                            });
                            writeln!(report, "{row}").unwrap();
                            report.flush().unwrap();
                            attempts += 1;
                        }
                    }
                }
            }
            eprintln!(
                "PERF-D07 rows={attempts} supported={supported} unsupported_or_failed={} report={}",
                attempts - supported,
                run.join("measurements.jsonl").display()
            );
            assert!(
                attempts > 0 && supported > 0,
                "no genuine supported proof comparison"
            );
            assert_eq!(
                supported, attempts,
                "inspect retained unsupported/failure diagnostics"
            );
        }

        #[test]
        fn source_candidate_rup_binding_refuses_foreign_and_forged_inputs() {
            use mizar_kernel::{
                certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
                formula_evidence::{
                    FormulaEvidenceParseContext, GoalPolarity, parse_formula_evidence,
                },
            };
            use mizar_vc::kernel_evidence_handoff::{KernelFormulaSource, KernelGoalPolarity};
            let mut inputs = Vec::new();
            for (multiple, case) in [
                (false, step5c3_registration_case()),
                (true, step5c13_registration_case()),
            ] {
                let original = std::fs::read_to_string(case.source_path).unwrap();
                let renamed = original.replace("marked", "retagged").replace("X", "Value");
                for source in [&original, &renamed] {
                    let (core, _, vcs) = source_candidate_core_and_vcs(multiple, source);
                    for vc in vcs
                        .vcs()
                        .iter()
                        .filter(|vc| vc.status == VcStatus::NeedsAtp)
                    {
                        let handoff =
                            build_source_existential_kernel_handoff(&core, &vcs, vc.id).unwrap();
                        let (_, candidate) = build(
                            &core,
                            &vcs,
                            vc.id,
                            source_candidate_profile("perf-d07", ConcreteFormat::Tptp),
                            ConcreteFormat::Tptp,
                        )
                        .unwrap();
                        let problem = admitted_problem(&handoff, &candidate).unwrap();
                        inputs.push((handoff, candidate, problem));
                    }
                }
            }
            let (handoff, candidate, problem) = &inputs[0];
            let (foreign_handoff, foreign_candidate, foreign_problem) = inputs
                .iter()
                .find(|(_, c, _)| c.target_binding() != candidate.target_binding())
                .expect("distinct genuine target");
            let expected = (handoff, candidate, problem);
            for actual in [
                (foreign_handoff, candidate, problem),
                (handoff, foreign_candidate, problem),
                (handoff, candidate, foreign_problem),
            ] {
                assert!(
                    replay_bound(expected, actual, b"", LIMITS)
                        .unwrap_err()
                        .contains("binding mismatch")
                );
            }
            let wrong_target = BackendCandidateEvidence::new(
                candidate.candidate_id(),
                candidate.payload().clone(),
                foreign_candidate.target_binding().clone(),
                candidate.encoded_problem_hash(),
                candidate.provenance_hash(),
                candidate.formula_label_refs().to_vec(),
                candidate.symbol_binding_refs().to_vec(),
            )
            .unwrap();
            assert!(
                replay_bound(expected, (handoff, &wrong_target, problem), b"", LIMITS).is_err()
            );
            assert!(admitted_problem(handoff, &wrong_target).is_err());
            // A different genuine CNF, rather than a solver-provided hash, is rejected.
            let (_, _, other_cnf) = inputs
                .iter()
                .find(|(_, _, p)| dimacs(p).0 != dimacs(problem).0)
                .expect("genuine VC CNF differs");
            assert!(replay_bound(expected, (handoff, candidate, other_cnf), b"", LIMITS).is_err());
            let wrong_cnf_inputs = (handoff, candidate, other_cnf);
            assert!(
                replay_bound(wrong_cnf_inputs, wrong_cnf_inputs, b"", LIMITS)
                    .unwrap_err()
                    .contains("binding mismatch")
            );
            let target = candidate.target_binding().fingerprint();
            let profile = handoff.canonical_evidence().kernel_profile().profile_id;
            let mut context = FormulaEvidenceParseContext::v1(
                Fingerprint::new(target.algorithm_id(), target.digest().to_vec()),
                KernelProfileRecord::v1(profile, ClauseTautologyPolicy::Reject),
            );
            context.accepted_schema_versions.insert(2);
            let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload()
            else {
                unreachable!()
            };
            let mut wrong_profile = context.clone();
            wrong_profile.accepted_kernel_profiles = [KernelProfileRecord::v1(
                profile.checked_add(1).unwrap(),
                ClauseTautologyPolicy::Reject,
            )]
            .into_iter()
            .collect();
            assert!(parse_formula_evidence(bytes, &wrong_profile).is_err());
            let sources = handoff
                .canonical_evidence()
                .formula_evidence()
                .iter()
                .map(|row| (row.formula_id(), row.source().clone()))
                .collect::<Vec<_>>();
            for polarity in [false, true] {
                let mut claims = sources.clone();
                if !polarity {
                    claims[0].1 = KernelFormulaSource::LocalHypothesis {
                        local_context_id: u32::MAX,
                    };
                }
                let bytes = handoff
                    .encode_local_candidate_evidence(
                        if polarity {
                            KernelGoalPolarity::AssertTrueForConsistency
                        } else {
                            KernelGoalPolarity::AssertFalseForRefutation
                        },
                        &claims,
                        None,
                    )
                    .unwrap();
                let parsed = parse_formula_evidence(&bytes, &context).unwrap();
                assert_eq!(
                    parsed.final_goal().polarity,
                    if polarity {
                        GoalPolarity::AssertTrueForConsistency
                    } else {
                        GoalPolarity::AssertFalseForRefutation
                    }
                );
                // Both guards precede SAT encoding: missing equality instances cannot explain rejection.
                let rejection =
                    source_candidate_check_result(handoff, &bytes, candidate.target_binding())
                        .unwrap();
                assert_eq!(
                    rejection.status(),
                    mizar_kernel::checker::KernelCheckStatus::Rejected
                );
                assert!(rejection.sat_check_report().is_none());
                let forged = BackendCandidateEvidence::new(
                    candidate.candidate_id(),
                    BackendCandidatePayload::FormulaSubstitutionBytes(bytes),
                    candidate.target_binding().clone(),
                    candidate.encoded_problem_hash(),
                    candidate.provenance_hash(),
                    candidate.formula_label_refs().to_vec(),
                    candidate.symbol_binding_refs().to_vec(),
                )
                .unwrap();
                let forged_inputs = (handoff, &forged, problem);
                assert!(admitted_problem(handoff, &forged).is_err());
                assert!(replay_bound(forged_inputs, forged_inputs, b"", LIMITS).is_err());
            }
        }

        #[test]
        fn source_candidate_rup_producer_failures_never_supply_evidence() {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir()
                .join(format!("perf-d07-failure-{}-{stamp}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("input.cnf"), "p cnf 1 2\n1 0\n-1 0\n").unwrap();
            for command in ["/bin/false", "/bin/true", "/perf-d07-missing-producer"] {
                assert!(produce(std::ffi::OsStr::new(command), &dir).is_err());
            }
            let script = dir.join("unsat-without-proof");
            std::fs::write(&script, "#!/bin/sh\necho 's UNSATISFIABLE'\nexit 20\n").unwrap();
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
            assert!(produce(script.as_os_str(), &dir).is_err());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
