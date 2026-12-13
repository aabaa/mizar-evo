use crate::{
    certificate_parser::Fingerprint,
    rejection::RejectionDetail,
    sat_encoding::{EncodedSatProblem, SatClause, SatLiteral, SatVariable},
};

use super::*;

#[test]
fn unsatisfiable_problem_returns_unsat_report() {
    let result = check_sat_problem(
        &problem(vec![vec![positive(1)], vec![negative(1)]], b"unsat"),
        &SatCheckContext::v1(),
    );

    let SatCheckResult::Unsat(report) = result else {
        panic!("contradictory unit clauses must be unsat");
    };
    assert_eq!(
        report.target_vc,
        TargetVcFingerprint::from_certificate_fingerprint(&target())
    );
    assert_eq!(report.variables, 1);
    assert_eq!(report.clauses, 2);
    assert_eq!(report.literals, 2);
    assert_eq!(report.canonical_bytes, 5);
}

#[test]
fn satisfiable_problem_returns_sat_without_acceptance_material() {
    let result = check_sat_problem(
        &problem(vec![vec![positive(1), positive(2)]], b"sat"),
        &SatCheckContext::v1(),
    );

    let SatCheckResult::Sat(report) = result else {
        panic!("single disjunctive clause must be satisfiable");
    };
    assert_eq!(report.variables, 2);
    assert_eq!(report.clauses, 1);
    assert_eq!(report.literals, 2);
    assert_eq!(report.canonical_bytes, 3);
}

#[test]
fn repeated_checks_are_deterministic() {
    let encoded = problem(vec![vec![positive(1)], vec![negative(1)]], b"repeat");

    let first = check_sat_problem(&encoded, &SatCheckContext::v1());
    let second = check_sat_problem(&encoded, &SatCheckContext::v1());

    assert_eq!(first, second);
    assert!(first.is_unsat());
}

#[test]
fn input_limits_reject_before_solver_construction() {
    let encoded = problem(vec![vec![positive(1), positive(2)]], b"canonical");
    let cases = [
        (
            SatCheckLimits {
                max_variables: 1,
                ..SatCheckLimits::default()
            },
            "sat_checker.variables",
        ),
        (
            SatCheckLimits {
                max_clauses: 0,
                ..SatCheckLimits::default()
            },
            "sat_checker.clauses",
        ),
        (
            SatCheckLimits {
                max_literals: 1,
                ..SatCheckLimits::default()
            },
            "sat_checker.literals",
        ),
        (
            SatCheckLimits {
                max_literals_per_clause: 1,
                ..SatCheckLimits::default()
            },
            "sat_checker.clause_width",
        ),
        (
            SatCheckLimits {
                max_canonical_bytes: 1,
                ..SatCheckLimits::default()
            },
            "sat_checker.canonical_bytes",
        ),
    ];

    for (limits, field_path) in cases {
        assert_rejected(
            check_sat_problem(&encoded, &SatCheckContext::v1().with_limits(limits)),
            RejectionDetail::ResourceExhaustion,
            field_path,
        );
    }
}

#[test]
fn unsupported_step_budgets_reject_without_solver_hook_accounting() {
    let encoded = problem(vec![vec![positive(1)]], b"budget");
    for limits in [
        SatCheckLimits {
            max_conflicts: Some(1),
            ..SatCheckLimits::default()
        },
        SatCheckLimits {
            max_propagations: Some(1),
            ..SatCheckLimits::default()
        },
    ] {
        assert_rejected(
            check_sat_problem(&encoded, &SatCheckContext::v1().with_limits(limits)),
            RejectionDetail::ResourceExhaustion,
            "sat_checker.unsupported_step_budget",
        );
    }
}

#[test]
fn unsupported_clause_shapes_reject_as_invalid_refutation() {
    let cases = [
        (problem(vec![Vec::new()], b"empty"), "sat_checker.clause"),
        (
            problem(vec![vec![SatLiteral::positive(SatVariable(0))]], b"zero"),
            "sat_checker.literal_variable",
        ),
    ];

    for (encoded, field_path) in cases {
        assert_rejected(
            check_sat_problem(&encoded, &SatCheckContext::v1()),
            RejectionDetail::InvalidSatRefutation,
            field_path,
        );
    }
}

#[test]
fn solver_options_are_pinned_to_audited_defaults() {
    let options = pinned_solver_options();

    assert!(options.check());
    assert_eq!(options.var_decay, 0.95);
    assert_eq!(options.clause_decay, 0.999);
    assert_eq!(options.random_var_freq, 0.0);
    assert_eq!(options.random_seed, 91648253.0);
    assert!(options.luby_restart);
    assert_eq!(options.ccmin_mode, 2);
    assert_eq!(options.phase_saving, 2);
    assert!(!options.rnd_pol);
    assert!(!options.rnd_init_act);
    assert_eq!(options.garbage_frac, 0.20);
    assert_eq!(options.min_learnts_lim, 0);
    assert_eq!(options.restart_first, 100);
    assert_eq!(options.restart_inc, 2.0);
    assert_eq!(options.learntsize_factor, 1.0 / 3.0);
    assert_eq!(options.learntsize_inc, 1.1);
}

fn problem(clauses: Vec<Vec<SatLiteral>>, canonical_bytes: &[u8]) -> EncodedSatProblem {
    EncodedSatProblem::from_test_parts(
        target(),
        Vec::new(),
        clauses
            .into_iter()
            .map(|literals| SatClause { literals })
            .collect(),
        canonical_bytes.to_vec(),
    )
}

fn positive(variable: u32) -> SatLiteral {
    SatLiteral::positive(SatVariable(variable))
}

fn negative(variable: u32) -> SatLiteral {
    SatLiteral::negative(SatVariable(variable))
}

fn target() -> Fingerprint {
    Fingerprint::new(9, b"target".to_vec())
}

fn assert_rejected(result: SatCheckResult, detail: RejectionDetail, field_path: &'static str) {
    let SatCheckResult::Rejected(rejection) = result else {
        panic!("expected rejection");
    };
    assert_eq!(rejection.detail(), detail);
    assert_eq!(rejection.location().field_path, Some(field_path));
}

#[test]
fn lrat_accepts_ordered_multistep_rup_and_deletion() {
    let encoded = problem(
        vec![
            vec![positive(1)],
            vec![negative(1), positive(2)],
            vec![negative(2)],
        ],
        b"lrat",
    );
    let proof = b"4 2 0 2 1 0\n4 d 2 0\n5 0 4 3 0\n";

    assert_eq!(check_lrat(&encoded, proof), Ok(()));
}

#[test]
fn lrat_rejects_rup_and_format_mutations() {
    let encoded = problem(
        vec![
            vec![positive(1)],
            vec![negative(1), positive(2)],
            vec![negative(2)],
        ],
        b"lrat",
    );
    let mutations: &[&[u8]] = &[
        b"4 2 2 1 0\n",                      // missing clause terminator and hints
        b"4 2 0 2 1\n",                      // missing hint terminator
        b"4 2 0 3 0\n",                      // satisfied hint
        b"4 2 0 2 0\n",                      // no conflict
        b"4 0 2 1 3 0\n",                    // first hint is non-unit
        b"4 0 1 -2 3 0\n",                   // negative LRAT hint
        b"4 2 -2 0 2 1 0\n",                 // complementary addition literals
        b"4 2 2 0 2 1 0\n",                  // duplicate addition literal
        b"4 3 0 2 1 0\n",                    // extension variable
        b"04 0 1 2 3 0\n",                   // noncanonical ID
        b"+4 0 1 2 3 0\n",                   // signed positive ID
        b"18446744073709551616 0 1 2 3 0\n", // ID overflow
        b"4 0 1 2 3 0 trailing\n",           // trailing token after proof record
        b"4 2 0 2 1 0 4 d 2 0\n5 0 4 3 0\n", // second record on same line
        b"4 2 0 2 1 0\n\n5 0 4 3 0\n",       // blank record
        b"4 2 0 2 1 0\n5 1 0 4 3 0\n",       // complete EOF with no checked empty clause
    ];

    for mutation in mutations {
        assert!(
            check_lrat(&encoded, mutation).is_err(),
            "accepted {mutation:?}"
        );
    }
    let empty_original = problem(vec![Vec::new(), vec![positive(1)]], b"lrat");
    assert!(check_lrat(&empty_original, b"3 0 1 2 0\n").is_err());
    assert_eq!(check_lrat(&encoded, b"4 2 0 2 1 0\n"), Err(INVALID_LRAT));
}

#[test]
fn lrat_requires_a_checked_empty_addition_even_for_contradictory_input() {
    let encoded = problem(vec![vec![positive(1)], vec![negative(1)]], b"lrat");

    assert!(check_lrat(&encoded, b"").is_err());
    for invalid in [
        b"3 0 1 2 0\x00".as_slice(),
        b"3 0 1 2 1 0",
        b"3 0 1 2 0\n4 0 3 0\xff",
        b"3 0 3 0",
        b"3 0 4 0",
    ] {
        assert!(check_lrat(&encoded, invalid).is_err());
    }
    let early = problem(
        vec![vec![positive(1)], vec![negative(1)], vec![positive(3)]],
        b"early",
    );
    assert_eq!(check_lrat(&early, b"4 0 1 2 0"), Ok(()));
    assert!(check_lrat(&early, b"3 0 1 2 0").is_err());
    assert!(check_lrat(&early, b"4 2 0 1 2 0\n5 0 1 2 0").is_err());
    assert_eq!(check_lrat(&encoded, b"3 0 1 2 0\n"), Ok(()));
    assert!(check_lrat(&encoded, b"3 0 1 2 0\n4 1 0").is_err());
}

#[test]
fn lrat_rejects_unknown_deleted_and_invalid_deletion_references() {
    let encoded = problem(
        vec![
            vec![positive(1)],
            vec![negative(1), positive(2)],
            vec![negative(2)],
        ],
        b"lrat",
    );
    let mutations: &[&[u8]] = &[
        b"4 2 0 99 0\n5 0 4 3 0\n",             // unknown hint
        b"4 2 0 2 1 0\n4 d 2 0\n5 0 1 2 3 0\n", // deleted hint
        b"4 2 0 2 1 0\n3 d 2 0\n5 0 4 3 0\n",   // stale anchor
        b"4 2 0 2 1 0\n5 d 2 0\n5 0 4 3 0\n",   // future anchor
        b"4 2 0 2 1 0\n4 d 2 2 0\n5 0 4 3 0\n", // repeated deletion
        b"4 2 0 2 1 0\n4 d 0\n5 0 4 3 0\n",     // empty deletion
        b"4 2 0 2 1 0\n4 d 99 0\n5 0 4 3 0\n",  // unknown deletion
        b"4 0 1 2 3 0\n4 d 4 0\n4 0 1 2 3 0\n", // reuse after deletion
    ];

    for mutation in mutations {
        assert!(
            check_lrat(&encoded, mutation).is_err(),
            "accepted {mutation:?}"
        );
    }
}

#[test]
fn lrat_resource_limits_cover_below_exact_and_above_boundaries() {
    let contradiction = problem(vec![vec![positive(1)], vec![negative(1)]], b"lrat");
    // Deleting the first original does not refund slots for the next addition.
    let proof = b"3 0 1 2 0\n3 d 1 0\n5000000 1 0 3 0\n";
    macro_rules! boundary {
        ($field:ident, $exact:expr) => {
            for limit in [$exact - 1, $exact, $exact + 1] {
                let limits = LratLimits {
                    $field: limit,
                    ..LratLimits::default()
                };
                let expected = if limit < $exact {
                    Err(LRAT_LIMIT)
                } else {
                    Ok(())
                };
                assert_eq!(
                    check_lrat_with_limits(&contradiction, proof, limits),
                    expected,
                    "{} = {limit}",
                    stringify!($field)
                );
            }
        };
    }
    boundary!(max_bytes, proof.len());
    boundary!(max_tokens, 14);
    boundary!(max_records, 3);
    boundary!(max_id, 5_000_000);
    boundary!(max_variables, 1);
    boundary!(max_clauses, 4);
    boundary!(max_literals, 3);
    boundary!(max_clause_literals, 1);
    boundary!(max_hints, 3);
    boundary!(max_work, 11);
    assert_eq!(
        check_lrat(&contradiction, b"5000001 0 1 2 0\n"),
        Err(LRAT_LIMIT)
    );
}
