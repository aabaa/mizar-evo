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
    let wrong_version = dir.executable(
        "wrong-version",
        "if [ \"$1\" = --version ]; then printf 'This is cvc5 version 1.2.0\\n'; else exit 99; fi",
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
    let hint = mizar_vc::vc_ir::ProofHint {
        citations: vec![],
        unfold_requests: vec![],
        premise_restrictions: vec![],
        solver: None,
        max_axioms: Some(0),
        timeout: None,
        computation: None,
        provenance: vec![],
    };
    let (_, pruned, _) = original
        .prune_axioms(&hint, "symbol-overlap-v1", None)
        .unwrap();
    assert_ne!(pruned.problem_id(), original.problem_id());
    let SmtModelOutcome::Sat(model) = produce_cvc5_model(
        &path,
        &pruned,
        pruned.target_binding(),
        BackendResourceLimits::new(),
    )
    .unwrap() else {
        panic!("expected pruned SAT");
    };
    assert_eq!(model.problem().problem_id(), pruned.problem_id());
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
        use std::os::unix::fs::PermissionsExt;
        let path = self.0.join(name);
        std::fs::write(
            &path,
            format!(
                "#!/bin/sh\n/usr/bin/touch '{}'/executed\n{body}\n",
                self.0.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path
    }
}

impl Drop for ScriptDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
