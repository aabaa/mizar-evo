use super::super::tests::write_mock_script;
use super::*;
use crate::problem::*;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

fn fixture() -> AtpProblemParts {
    let a = AtpTerm::Function {
        function: AtpSymbolName::new("a"),
        arguments: vec![],
    };
    let declarations = [
        (1, AtpDeclarationKind::Predicate, "p", 0),
        (2, AtpDeclarationKind::Function, "a", 0),
        (3, AtpDeclarationKind::Function, "f", 1),
        (4, AtpDeclarationKind::GeneratedBinder, "x", 0),
    ];
    AtpProblemParts {
        vc_id: mizar_vc::vc_ir::VcId::new(4),
        target_binding: AtpTargetBinding::new(
            AtpFingerprint::new(4, b"model-target".to_vec()).unwrap(),
            AtpSourceBinding::new("goal:4"),
        )
        .unwrap(),
        logic_profile: LogicProfile::try_new(
            "model-fixture",
            LogicFragment::SmtLibUninterpreted,
            EqualitySupport::Supported,
            QuantifierPolicy::FirstOrder,
            SoftTypeStrategy::GuardPredicates,
            NativePropertySupport::Unsupported,
            BTreeSet::from([ConcreteFormat::SmtLib]),
        )
        .unwrap(),
        expected_result: ExpectedBackendResult::Unsat,
        declarations: declarations
            .iter()
            .map(|(id, kind, name, arity)| {
                AtpDeclaration::new(
                    AtpDeclarationId::new(*id),
                    *kind,
                    *name,
                    *arity,
                    AtpProvenanceId::new(1),
                )
            })
            .collect(),
        axioms: vec![
            AtpFormula::new(
                AtpFormulaId::new(1),
                AtpFormulaTree::Atom(AtpAtom::new("p", vec![])),
                AtpProvenanceId::new(1),
            ),
            AtpFormula::new(
                AtpFormulaId::new(2),
                AtpFormulaTree::And(vec![
                    AtpFormulaTree::Equality {
                        left: a.clone(),
                        right: a,
                    },
                    AtpFormulaTree::Forall {
                        binders: vec![AtpBinder::new("x", None)],
                        body: Box::new(AtpFormulaTree::Equality {
                            left: AtpTerm::Variable(AtpSymbolName::new("x")),
                            right: AtpTerm::Variable(AtpSymbolName::new("x")),
                        }),
                    },
                ]),
                AtpProvenanceId::new(1),
            ),
        ],
        conjecture: AtpFormula::new(
            AtpFormulaId::new(3),
            AtpFormulaTree::False,
            AtpProvenanceId::new(1),
        ),
        type_context: AtpTypeContext::new(vec![AtpTypeGuard::new(
            AtpTypeGuardId::new(1),
            AtpFormulaTree::Atom(AtpAtom::new("p", vec![])),
            AtpProvenanceId::new(1),
        )]),
        properties: vec![],
        symbol_map: declarations
            .iter()
            .map(|(_, kind, name, _)| {
                let binding = AtpSourceBinding::new(format!("source:{name}"));
                AtpSymbolMapEntry::new(
                    *name,
                    if *kind == AtpDeclarationKind::GeneratedBinder {
                        AtpSymbolSource::GeneratedBinder(binding)
                    } else {
                        AtpSymbolSource::MizarSymbol(binding)
                    },
                )
            })
            .collect(),
        provenance: vec![AtpProvenance::new(
            AtpProvenanceId::new(1),
            AtpSourceRef::CitedPremise(AtpSourceBinding::new("premise:4")),
            AtpPayload::new("resolved source premise"),
        )],
        diagnostics: vec![],
    }
}

fn pinned_path(test: &str) -> Option<PathBuf> {
    let explicit = std::env::var_os("MIZAR_CVC5_1_1_2");
    let path = explicit.clone().map(PathBuf::from).unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tools/provers/cvc5-1.1.2/cvc5")
    });
    match path.canonicalize() {
        Ok(path) => Some(path),
        Err(error) if explicit.is_none() && error.kind() == std::io::ErrorKind::NotFound => {
            use std::io::Write;
            writeln!(
                std::io::stderr(),
                "SKIP {test}: provisioned CVC5 1.1.2 is absent at {}: {error}",
                path.display()
            )
            .expect("report CVC5 skip reason");
            None
        }
        Err(error) => panic!("cannot resolve pinned CVC5 at {}: {error}", path.display()),
    }
}

#[test]
fn genuine_sat_values_keep_source_identity_and_explicit_missing_bindings() {
    let Some(path) = pinned_path("genuine_sat_values") else {
        return;
    };
    let problem = AtpProblem::try_new(fixture()).unwrap();
    let outcome = produce_cvc5_model(
        &path,
        &problem,
        problem.target_binding(),
        BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(5)),
    )
    .unwrap();
    let SmtModelOutcome::Sat(model) = outcome else {
        panic!("expected genuine SAT model, got {outcome:?}");
    };
    assert_eq!(model.problem().problem_id(), problem.problem_id());
    assert_eq!(model.problem().target_binding(), problem.target_binding());
    assert_eq!(model.problem().symbol_map(), problem.symbol_map());
    assert_eq!(model.problem().provenance(), problem.provenance());
    assert_eq!(model.validation(), SmtModelValidation::Unvalidated);
    assert_eq!(model.values().len(), 4);
    assert_eq!(
        model.values()[&AtpSymbolName::new("p")],
        Some(SmtModelValue::Bool(true))
    );
    assert!(matches!(
        &model.values()[&AtpSymbolName::new("a")],
        Some(SmtModelValue::UniverseElement(value)) if !value.is_empty()
    ));
    for symbol in ["f", "x"] {
        assert_eq!(model.values()[&AtpSymbolName::new(symbol)], None);
    }
}

#[test]
fn genuine_unsat_has_no_model_or_proof_payload() {
    let Some(path) = pinned_path("genuine_unsat") else {
        return;
    };
    let mut parts = fixture();
    parts.conjecture = AtpFormula::new(
        AtpFormulaId::new(3),
        AtpFormulaTree::True,
        AtpProvenanceId::new(1),
    );
    let problem = AtpProblem::try_new(parts).unwrap();
    assert_eq!(
        produce_cvc5_model(
            &path,
            &problem,
            problem.target_binding(),
            BackendResourceLimits::new()
        )
        .unwrap(),
        SmtModelOutcome::Unsat
    );
}

#[test]
fn quantified_unknown_and_bounded_genuine_solver_timeout_are_distinct() {
    let Some(path) = pinned_path("genuine_unknown_and_timeout") else {
        return;
    };
    let mut parts = fixture();
    parts.axioms = vec![AtpFormula::new(
        AtpFormulaId::new(1),
        AtpFormulaTree::Forall {
            binders: vec![AtpBinder::new("x", None)],
            body: Box::new(AtpFormulaTree::Not(Box::new(AtpFormulaTree::Equality {
                left: AtpTerm::Function {
                    function: AtpSymbolName::new("f"),
                    arguments: vec![AtpTerm::Variable(AtpSymbolName::new("x"))],
                },
                right: AtpTerm::Variable(AtpSymbolName::new("x")),
            }))),
        },
        AtpProvenanceId::new(1),
    )];
    let problem = AtpProblem::try_new(parts).unwrap();
    assert_eq!(
        produce_cvc5_model(
            &path,
            &problem,
            problem.target_binding(),
            BackendResourceLimits::new()
        )
        .unwrap(),
        SmtModelOutcome::Unknown
    );

    // Twenty pigeons in nineteen holes gives the genuine solver bounded work.
    let mut parts = fixture();
    let mut constraints = vec![];
    for pigeon in 0..20 {
        let mut row = vec![];
        for hole in 0..19 {
            let name = format!("p_{pigeon}_{hole}");
            parts.declarations.push(AtpDeclaration::new(
                AtpDeclarationId::new(5 + pigeon * 19 + hole),
                AtpDeclarationKind::Predicate,
                name.clone(),
                0,
                AtpProvenanceId::new(1),
            ));
            parts.symbol_map.push(AtpSymbolMapEntry::new(
                name.clone(),
                AtpSymbolSource::MizarSymbol(AtpSourceBinding::new(name.clone())),
            ));
            let atom = AtpFormulaTree::Atom(AtpAtom::new(name, vec![]));
            row.push(atom.clone());
            for other in 0..pigeon {
                constraints.push(AtpFormulaTree::Not(Box::new(AtpFormulaTree::And(vec![
                    atom.clone(),
                    AtpFormulaTree::Atom(AtpAtom::new(format!("p_{other}_{hole}"), vec![])),
                ]))));
            }
        }
        constraints.push(AtpFormulaTree::Or(row));
    }
    parts.axioms = vec![AtpFormula::new(
        AtpFormulaId::new(1),
        AtpFormulaTree::And(constraints),
        AtpProvenanceId::new(1),
    )];
    let problem = AtpProblem::try_new(parts).unwrap();
    assert_eq!(
        produce_cvc5_model(
            &path,
            &problem,
            problem.target_binding(),
            BackendResourceLimits::new().with_wall_timeout(Duration::from_millis(100)),
        )
        .unwrap(),
        SmtModelOutcome::Timeout
    );

    let dir = ScriptDir::new();
    let second_unknown = dir.executable(
        "second-unknown",
        "if [ \"$1\" = --version ]; then printf 'This is cvc5 version 1.1.2\\n';\nelse input=$(/bin/cat); case \"$input\" in *produce-models*) printf 'unknown\\n';; *) printf 'sat\\n';; esac; fi",
    );
    assert_eq!(
        produce_cvc5_model(
            &second_unknown,
            &problem,
            problem.target_binding(),
            BackendResourceLimits::new()
        )
        .unwrap(),
        SmtModelOutcome::Unknown
    );
}

#[test]
fn malformed_values_truncated_capture_and_wrong_version_fail_closed() {
    let queries = BTreeMap::from([
        (
            "p".to_owned(),
            (AtpSymbolName::new("p"), AtpDeclarationKind::Predicate),
        ),
        (
            "a".to_owned(),
            (AtpSymbolName::new("a"), AtpDeclarationKind::Function),
        ),
    ]);
    for malformed in [
        "sat\n((p true) (a (as @mizar_universe_0 mizar_universe))",
        "sat\n((p true))",
        "sat\n((p true) (p false))",
        "sat\n((p true) (foreign (as @mizar_universe_0 mizar_universe)))",
        "sat\n((p 1) (a (as @mizar_universe_0 mizar_universe)))",
        "sat\n((p true) (a (as @mizar_universe_0 Other)))",
        "sat\n((p true) (a (as @mizar_universe_0 mizar_universe))) trailing",
        "unsat\n((p true) (a (as @mizar_universe_0 mizar_universe)))",
    ] {
        assert!(
            decode_values(malformed, &queries).is_err(),
            "accepted {malformed}"
        );
    }
    let dir = ScriptDir::new();
    let truncated = dir.executable(
        "truncated",
        "if [ \"$1\" = --version ]; then printf 'This is cvc5 version 1.1.2\\n';\nelse input=$(/bin/cat); case \"$input\" in *produce-models*) printf 'sat\\n((p true) (a (as @mizar_universe_0 mizar_universe)))\\n';; *) printf 'sat\\n';; esac; fi",
    );
    let problem = AtpProblem::try_new(fixture()).unwrap();
    let error = produce_cvc5_model(
        &truncated,
        &problem,
        problem.target_binding(),
        BackendResourceLimits::new().with_stdout_limit(32),
    )
    .unwrap_err();
    assert!(error.contains("complete output"), "{error}");
    let wrong_version = dir.0.join("wrong-version");
    write_mock_script(
        &wrong_version,
        "#!/bin/sh\n[ \"$1\" = --version ] || exit 99\nprintf 'This is cvc5 version 1.2.0\\n' | /usr/bin/tee \"$0.reply\"\n",
        0o700,
    );
    assert!(
        produce_cvc5_model(
            &wrong_version,
            &problem,
            problem.target_binding(),
            BackendResourceLimits::new()
        )
        .unwrap_err()
        .contains("1.1.2 probe")
    );
    assert_eq!(
        std::fs::read_to_string(dir.0.join("wrong-version.reply")).expect("probe must run"),
        "This is cvc5 version 1.2.0\n"
    );
}

#[test]
fn wrong_target_refuses_execution_and_pruned_sat_keeps_distinct_identity() {
    let dir = ScriptDir::new();
    let executable = dir.executable("must-not-run", "exit 99");
    let mut parts = fixture();
    parts.axioms.push(AtpFormula::new(
        AtpFormulaId::new(4),
        AtpFormulaTree::False,
        AtpProvenanceId::new(1),
    ));
    let original = AtpProblem::try_new(parts).unwrap();
    let wrong = AtpTargetBinding::new(
        AtpFingerprint::new(4, b"another-target".to_vec()).unwrap(),
        AtpSourceBinding::new("goal:another"),
    )
    .unwrap();
    assert!(
        produce_cvc5_model(&executable, &original, &wrong, BackendResourceLimits::new())
            .unwrap_err()
            .contains("exact target")
    );
    assert!(!dir.0.join("executed").exists());
    let Some(path) = pinned_path("pruned_sat") else {
        return;
    };
    assert_eq!(
        produce_cvc5_model(
            &path,
            &original,
            original.target_binding(),
            BackendResourceLimits::new()
        )
        .unwrap(),
        SmtModelOutcome::Unsat
    );
    // A separate complete input, never a budget-driven retry of the UNSAT job.
    let alternative = AtpProblem::try_new(fixture()).unwrap();
    assert_ne!(alternative.problem_id(), original.problem_id());
    let SmtModelOutcome::Sat(model) = produce_cvc5_model(
        &path,
        &alternative,
        alternative.target_binding(),
        BackendResourceLimits::new(),
    )
    .unwrap() else {
        panic!("expected alternative SAT");
    };
    assert_eq!(model.problem().problem_id(), alternative.problem_id());
    assert_eq!(model.problem().target_binding(), original.target_binding());
    assert_eq!(model.validation(), SmtModelValidation::Unvalidated);
}

#[test]
fn unsupported_profiles_and_native_properties_refuse_before_execution() {
    let dir = ScriptDir::new();
    let executable = dir.executable("must-not-run", "exit 99");
    for native in [false, true] {
        let mut parts = fixture();
        parts.logic_profile = LogicProfile::try_new(
            "unsupported-fixture",
            if native {
                LogicFragment::SmtLibUninterpreted
            } else {
                LogicFragment::Fof
            },
            EqualitySupport::Supported,
            QuantifierPolicy::FirstOrder,
            SoftTypeStrategy::GuardPredicates,
            if native {
                NativePropertySupport::Supported
            } else {
                NativePropertySupport::Unsupported
            },
            BTreeSet::from([ConcreteFormat::SmtLib]),
        )
        .unwrap();
        if native {
            parts.properties.push(EncodedProperty::native_declaration(
                AtpPropertyId::new(1),
                "p",
                AtpDeclarationId::new(1),
                AtpProvenanceId::new(1),
            ));
        }
        let problem = AtpProblem::try_new(parts).unwrap();
        let before = problem.clone();
        assert!(encode_smtlib(&problem, SmtLibDialect::Uninterpreted).is_err());
        assert!(
            produce_cvc5_model(
                &executable,
                &problem,
                problem.target_binding(),
                BackendResourceLimits::new()
            )
            .is_err()
        );
        assert_eq!(problem, before);
        assert!(!dir.0.join("executed").exists());
    }
}

struct ScriptDir(PathBuf);

#[test]
fn genuine_batch_sat_preserves_target_and_model_shape() {
    let Some(path) = pinned_path("genuine_batch_sat") else {
        return;
    };
    let problem = AtpProblem::try_new(fixture()).unwrap();
    let outcomes = produce_cvc5_models(
        &path,
        &[(&problem, problem.target_binding())],
        BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(5)),
        BackendCancellationToken::new(),
    )
    .unwrap();
    let [SmtModelOutcome::Sat(model)] = outcomes.as_slice() else {
        panic!("expected genuine batch SAT model, got {outcomes:?}");
    };
    assert_eq!(model.problem(), &problem);
    assert_eq!(model.validation(), SmtModelValidation::Unvalidated);
    assert_eq!(
        model.values()[&AtpSymbolName::new("p")],
        Some(SmtModelValue::Bool(true))
    );
    assert!(matches!(
        &model.values()[&AtpSymbolName::new("a")],
        Some(SmtModelValue::UniverseElement(value)) if !value.is_empty()
    ));

    let problems = (0..3)
        .map(|index| {
            let mut parts = batch_fixture(index);
            parts.axioms.remove(0);
            let atom = AtpFormulaTree::Atom(AtpAtom::new("p", vec![]));
            parts.type_context = AtpTypeContext::new(vec![AtpTypeGuard::new(
                AtpTypeGuardId::new(1),
                if index == 2 {
                    AtpFormulaTree::Not(Box::new(atom))
                } else {
                    atom
                },
                AtpProvenanceId::new(1),
            )]);
            parts.properties = vec![EncodedProperty::axiom(
                AtpPropertyId::new(1),
                "p",
                parts.type_context.guards()[0].formula().clone(),
                AtpProvenanceId::new(1),
            )];
            if index == 1 {
                parts.conjecture = AtpFormula::new(
                    AtpFormulaId::new(3),
                    AtpFormulaTree::True,
                    AtpProvenanceId::new(1),
                );
            }
            AtpProblem::try_new(parts).unwrap()
        })
        .collect::<Vec<_>>();
    let batched = run_batch(&path, &problems);
    for (index, (problem, outcome)) in problems.iter().zip(&batched).enumerate() {
        let isolated = produce_cvc5_model(
            &path,
            problem,
            problem.target_binding(),
            BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(2)),
        )
        .unwrap();
        if index == 1 {
            assert_eq!(outcome, &SmtModelOutcome::Unsat);
            assert_eq!(isolated, SmtModelOutcome::Unsat);
        } else {
            assert_sat_shape(outcome, problem, index == 0);
            assert_sat_shape(&isolated, problem, index == 0);
        }
    }
}

fn batch_fixture(index: usize) -> AtpProblemParts {
    let mut parts = fixture();
    parts.vc_id = mizar_vc::vc_ir::VcId::new(index);
    parts.target_binding = AtpTargetBinding::new(
        AtpFingerprint::new(4, format!("batch-target:{index}").into_bytes()).unwrap(),
        AtpSourceBinding::new(format!("goal:batch:{index}")),
    )
    .unwrap();
    parts
}

fn assert_sat_shape(outcome: &SmtModelOutcome, problem: &AtpProblem, predicate: bool) {
    let SmtModelOutcome::Sat(model) = outcome else {
        panic!("expected SAT model, got {outcome:?}");
    };
    assert_eq!(model.problem(), problem);
    assert_eq!(model.validation(), SmtModelValidation::Unvalidated);
    assert_eq!(
        model.values()[&AtpSymbolName::new("p")],
        Some(SmtModelValue::Bool(predicate))
    );
    assert!(matches!(
        &model.values()[&AtpSymbolName::new("a")],
        Some(SmtModelValue::UniverseElement(value)) if !value.is_empty()
    ));
    for symbol in ["f", "x"] {
        assert_eq!(model.values()[&AtpSymbolName::new(symbol)], None);
    }
}

fn run_batch(path: &Path, problems: &[AtpProblem]) -> Vec<SmtModelOutcome> {
    let requests = problems
        .iter()
        .map(|problem| (problem, problem.target_binding()))
        .collect::<Vec<_>>();
    let outcomes = produce_cvc5_models(
        path,
        &requests,
        BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(2)),
        BackendCancellationToken::new(),
    )
    .unwrap();
    assert_eq!(outcomes.len(), problems.len());
    outcomes
}

fn logged_solver(dir: &ScriptDir, real: &Path, transform: &str) -> PathBuf {
    dir.executable(
        "logged-cvc5",
        &format!(
            r#"if [ "$1" = --version ]; then exec '{}' "$@"; fi
input=$(/bin/cat)
printf 'START\n%s\n' "$input" >> '{}'/inputs
case " $* " in
  *' --incremental '*) printf '%s\n' "$input" | '{}' "$@" | {} ;;
  *) printf '%s\n' "$input" | '{}' "$@" ;;
esac"#,
            real.display(),
            dir.0.display(),
            real.display(),
            transform,
            real.display(),
        ),
    )
}

#[test]
fn batch_context_boundaries_and_sixteen_target_cap_rebuild_in_order() {
    let Some(real) = pinned_path("batch_boundaries") else {
        return;
    };
    for change in 0..7 {
        let dir = ScriptDir::new();
        let path = logged_solver(&dir, &real, "/bin/cat");
        let first = AtpProblem::try_new(batch_fixture(0)).unwrap();
        let mut changed = batch_fixture(1);
        match change {
            0 => {
                changed.declarations.push(AtpDeclaration::new(
                    AtpDeclarationId::new(5),
                    AtpDeclarationKind::Predicate,
                    "q",
                    0,
                    AtpProvenanceId::new(1),
                ));
                changed.symbol_map.push(AtpSymbolMapEntry::new(
                    "q",
                    AtpSymbolSource::MizarSymbol(AtpSourceBinding::new("source:q")),
                ));
            }
            1 => changed.axioms.push(AtpFormula::new(
                AtpFormulaId::new(4),
                AtpFormulaTree::True,
                AtpProvenanceId::new(1),
            )),
            2 => {
                changed.symbol_map[0] = AtpSymbolMapEntry::new(
                    "p",
                    AtpSymbolSource::MizarSymbol(AtpSourceBinding::new("edited:p")),
                );
            }
            3 => {
                changed.provenance[0] = AtpProvenance::new(
                    AtpProvenanceId::new(1),
                    AtpSourceRef::CitedPremise(AtpSourceBinding::new("edited:premise")),
                    AtpPayload::new("edited premise"),
                )
            }
            4 => {
                changed.logic_profile = LogicProfile::try_new(
                    "edited-profile",
                    LogicFragment::SmtLibUninterpreted,
                    EqualitySupport::Supported,
                    QuantifierPolicy::FirstOrder,
                    SoftTypeStrategy::GuardPredicates,
                    NativePropertySupport::Unsupported,
                    BTreeSet::from([ConcreteFormat::SmtLib]),
                )
                .unwrap()
            }
            5 => changed.target_binding = first.target_binding().clone(),
            6 => {}
            _ => unreachable!(),
        }
        let problems = vec![first, AtpProblem::try_new(changed).unwrap()];
        let outcomes = run_batch(&path, &problems);
        for (outcome, problem) in outcomes.iter().zip(&problems) {
            assert_sat_shape(outcome, problem, true);
        }
        let inputs = std::fs::read_to_string(dir.0.join("inputs")).unwrap();
        let expected = if change == 6 { 2 } else { 4 };
        assert_eq!(
            inputs.lines().filter(|line| *line == "START").count(),
            expected,
            "change {change}"
        );
    }
    let dir = ScriptDir::new();
    let path = logged_solver(&dir, &real, "/bin/cat");
    let problems = (0..17)
        .map(|index| AtpProblem::try_new(batch_fixture(index)).unwrap())
        .collect::<Vec<_>>();
    let outcomes = run_batch(&path, &problems);
    for (outcome, problem) in outcomes.iter().zip(&problems) {
        assert_sat_shape(outcome, problem, true);
    }
    let inputs = std::fs::read_to_string(dir.0.join("inputs")).unwrap();
    let groups = inputs.split("START\n").skip(1).collect::<Vec<_>>();
    assert_eq!(groups.len(), 4);
    for (group, expected) in groups.iter().zip([16, 16, 1, 1]) {
        assert_eq!(group.matches("(check-sat)").count(), expected);
        assert_eq!(group.matches("(declare-sort mizar_universe 0)").count(), 1);
    }
}

#[test]
fn batch_cancellation_timeout_and_required_limits_bound_children() {
    let problem = AtpProblem::try_new(batch_fixture(0)).unwrap();
    let requests = [(&problem, problem.target_binding())];
    let dir = ScriptDir::new();
    let slow = dir.0.join("slow");
    // Record the direct child before doing any work. Forking touch here can
    // consume the probe budget and leave a grandchild behind on timeout.
    write_mock_script(
        &slow,
        r#"#!/bin/sh
cd "${0%/*}" || exit 1
printf '%s %s\n' "$$" "$*" >> executed
if [ "$1" = --version ]; then
    if [ -f stall-probe ] && [ ! -f stalled ]; then
        : > stalled
        exec /bin/sleep 30
    fi
    printf 'This is cvc5 version 1.1.2\n'
    exit 0
fi
if [ -f force-fallback ] && [ "$2" = --incremental ]; then
    printf 'malformed\n'
    exit 0
fi
exec /bin/sleep 30
"#,
        0o700,
    );
    let cancelled = BackendCancellationToken::new();
    cancelled.cancel();
    assert!(
        produce_cvc5_models(&slow, &requests, BackendResourceLimits::new(), cancelled).is_err()
    );
    assert!(!dir.0.join("executed").exists());
    let required = BackendResourceLimits::new()
        .with_unsupported_platform_limit("memory", super::super::BackendLimitRequirement::Required)
        .unwrap();
    assert!(
        produce_cvc5_models(&slow, &requests, required, BackendCancellationToken::new()).is_err()
    );
    assert!(!dir.0.join("executed").exists());

    let probe = "--version";
    let batch = "--lang=smt2 --incremental";
    let isolated = "--lang=smt2";
    let executed = dir.0.join("executed");
    let assert_reaped = |expected: &[&str]| {
        let log = std::fs::read_to_string(&executed).unwrap();
        let mut calls = Vec::new();
        for line in log.lines() {
            let (pid, args) = line.split_once(' ').unwrap();
            calls.push(args);
            let alive = std::process::Command::new("/bin/kill")
                .args(["-0", pid])
                .stderr(std::process::Stdio::null())
                .status()
                .unwrap();
            assert!(!alive.success(), "child {pid} ({args}) was not reaped");
        }
        assert_eq!(calls, expected);
        std::fs::remove_file(&executed).unwrap();
    };
    for target in [batch, isolated] {
        if target == isolated {
            std::fs::write(dir.0.join("force-fallback"), "").unwrap();
        }
        let cancellation = BackendCancellationToken::new();
        let signal = cancellation.clone();
        let log = executed.clone();
        let canceller = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while !std::fs::read_to_string(&log).is_ok_and(|text| {
                text.lines()
                    .any(|line| line.split_once(' ').is_some_and(|(_, args)| args == target))
            }) {
                assert!(std::time::Instant::now() < deadline, "child never started");
                std::thread::sleep(Duration::from_millis(5));
            }
            signal.cancel();
        });
        assert!(
            produce_cvc5_models(
                &slow,
                &[requests[0], requests[0]],
                BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(5)),
                cancellation,
            )
            .is_err()
        );
        canceller.join().unwrap();
        if target == batch {
            assert_reaped(&[probe, batch]);
        } else {
            assert_reaped(&[probe, batch, probe, isolated]);
        }
    }
    std::fs::remove_file(dir.0.join("force-fallback")).unwrap();

    // Allow startup under tracing. Stall either the batch solve or its
    // probe, then require exactly one fresh, bounded isolated solve.
    for stall_probe in [false, true] {
        if stall_probe {
            std::fs::write(dir.0.join("stall-probe"), "").unwrap();
        }
        let start = std::time::Instant::now();
        assert_eq!(
            produce_cvc5_models(
                &slow,
                &requests,
                BackendResourceLimits::new().with_wall_timeout(Duration::from_millis(500)),
                BackendCancellationToken::new(),
            )
            .unwrap(),
            vec![SmtModelOutcome::Timeout]
        );
        assert!(start.elapsed() < Duration::from_secs(30));
        if stall_probe {
            assert_reaped(&[probe, probe, isolated]);
        } else {
            assert_reaped(&[probe, batch, probe, isolated]);
        }
    }
    if let Some(real) = pinned_path("batch_fresh_after_failure") {
        assert_sat_shape(
            &run_batch(&real, std::slice::from_ref(&problem))[0],
            &problem,
            true,
        );
    }
}

#[test]
fn corrupt_batch_status_or_values_discard_all_results_and_retry_isolated() {
    let Some(real) = pinned_path("batch_corruption") else {
        return;
    };
    let sample = AtpProblem::try_new(batch_fixture(0)).unwrap();
    let encoding = encode_smtlib(&sample, SmtLibDialect::Uninterpreted).unwrap();
    let predicate = encoding
        .symbol_bindings()
        .iter()
        .find(|binding| binding.atp_symbol() == &AtpSymbolName::new("p"))
        .unwrap()
        .smtlib_symbol();
    // Corrupt statuses, framing, and model values separately. Isolated output is untouched.
    for transform in [
        "/bin/sed '$a extra'".to_owned(),
        "/bin/sed '/mizar-model-1-begin/,/mizar-model-1-end/s/^sat$/malformed/'".to_owned(),
        "/bin/sed 's/mizar-model-0-begin/foreign-begin/'".to_owned(),
        "/bin/sed 's/mizar-model-1-begin/mizar-model-0-begin/'".to_owned(),
        "/bin/sed '/mizar-model-1-end/d'".to_owned(),
        "/usr/bin/head -c 20".to_owned(),
        format!(
            "/bin/sed '/mizar-model-1-begin/,/mizar-model-1-end/s/({predicate} true)/(foreign true)/'"
        ),
        format!(
            "/bin/sed '/mizar-model-1-begin/,/mizar-model-1-end/s/({predicate} true)/({predicate} true) ({predicate} false)/'"
        ),
        format!("/bin/sed '/mizar-model-1-begin/,/mizar-model-1-end/s/({predicate} true)//'"),
        "/bin/sed '/mizar-model-1-begin/,/mizar-model-1-end/s/^((/(/'".to_owned(),
        "/bin/sed '/mizar-model-0-begin/{p;}'".to_owned(),
    ] {
        let dir = ScriptDir::new();
        let path = logged_solver(&dir, &real, &transform);
        let problems = (0..2)
            .map(|index| AtpProblem::try_new(batch_fixture(index)).unwrap())
            .collect::<Vec<_>>();
        let outcomes = run_batch(&path, &problems);
        for (outcome, problem) in outcomes.iter().zip(&problems) {
            assert_sat_shape(outcome, problem, true);
        }
        let inputs = std::fs::read_to_string(dir.0.join("inputs")).unwrap();
        assert!(
            inputs.lines().filter(|line| *line == "START").count() >= 5,
            "did not retry isolated: {transform}"
        );
        assert_eq!(
            inputs.matches("(get-value").count(),
            if transform.contains(predicate) || transform.contains("^((") {
                4
            } else {
                2
            }
        );
    }
}

#[test]
fn batch_validates_every_expected_target_before_any_execution() {
    let dir = ScriptDir::new();
    let executable = dir.executable("must-not-run", "exit 99");
    let first = AtpProblem::try_new(batch_fixture(0)).unwrap();
    let second = AtpProblem::try_new(batch_fixture(1)).unwrap();
    let error = produce_cvc5_models(
        &executable,
        &[
            (&first, first.target_binding()),
            (&second, first.target_binding()),
        ],
        BackendResourceLimits::new(),
        BackendCancellationToken::new(),
    )
    .unwrap_err();
    assert!(error.contains("exact target"), "{error}");
    assert!(!dir.0.join("executed").exists());
}

#[test]
#[ignore = "opt-in SMT-05 matched-session measurement"]
fn measure_smt_sessions() {
    let path = PathBuf::from(
        std::env::var_os("MIZAR_CVC5_1_1_2").expect("explicit pinned solver required"),
    );
    assert!(path.is_absolute());
    let mode = std::env::var("MIZAR_SMT05_MODE").unwrap_or_else(|_| "batched".into());
    assert!(matches!(mode.as_str(), "isolated" | "batched"));
    let edit = match std::env::var("MIZAR_SMT05_EDIT").as_deref() {
        Ok("1") => true,
        Ok("0") | Err(_) => false,
        value => panic!("invalid edit mode: {value:?}"),
    };
    let size = std::env::var("MIZAR_SMT05_SIZE")
        .unwrap_or_else(|_| "8".into())
        .parse::<usize>()
        .unwrap();
    assert!(size > 0);
    let problems = (0..size)
        .map(|index| {
            let mut parts = batch_fixture(index);
            if edit {
                parts.axioms.push(AtpFormula::new(
                    AtpFormulaId::new(4),
                    AtpFormulaTree::True,
                    AtpProvenanceId::new(1),
                ));
                parts.symbol_map[0] = AtpSymbolMapEntry::new(
                    "p",
                    AtpSymbolSource::MizarSymbol(AtpSourceBinding::new("edited:p")),
                );
            }
            if index % 3 == 1 {
                parts.conjecture = AtpFormula::new(
                    AtpFormulaId::new(3),
                    AtpFormulaTree::True,
                    AtpProvenanceId::new(1),
                );
            }
            AtpProblem::try_new(parts).unwrap()
        })
        .collect::<Vec<_>>();
    let requests = problems
        .iter()
        .map(|problem| (problem, problem.target_binding()))
        .collect::<Vec<_>>();
    let limits = BackendResourceLimits::new().with_wall_timeout(Duration::from_secs(2));
    let started = std::time::Instant::now();
    let outcomes = if mode == "batched" {
        produce_cvc5_models(&path, &requests, limits, BackendCancellationToken::new())
    } else {
        problems
            .iter()
            .map(|problem| {
                produce_cvc5_model(&path, problem, problem.target_binding(), limits.clone())
            })
            .collect()
    };
    let elapsed = started.elapsed().as_secs_f64();
    let outcomes = outcomes.unwrap();
    assert_eq!(outcomes.len(), size);
    let (mut sat, mut unsat, mut unknown, mut timeout) = (0, 0, 0, 0);
    for (index, (outcome, problem)) in outcomes.iter().zip(&problems).enumerate() {
        match outcome {
            SmtModelOutcome::Sat(_) => {
                assert_ne!(index % 3, 1, "unexpected SAT");
                assert_sat_shape(outcome, problem, true);
                sat += 1;
            }
            SmtModelOutcome::Unsat => {
                assert_eq!(index % 3, 1, "unexpected UNSAT");
                unsat += 1;
            }
            SmtModelOutcome::Unknown => unknown += 1,
            SmtModelOutcome::Timeout => timeout += 1,
        }
    }
    let status_signature = outcomes
        .iter()
        .map(|outcome| match outcome {
            SmtModelOutcome::Sat(_) => 'S',
            SmtModelOutcome::Unsat => 'N',
            SmtModelOutcome::Unknown => 'U',
            SmtModelOutcome::Timeout => 'T',
        })
        .collect::<String>();
    // Shape/identity checks above are diagnostic; abstract models remain unvalidated.
    println!(
        "SMT05 {{\"mode\":\"{mode}\",\"edit\":{edit},\"size\":{size},\"elapsed_seconds\":{elapsed},\"sat\":{sat},\"unsat\":{unsat},\"unknown\":{unknown},\"timeout\":{timeout},\"errors\":0,\"checked_models\":{sat},\"validated_models\":0,\"status_signature\":\"{status_signature}\"}}"
    );
}

impl ScriptDir {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "mizar-smt-model-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn executable(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        write_mock_script(
            &path,
            &format!(
                "#!/bin/sh\n/usr/bin/touch '{}'/executed\n{body}\n",
                self.0.display()
            ),
            0o700,
        );
        path
    }
}

impl Drop for ScriptDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
