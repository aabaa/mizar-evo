use mizar_core::{
    binder_normalization::{
        BinderContext, NormalizedVarClass, NormalizedVarSort, alpha_equivalent_formulas,
        canonical_formula, normalize_core_formula,
    },
    control_flow::{
        ControlFlowOutput, ObligationSeedHandoff, build_control_flow_ir,
        build_obligation_seed_handoff,
    },
    core_ir::*,
};
use mizar_resolve::resolved_ast::{FullyQualifiedName, LocalSymbolId, ModuleId, SymbolId};
use mizar_session::{
    BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, PackageId, SessionIdAllocator,
    SourceId, SourceRange,
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct CoreFixture {
    core: CoreIr,
    quantified: CoreFormulaId,
    renamed_quantified: CoreFormulaId,
    binder_context_vars: [CoreVarId; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PipelineObservation {
    core: CoreIr,
    flow: ControlFlowOutput,
    handoff: ObligationSeedHandoff,
    core_debug: String,
    flow_debug: String,
    handoff_debug: String,
}

fn source_id() -> SourceId {
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "20".repeat(32)
    ))
    .expect("valid snapshot id");
    InMemorySessionIdAllocator::new()
        .next_source_id(snapshot)
        .expect("source id")
}

fn source(source_id: SourceId, start: usize) -> CoreSourceRef {
    CoreSourceRef::direct(SourceRange {
        source_id,
        start,
        end: start + 1,
    })
}

fn module_id() -> ModuleId {
    ModuleId::new(PackageId::new("pkg"), ModulePath::new("determinism"))
}

fn symbol(name: &str) -> SymbolId {
    SymbolId::new(
        module_id(),
        LocalSymbolId::new(name),
        FullyQualifiedName::new(format!("pkg::determinism::{name}")),
    )
}

fn role(name: &str) -> CoreVarRole {
    CoreVarRole::new(name)
}

fn ty(name: &str) -> CoreTypePredicate {
    CoreTypePredicate::new(name)
}

fn binder(
    source_id: SourceId,
    var: CoreVarId,
    role_name: &str,
    source_name: &str,
    start: usize,
    guard: Option<CoreFormulaId>,
) -> CoreBinder {
    CoreBinder {
        var,
        role: role(role_name),
        ty_guard: guard,
        source_name: Some(source_name.to_owned()),
        source: source(source_id, start),
    }
}

fn push_item(
    parts: &mut CoreIrParts,
    symbol_name: &str,
    kind: CoreItemKind,
    start: usize,
) -> CoreItemId {
    let item_source = source(parts.source_id, start);
    let item = parts.items.insert(CoreItem::new(
        symbol(symbol_name),
        kind,
        "public",
        item_source.clone(),
    ));
    parts.source_map.item_sources.insert(item, item_source);
    item
}

fn push_term(parts: &mut CoreIrParts, kind: CoreTermKind, start: usize) -> CoreTermId {
    let term_source = source(parts.source_id, start);
    let term = parts.terms.insert(CoreTerm::new(kind, term_source.clone()));
    parts.source_map.term_sources.insert(term, term_source);
    term
}

fn push_formula(parts: &mut CoreIrParts, kind: CoreFormulaKind, start: usize) -> CoreFormulaId {
    let formula_source = source(parts.source_id, start);
    let formula = parts
        .formulas
        .insert(CoreFormula::new(kind, formula_source.clone()));
    parts
        .source_map
        .formula_sources
        .insert(formula, formula_source);
    formula
}

fn push_stmt(
    parts: &mut CoreIrParts,
    owner: CoreAlgorithmId,
    kind: CoreAlgorithmStmtKind,
    start: usize,
) -> CoreAlgorithmStmtId {
    let statement_source = source(parts.source_id, start);
    let statement = parts.algorithm_statements.insert(CoreAlgorithmStmt {
        owner,
        kind,
        source: statement_source.clone(),
        diagnostics: Vec::new(),
    });
    parts
        .source_map
        .algorithm_sources
        .insert(statement, statement_source);
    statement
}

fn push_seed(
    parts: &mut CoreIrParts,
    owner: CoreItemId,
    goal: CoreFormulaId,
    context: Vec<CoreFormulaId>,
    path: &str,
    start: usize,
) -> ObligationSeedId {
    let seed_source = source(parts.source_id, start);
    let seed = parts.obligation_seeds.insert(ObligationSeed {
        owner,
        kind: ObligationSeedKind::TheoremProof,
        goal: Some(goal),
        context,
        local_path: LocalProofOrProgramPath::new(path),
        label: None,
        semantic_origin: NormalizedSemanticOrigin::new(format!("pkg::determinism::{path}")),
        provenance: vec![
            CoreProvenance::new(CoreProvenancePhase::Generated, "z-after"),
            CoreProvenance::new(CoreProvenancePhase::ProofSkeleton, "a-before"),
        ],
        source: seed_source.clone(),
        core_refs: vec![CoreNodeRef::Formula(goal)],
        status: ObligationSeedStatus::Active,
        diagnostics: Vec::new(),
    });
    parts
        .source_map
        .obligation_sources
        .insert(seed, seed_source);
    seed
}

fn empty_parts() -> CoreIrParts {
    let source_id = source_id();
    CoreIrParts {
        source_id,
        module_id: module_id(),
        items: CoreItemTable::new(),
        terms: CoreTermTable::new(),
        formulas: CoreFormulaTable::new(),
        definitions: CoreDefinitionTable::new(),
        proofs: CoreProofTable::new(),
        proof_nodes: CoreProofNodeTable::new(),
        algorithms: CoreAlgorithmTable::new(),
        algorithm_statements: CoreAlgorithmStmtTable::new(),
        generated: GeneratedOriginTable::new(),
        obligation_seeds: ObligationSeedTable::new(),
        source_map: CoreSourceMap::new(),
        diagnostics: CoreDiagnosticTable::new(),
    }
}

fn build_core_fixture() -> CoreFixture {
    let mut parts = empty_parts();
    let source_id = parts.source_id;
    let theorem_item = push_item(&mut parts, "ThDeterministic", CoreItemKind::Theorem, 0);
    let algorithm_item = push_item(&mut parts, "AlgDeterministic", CoreItemKind::Algorithm, 4);

    let param_var = CoreVarId::new(0);
    let local_var = CoreVarId::new(1);
    let result_var = CoreVarId::new(2);
    let ghost_var = CoreVarId::new(3);
    let quantified_var = CoreVarId::new(10);
    let renamed_quantified_var = CoreVarId::new(11);

    let param_term = push_term(&mut parts, CoreTermKind::Var(param_var), 10);
    let local_term = push_term(&mut parts, CoreTermKind::Var(local_var), 11);
    let result_term = push_term(&mut parts, CoreTermKind::Var(result_var), 12);
    let zero_term = push_term(&mut parts, CoreTermKind::Const(symbol("Zero")), 13);
    let bound_term = push_term(&mut parts, CoreTermKind::Var(quantified_var), 14);
    let renamed_bound_term = push_term(&mut parts, CoreTermKind::Var(renamed_quantified_var), 15);
    let tuple_term = push_term(
        &mut parts,
        CoreTermKind::Tuple(vec![param_term, local_term, zero_term]),
        16,
    );

    let condition = push_formula(
        &mut parts,
        CoreFormulaKind::Atom {
            predicate: symbol("P"),
            args: vec![param_term],
        },
        20,
    );
    let invariant = push_formula(
        &mut parts,
        CoreFormulaKind::TypePred {
            subject: local_term,
            ty: ty("Nat"),
        },
        21,
    );
    let equality = push_formula(
        &mut parts,
        CoreFormulaKind::Equals {
            left: local_term,
            right: result_term,
        },
        22,
    );
    let bound_atom = push_formula(
        &mut parts,
        CoreFormulaKind::Atom {
            predicate: symbol("P"),
            args: vec![bound_term],
        },
        23,
    );
    let renamed_bound_atom = push_formula(
        &mut parts,
        CoreFormulaKind::Atom {
            predicate: symbol("P"),
            args: vec![renamed_bound_term],
        },
        24,
    );
    let bound_guard = push_formula(
        &mut parts,
        CoreFormulaKind::TypePred {
            subject: bound_term,
            ty: ty("Nat"),
        },
        25,
    );
    let renamed_bound_guard = push_formula(
        &mut parts,
        CoreFormulaKind::TypePred {
            subject: renamed_bound_term,
            ty: ty("Nat"),
        },
        26,
    );
    let quantified = push_formula(
        &mut parts,
        CoreFormulaKind::Forall {
            binders: vec![binder(
                source_id,
                quantified_var,
                "term",
                "x",
                27,
                Some(bound_guard),
            )],
            body: bound_atom,
        },
        28,
    );
    let renamed_quantified = push_formula(
        &mut parts,
        CoreFormulaKind::Forall {
            binders: vec![binder(
                source_id,
                renamed_quantified_var,
                "term",
                "renamed",
                29,
                Some(renamed_bound_guard),
            )],
            body: renamed_bound_atom,
        },
        30,
    );

    let algorithm_source = source(source_id, 40);
    let contracts = CoreContractSet {
        recipes: Vec::new(),
        requires: vec![condition],
        ensures: vec![equality],
        invariants: vec![quantified],
        assertions: vec![renamed_quantified],
        decreasing: vec![tuple_term],
    };
    let algorithm = parts.algorithms.insert(CoreAlgorithm {
        declared_terminating: false,
        item: algorithm_item,
        symbol: symbol("AlgDeterministic"),
        params: vec![binder(
            source_id,
            param_var,
            "local:const",
            "input",
            41,
            None,
        )],
        result: Some(binder(
            source_id,
            result_var,
            "local:var",
            "result",
            42,
            None,
        )),
        contracts,
        statements: Vec::new(),
        ghost_effects: vec![GhostEffectKey::new("ghost:erased-temp")],
        source: algorithm_source,
        diagnostics: Vec::new(),
    });

    let let_stmt = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Let {
            binder: binder(source_id, local_var, "local:var", "local", 50, None),
            value: Some(param_term),
            ghost: false,
        },
        51,
    );
    let then_assign = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Assign {
            target: CorePlace::new("result"),
            value: local_term,
        },
        52,
    );
    let else_pick = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Pick {
            binder: binder(source_id, ghost_var, "local:ghost-var", "ghost", 53, None),
            witness_ty: Some(invariant),
            ghost: true,
        },
        54,
    );
    let if_stmt = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::If {
            condition,
            then_body: vec![then_assign],
            else_body: vec![else_pick],
        },
        55,
    );
    let loop_assign = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Assign {
            target: CorePlace::new("result"),
            value: zero_term,
        },
        56,
    );
    let loop_assert = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Assert { formula: equality },
        57,
    );
    let while_stmt = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::While {
            condition,
            invariants: vec![invariant],
            decreasing: vec![tuple_term],
            body: vec![loop_assign, loop_assert],
        },
        58,
    );
    let first_arm_assign = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Assign {
            target: CorePlace::new("result"),
            value: param_term,
        },
        59,
    );
    let second_arm_assign = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Assign {
            target: CorePlace::new("result"),
            value: local_term,
        },
        60,
    );
    let match_stmt = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Match {
            scrutinee: tuple_term,
            arms: vec![
                CoreAlgorithmMatchArm {
                    pattern: CoreProvenanceKey::new("first-arm"),
                    body: vec![first_arm_assign],
                },
                CoreAlgorithmMatchArm {
                    pattern: CoreProvenanceKey::new("second-arm"),
                    body: vec![second_arm_assign],
                },
            ],
        },
        61,
    );
    let return_stmt = push_stmt(
        &mut parts,
        algorithm,
        CoreAlgorithmStmtKind::Return(Some(result_term)),
        62,
    );
    parts
        .algorithms
        .get_mut(algorithm)
        .expect("algorithm row")
        .statements = vec![let_stmt, if_stmt, while_stmt, match_stmt, return_stmt];

    push_seed(
        &mut parts,
        theorem_item,
        quantified,
        vec![condition],
        "proof/z",
        70,
    );
    push_seed(
        &mut parts,
        theorem_item,
        renamed_quantified,
        vec![condition],
        "proof/a",
        70,
    );

    CoreFixture {
        core: CoreIr::try_new(parts).expect("deterministic core fixture validates"),
        quantified,
        renamed_quantified,
        binder_context_vars: [local_var, quantified_var, renamed_quantified_var],
    }
}

fn binder_context(vars: [CoreVarId; 3]) -> BinderContext {
    let mut context = BinderContext::new();
    for var in vars {
        context.declare_variable(
            var,
            NormalizedVarClass::Free,
            role("term"),
            NormalizedVarSort::Term,
        );
    }
    context
}

fn observe_pipeline() -> PipelineObservation {
    let fixture = build_core_fixture();
    let first_flow = build_control_flow_ir(&fixture.core);
    let second_flow = build_control_flow_ir(&fixture.core);
    assert_eq!(
        first_flow, second_flow,
        "CFG construction is stable in-process"
    );
    assert_eq!(first_flow.debug_text(), second_flow.debug_text());

    let first_handoff = build_obligation_seed_handoff(&fixture.core, &first_flow);
    let second_handoff = build_obligation_seed_handoff(&fixture.core, &second_flow);
    assert_eq!(
        first_handoff, second_handoff,
        "obligation seed handoff is stable in-process"
    );
    assert_eq!(first_handoff.debug_text(), second_handoff.debug_text());

    let core_debug = fixture.core.debug_text();
    let flow_debug = first_flow.debug_text();
    let handoff_debug = first_handoff.debug_text();

    PipelineObservation {
        core: fixture.core,
        flow: first_flow,
        handoff: first_handoff,
        core_debug,
        flow_debug,
        handoff_debug,
    }
}

fn canonicalized_quantifiers() -> (String, String, bool) {
    let fixture = build_core_fixture();
    let context = binder_context(fixture.binder_context_vars);
    let direct_source = source(fixture.core.source_id(), 80);

    let first = normalize_core_formula(&fixture.core, fixture.quantified, &context, &direct_source)
        .expect("first formula normalizes");
    let second =
        normalize_core_formula(&fixture.core, fixture.quantified, &context, &direct_source)
            .expect("same formula normalizes again");
    assert_eq!(
        first, second,
        "raw core normalization is stable across repeated runs"
    );

    let renamed = normalize_core_formula(
        &fixture.core,
        fixture.renamed_quantified,
        &context,
        &direct_source,
    )
    .expect("renamed formula normalizes");
    let first_canonical =
        canonical_formula(&first, &context, &direct_source).expect("first canonicalizes");
    let second_canonical =
        canonical_formula(&second, &context, &direct_source).expect("second canonicalizes");
    let renamed_canonical =
        canonical_formula(&renamed, &context, &direct_source).expect("renamed canonicalizes");

    assert_eq!(
        first_canonical, second_canonical,
        "canonical binder numbering is stable across repeated runs"
    );
    let alpha_equivalent = alpha_equivalent_formulas(&first, &renamed, &context, &direct_source)
        .expect("alpha equivalence check succeeds");

    (
        format!("{first_canonical:?}"),
        format!("{renamed_canonical:?}"),
        alpha_equivalent,
    )
}

fn assert_ordered(text: &str, first: &str, second: &str) {
    let first_index = text
        .find(first)
        .unwrap_or_else(|| panic!("missing {first}"));
    let second_index = text
        .find(second)
        .unwrap_or_else(|| panic!("missing {second}"));
    assert!(
        first_index < second_index,
        "{first} should appear before {second}"
    );
}

#[test]
fn public_api_pipeline_is_deterministic_across_fresh_runs() {
    let first = observe_pipeline();
    let second = observe_pipeline();

    assert_eq!(
        first, second,
        "fresh public-API fixture runs are byte-stable"
    );
    assert!(first.core_debug.starts_with("core-ir-debug-v1\n"));
    assert!(
        first
            .flow_debug
            .starts_with("control-flow-output-debug-v1\n")
    );
    assert!(
        first
            .handoff_debug
            .starts_with("obligation-seed-handoff-debug-v1\n")
    );
    assert!(first.flow_debug.contains("flow-map"));
    assert!(first.flow_debug.contains("LoopInvariant"));
    assert!(first.handoff_debug.contains("AlgorithmContract"));
    assert!(first.handoff_debug.contains("GhostErasure"));
    assert_ordered(&first.handoff_debug, "proof/a", "proof/z");
}

#[test]
fn binder_canonicalization_is_deterministic_across_fresh_core_rebuilds() {
    let first = canonicalized_quantifiers();
    let second = canonicalized_quantifiers();

    assert_eq!(
        first, second,
        "fresh CoreIr rebuilds produce identical canonical quantifier output"
    );
    assert_eq!(
        first.0, first.1,
        "renamed quantified formulas share the same canonical form"
    );
    assert!(first.2, "renamed quantified formulas are alpha-equivalent");
}

mod term_bank {
    use super::*;
    use mizar_core::binder_normalization::{
        BinderFrame, BinderResult, TermBank, TermRelation, normalize_core_term,
    };
    use std::collections::{BTreeMap, BTreeSet};

    fn source() -> CoreSourceRef {
        super::source(super::source_id(), 0)
    }
    fn var(index: usize) -> CoreVarId {
        CoreVarId::new(index)
    }
    fn core_parts() -> CoreIrParts {
        let mut parts = super::empty_parts();
        super::push_item(&mut parts, "Th1", CoreItemKind::Theorem, 0);
        parts
    }
    fn push_term(parts: &mut CoreIrParts, kind: CoreTermKind) -> CoreTermId {
        super::push_term(parts, kind, 0)
    }
    fn context_for_classes(
        vars: &[(CoreVarId, NormalizedVarClass, NormalizedVarSort)],
    ) -> BinderContext {
        let mut context = BinderContext::new();
        for (var, class, sort) in vars {
            context.declare_variable(*var, *class, role("term"), *sort);
        }
        context
    }

    struct BankFixture {
        core: CoreIr,
        context: BinderContext,
        types: mizar_checker::type_checker::NormalizedTypeTable,
        term_types: BTreeMap<CoreTermId, mizar_checker::typed_ast::NormalizedTypeId>,
        object: mizar_checker::typed_ast::NormalizedTypeId,
        set: mizar_checker::typed_ast::NormalizedTypeId,
        source: CoreSourceRef,
    }

    impl BankFixture {
        fn bank(&self) -> BinderResult<TermBank<'_>> {
            TermBank::new(
                &self.core,
                &self.context,
                &self.types,
                &self.term_types,
                &self.source,
            )
        }
    }

    fn bank_children(kind: &CoreTermKind) -> Vec<CoreTermId> {
        match kind {
            CoreTermKind::Apply { args, .. } | CoreTermKind::Generated { args, .. } => args.clone(),
            CoreTermKind::Tuple(items) | CoreTermKind::SetEnum(items) => items.clone(),
            CoreTermKind::Select { base, .. } => vec![*base],
            _ => Vec::new(),
        }
    }

    // An expanded owner-normalized tree plus every occurrence's type, without bank keys.
    fn bank_expanded(fixture: &BankFixture, id: CoreTermId) -> (String, Vec<usize>) {
        fn types(fixture: &BankFixture, id: CoreTermId, output: &mut Vec<usize>) {
            output.push(fixture.term_types[&id].index());
            for child in bank_children(&fixture.core.terms().get(id).unwrap().kind) {
                types(fixture, child, output);
            }
        }
        let normalized = normalize_core_term(&fixture.core, id, &fixture.context, &fixture.source)
            .expect("oracle normalization");
        let mut term_types = Vec::new();
        types(fixture, id, &mut term_types);
        (format!("{normalized:?}"), term_types)
    }

    fn bank_fixture(parts: CoreIrParts, context: BinderContext) -> BankFixture {
        use mizar_checker::type_checker::{
            TypeExpressionInput, TypeHeadInput, TypeHeadRef, TypeNormalizer,
        };
        use mizar_checker::typed_ast::{TypedNodeId, TypedSiteRef};
        use mizar_resolve::env::{SymbolEnv, SymbolEnvIndexes};

        let CoreSourceAnchor::SourceRange(range) = source().anchor else {
            unreachable!("direct fixture source")
        };
        let output = TypeNormalizer::default().normalize(
            &SymbolEnv::new(module_id(), SymbolEnvIndexes::default()),
            [
                TypeExpressionInput::new(
                    TypedSiteRef::Node(TypedNodeId::new(0)),
                    range,
                    "object",
                    TypeHeadInput::BuiltinObject,
                ),
                TypeExpressionInput::new(
                    TypedSiteRef::Node(TypedNodeId::new(1)),
                    range,
                    "set",
                    TypeHeadInput::BuiltinSet,
                ),
            ],
        );
        let types = output.normalized_types().clone();
        let object = types
            .iter()
            .find(|(_, ty)| ty.head == TypeHeadRef::BuiltinObject)
            .expect("genuine builtin object type")
            .0;
        let set = types
            .iter()
            .find(|(_, ty)| ty.head == TypeHeadRef::BuiltinSet)
            .expect("genuine builtin set type")
            .0;
        let core = CoreIr::try_new(parts).expect("typed bank Core fixture");
        let term_types = core.terms().iter().map(|(id, _)| (id, object)).collect();
        BankFixture {
            core,
            context,
            types,
            term_types,
            object,
            set,
            source: source(),
        }
    }

    #[test]
    fn term_bank_shared_dag_and_typed_fixture() {
        use mizar_checker::type_checker::NormalizedTypeStatus;

        let mut parts = core_parts();
        let leaf = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        let fixture = bank_fixture(parts, BinderContext::new());
        assert_ne!(fixture.object, fixture.set);
        assert!(
            fixture
                .types
                .iter()
                .all(|(_, ty)| ty.status == NormalizedTypeStatus::Known)
        );
        assert_eq!(fixture.term_types.len(), fixture.core.terms().len());
        assert!(normalize_core_term(&fixture.core, leaf, &fixture.context, &source()).is_ok());
        assert_eq!(
            fixture.core.source_map().term_sources.get(&leaf),
            Some(&source())
        );
        assert_eq!(fixture.bank().unwrap().representative(leaf).unwrap(), leaf);

        for depth in [1usize, 2, 4, 8, 32, 128, 512] {
            let mut parts = core_parts();
            let mut left = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
            let mut right = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
            for _ in 0..depth {
                left = push_term(&mut parts, CoreTermKind::Tuple(vec![left, left]));
                right = push_term(&mut parts, CoreTermKind::Tuple(vec![right, right]));
            }
            let fixture = bank_fixture(parts, BinderContext::new());
            let original = fixture.core.clone();
            let started = std::time::Instant::now();
            let bank = fixture.bank().unwrap();
            let build = started.elapsed();
            let rebuilt = fixture.bank().unwrap();
            let visible: BTreeSet<_> = fixture.core.terms().iter().map(|(id, _)| id).collect();
            let representatives: BTreeSet<_> = fixture
                .core
                .terms()
                .iter()
                .map(|(id, _)| bank.representative(id).unwrap())
                .collect();
            if depth <= 8 {
                let expanded: BTreeSet<_> = fixture
                    .core
                    .terms()
                    .iter()
                    .map(|(id, _)| bank_expanded(&fixture, id))
                    .collect();
                assert_eq!(representatives.len(), expanded.len());
            }
            assert_eq!(representatives.len(), depth + 1);
            let retained_edges: usize = representatives
                .iter()
                .map(|id| bank_children(&fixture.core.terms().get(*id).unwrap().kind).len())
                .sum();
            assert_eq!(retained_edges, 2 * depth);
            for (id, _) in fixture.core.terms().iter() {
                assert_eq!(bank.representative(id), rebuilt.representative(id));
            }
            let started = std::time::Instant::now();
            let hits = bank.query(left, TermRelation::Exact, &visible).unwrap();
            let query = started.elapsed();
            assert_eq!(hits, vec![left, right]);
            let exhaustive = if depth <= 8 {
                let started = std::time::Instant::now();
                let expected: Vec<_> = visible
                    .iter()
                    .copied()
                    .filter(|id| bank_expanded(&fixture, *id) == bank_expanded(&fixture, left))
                    .collect();
                let elapsed = started.elapsed();
                assert_eq!(hits, expected);
                Some(elapsed)
            } else {
                None
            };
            assert_eq!(fixture.core, original);
            let expanded_root_edges = 1usize
                .checked_shl(depth as u32)
                .and_then(|size| size.checked_sub(1))
                .and_then(|size| size.checked_mul(2));
            eprintln!(
                "term-bank depth={depth} occurrences={} keys={} retained_edges={retained_edges} expanded_root_edges={expanded_root_edges:?} build={build:?} query={query:?} exhaustive={exhaustive:?}",
                fixture.core.terms().len(),
                representatives.len()
            );
        }
    }

    #[test]
    fn term_bank_exact_matches_expanded_typed_oracle() {
        let mut parts = core_parts();
        let a = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        let a_again = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        let b = push_term(&mut parts, CoreTermKind::Const(symbol("b")));
        let set_a = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        for kind in [
            CoreTermKind::Apply {
                functor: symbol("f"),
                args: vec![a, b],
            },
            CoreTermKind::Apply {
                functor: symbol("f"),
                args: vec![a_again, b],
            },
            CoreTermKind::Apply {
                functor: symbol("f"),
                args: vec![b, a],
            },
            CoreTermKind::Apply {
                functor: symbol("g"),
                args: vec![a, b],
            },
            CoreTermKind::Tuple(vec![a, b]),
            CoreTermKind::SetEnum(vec![a, b]),
            CoreTermKind::Select {
                selector: symbol("f"),
                base: a,
            },
            CoreTermKind::Apply {
                functor: symbol("f"),
                args: vec![set_a, b],
            },
        ] {
            push_term(&mut parts, kind);
        }
        let mut fixture = bank_fixture(parts, BinderContext::new());
        fixture.term_types.insert(set_a, fixture.set);
        let bank = fixture.bank().unwrap();
        let ids: Vec<_> = fixture.core.terms().iter().map(|(id, _)| id).collect();
        for visible in [
            BTreeSet::new(),
            ids.iter().copied().collect(),
            BTreeSet::from([a_again, b]),
        ] {
            for query in &ids {
                let expected: Vec<_> = visible
                    .iter()
                    .copied()
                    .filter(|id| bank_expanded(&fixture, *id) == bank_expanded(&fixture, *query))
                    .collect();
                assert_eq!(
                    bank.query(*query, TermRelation::Exact, &visible).unwrap(),
                    expected
                );
            }
        }
    }

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum BankOracle {
        Variable(usize, usize),
        Rigid(String, usize, Vec<BankOracle>),
    }

    fn bank_oracle(fixture: &BankFixture, id: CoreTermId) -> BankOracle {
        let ty = fixture.term_types[&id].index();
        match &fixture.core.terms().get(id).unwrap().kind {
            CoreTermKind::Var(id) => BankOracle::Variable(id.index(), ty),
            CoreTermKind::Const(symbol) => BankOracle::Rigid(format!("{symbol:?}"), ty, vec![]),
            CoreTermKind::Apply { functor, args } => BankOracle::Rigid(
                format!("{functor:?}"),
                ty,
                args.iter().map(|id| bank_oracle(fixture, *id)).collect(),
            ),
            CoreTermKind::Tuple(args) => BankOracle::Rigid(
                "tuple".into(),
                ty,
                args.iter().map(|id| bank_oracle(fixture, *id)).collect(),
            ),
            _ => panic!("outside finite first-order oracle corpus"),
        }
    }

    fn bank_oracle_variables(term: &BankOracle, output: &mut BTreeSet<(usize, usize)>) {
        match term {
            BankOracle::Variable(id, ty) => {
                output.insert((*id, *ty));
            }
            BankOracle::Rigid(_, _, children) => {
                for child in children {
                    bank_oracle_variables(child, output);
                }
            }
        }
    }

    fn bank_oracle_subterms(term: &BankOracle, output: &mut BTreeSet<BankOracle>) {
        output.insert(term.clone());
        if let BankOracle::Rigid(_, _, children) = term {
            for child in children {
                bank_oracle_subterms(child, output);
            }
        }
    }

    fn bank_oracle_substitute(
        term: &BankOracle,
        values: &BTreeMap<usize, BankOracle>,
    ) -> BankOracle {
        match term {
            BankOracle::Variable(id, _) => values.get(id).unwrap_or(term).clone(),
            BankOracle::Rigid(head, ty, children) => BankOracle::Rigid(
                head.clone(),
                *ty,
                children
                    .iter()
                    .map(|child| bank_oracle_substitute(child, values))
                    .collect(),
            ),
        }
    }

    fn bank_oracle_assignments(
        term: &BankOracle,
        universe: &[BankOracle],
        injective: bool,
    ) -> Vec<BankOracle> {
        fn enumerate(
            vars: &[(usize, usize)],
            universe: &[BankOracle],
            injective: bool,
            values: &mut BTreeMap<usize, BankOracle>,
            term: &BankOracle,
            output: &mut Vec<BankOracle>,
        ) {
            let Some(((id, ty), rest)) = vars.split_first() else {
                output.push(bank_oracle_substitute(term, values));
                return;
            };
            for candidate in universe {
                let candidate_ty = match candidate {
                    BankOracle::Variable(_, ty) | BankOracle::Rigid(_, ty, _) => ty,
                };
                if ty != candidate_ty
                    || (injective && values.values().any(|value| value == candidate))
                {
                    continue;
                }
                values.insert(*id, candidate.clone());
                enumerate(rest, universe, injective, values, term, output);
                values.remove(id);
            }
        }
        let mut vars = BTreeSet::new();
        bank_oracle_variables(term, &mut vars);
        let mut output = Vec::new();
        enumerate(
            &vars.into_iter().collect::<Vec<_>>(),
            universe,
            injective,
            &mut BTreeMap::new(),
            term,
            &mut output,
        );
        output
    }

    #[test]
    fn term_bank_relations_agree_with_exhaustive_substitution_oracle() {
        let mut parts = core_parts();
        let x = push_term(&mut parts, CoreTermKind::Var(var(0)));
        let y = push_term(&mut parts, CoreTermKind::Var(var(1)));
        let a = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        let b = push_term(&mut parts, CoreTermKind::Const(symbol("b")));
        let fx = push_term(
            &mut parts,
            CoreTermKind::Apply {
                functor: symbol("f"),
                args: vec![x],
            },
        );
        let fy = push_term(
            &mut parts,
            CoreTermKind::Apply {
                functor: symbol("f"),
                args: vec![y],
            },
        );
        let fa = push_term(
            &mut parts,
            CoreTermKind::Apply {
                functor: symbol("f"),
                args: vec![a],
            },
        );
        let mut corpus = vec![x, y, a, b, fx, fa];
        for pair in [[x, x], [x, y], [a, b], [x, fx], [fy, y]] {
            corpus.push(push_term(&mut parts, CoreTermKind::Tuple(pair.to_vec())));
        }
        let set_a = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        corpus.push(set_a);
        let mut fixture = bank_fixture(
            parts,
            context_for_classes(&[
                (
                    var(0),
                    NormalizedVarClass::Schematic,
                    NormalizedVarSort::Term,
                ),
                (
                    var(1),
                    NormalizedVarClass::Schematic,
                    NormalizedVarSort::Term,
                ),
            ]),
        );
        fixture.term_types.insert(set_a, fixture.set);
        let bank = fixture.bank().unwrap();
        let visible = corpus.iter().copied().collect();
        // Non-variable corpus terms have tuple depth <= 1 and unary f depth <= 1.
        // Unifying two non-variable terms therefore needs only atomic witnesses
        // a/b/f(a)/f(b)/f²(a)/f²(b); cyclic pair equations have no finite witness.
        // A lone variable may instead need the entire opposite tuple shape, so
        // each pair also enumerates atomic ground instances of both input shapes.
        let mut ground = vec![
            bank_oracle(&fixture, a),
            bank_oracle(&fixture, b),
            bank_oracle(&fixture, set_a),
        ];
        let f_head = match bank_oracle(&fixture, fa) {
            BankOracle::Rigid(head, _, _) => head,
            _ => unreachable!(),
        };
        for seed in ground.clone().into_iter().take(2) {
            let first = BankOracle::Rigid(f_head.clone(), fixture.object.index(), vec![seed]);
            ground.push(first.clone());
            ground.push(BankOracle::Rigid(
                f_head.clone(),
                fixture.object.index(),
                vec![first],
            ));
        }
        for query in &corpus {
            let q = bank_oracle(&fixture, *query);
            for relation in [
                TermRelation::Variant,
                TermRelation::Generalization,
                TermRelation::Instance,
                TermRelation::Unification,
            ] {
                let expected: Vec<_> = corpus
                    .iter()
                    .copied()
                    .filter(|stored| {
                        let t = bank_oracle(&fixture, *stored);
                        if relation == TermRelation::Unification {
                            let mut universe: BTreeSet<_> = ground.iter().cloned().collect();
                            universe.extend(bank_oracle_assignments(&t, &ground, false));
                            universe.extend(bank_oracle_assignments(&q, &ground, false));
                            let universe: Vec<_> = universe.into_iter().collect();
                            let stored: BTreeSet<_> = bank_oracle_assignments(&t, &universe, false)
                                .into_iter()
                                .collect();
                            return bank_oracle_assignments(&q, &universe, false)
                                .iter()
                                .any(|term| stored.contains(term));
                        }
                        let (pattern, target) = if relation == TermRelation::Instance {
                            (&q, &t)
                        } else {
                            (&t, &q)
                        };
                        let mut universe = BTreeSet::new();
                        bank_oracle_subterms(target, &mut universe);
                        if relation == TermRelation::Variant {
                            universe.retain(|term| matches!(term, BankOracle::Variable(..)));
                        }
                        bank_oracle_assignments(
                            pattern,
                            &universe.into_iter().collect::<Vec<_>>(),
                            relation == TermRelation::Variant,
                        )
                        .contains(target)
                    })
                    .collect();
                assert_eq!(
                    bank.query(*query, relation, &visible).unwrap(),
                    expected,
                    "{relation:?} query={query:?}"
                );
            }
        }
    }

    #[test]
    fn term_bank_context_rigidity_and_visibility() {
        let mut parts = core_parts();
        let ids: Vec<_> = (0..5)
            .map(|index| push_term(&mut parts, CoreTermKind::Var(var(index))))
            .collect();
        let duplicate = push_term(&mut parts, CoreTermKind::Var(var(0)));
        let hidden = push_term(&mut parts, CoreTermKind::Tuple(vec![ids[0], ids[1]]));
        let visible_root = push_term(&mut parts, CoreTermKind::Tuple(vec![duplicate, ids[1]]));
        let mut context = context_for_classes(&[
            (var(0), NormalizedVarClass::Free, NormalizedVarSort::Term),
            (
                var(1),
                NormalizedVarClass::Generated,
                NormalizedVarSort::Term,
            ),
            (
                var(2),
                NormalizedVarClass::Schematic,
                NormalizedVarSort::Term,
            ),
            (var(3), NormalizedVarClass::Free, NormalizedVarSort::Term),
            (
                var(4),
                NormalizedVarClass::Schematic,
                NormalizedVarSort::Term,
            ),
        ]);
        let mut frame = BinderFrame::new(0, var(4), role("term"), source());
        frame.source_name = Some("ambient".into());
        context.frames.push(frame);
        let fixture = bank_fixture(parts, context);
        let bank = fixture.bank().unwrap();
        let visible = BTreeSet::from([ids[0], ids[1], ids[3], ids[4]]);
        for relation in [
            TermRelation::Exact,
            TermRelation::Variant,
            TermRelation::Generalization,
            TermRelation::Instance,
            TermRelation::Unification,
        ] {
            for id in &visible {
                assert_eq!(bank.query(*id, relation, &visible).unwrap(), vec![*id]);
            }
        }
        assert_eq!(
            bank.query(ids[2], TermRelation::Instance, &visible)
                .unwrap(),
            visible.iter().copied().collect::<Vec<_>>()
        );
        assert!(
            bank.query(ids[2], TermRelation::Generalization, &visible)
                .unwrap()
                .is_empty()
        );
        let visible = BTreeSet::from([visible_root]);
        assert_eq!(
            bank.query(hidden, TermRelation::Exact, &visible).unwrap(),
            vec![visible_root]
        );
        assert_eq!(
            bank.query_subterms(ids[0], TermRelation::Exact, &visible)
                .unwrap(),
            vec![(visible_root, vec![0], duplicate)]
        );
        assert_eq!(
            fixture.context.frames[0].source_name.as_deref(),
            Some("ambient")
        );
    }

    #[test]
    fn term_bank_subterm_paths_and_generated_origins() {
        let mut parts = core_parts();
        let a = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        let duplicate = push_term(&mut parts, CoreTermKind::Const(symbol("a")));
        let inner = push_term(&mut parts, CoreTermKind::Tuple(vec![a, duplicate]));
        let root = push_term(&mut parts, CoreTermKind::Tuple(vec![inner, inner]));
        let x = push_term(&mut parts, CoreTermKind::Var(var(0)));
        let y = push_term(&mut parts, CoreTermKind::Var(var(1)));
        let pattern = push_term(&mut parts, CoreTermKind::Tuple(vec![x, x]));
        let other_owner = parts.items.insert(CoreItem::new(
            symbol("Th2"),
            CoreItemKind::Theorem,
            "public",
            source(),
        ));
        parts.source_map.item_sources.insert(other_owner, source());
        let mut generated = Vec::new();
        for (kind, key, params, owner) in [
            (
                GeneratedOriginKind::LocalAbbreviation,
                "same",
                vec![var(0)],
                CoreItemId::new(0),
            ),
            (
                GeneratedOriginKind::FraenkelComprehension,
                "same",
                vec![var(0)],
                CoreItemId::new(0),
            ),
            (
                GeneratedOriginKind::LocalAbbreviation,
                "different",
                vec![var(0)],
                CoreItemId::new(0),
            ),
            (
                GeneratedOriginKind::LocalAbbreviation,
                "same",
                vec![var(0)],
                other_owner,
            ),
        ] {
            let origin = parts.generated.insert(GeneratedOrigin {
                owner,
                kind,
                key: GeneratedOriginKey::new(key),
                functor: None,
                params,
                evidence: vec![CoreProvenance::new(CoreProvenancePhase::Generated, "test")],
                source: source(),
            });
            parts.source_map.generated_sources.insert(origin, source());
            generated.push(push_term(
                &mut parts,
                CoreTermKind::Generated {
                    origin,
                    args: vec![a],
                },
            ));
            // Core uniquely owns (owner, kind, key); equal term occurrences
            // therefore reference one valid origin rather than duplicate rows.
            if generated.len() == 1 {
                generated.push(push_term(
                    &mut parts,
                    CoreTermKind::Generated {
                        origin,
                        args: vec![a],
                    },
                ));
            }
        }
        let atom = super::push_formula(
            &mut parts,
            CoreFormulaKind::Atom {
                predicate: symbol("P"),
                args: vec![a],
            },
            0,
        );
        super::push_formula(
            &mut parts,
            CoreFormulaKind::Forall {
                binders: vec![super::binder(source_id(), var(0), "term", "x", 0, None)],
                body: atom,
            },
            0,
        );
        let fixture = bank_fixture(
            parts,
            context_for_classes(&[
                (
                    var(0),
                    NormalizedVarClass::Schematic,
                    NormalizedVarSort::Term,
                ),
                (
                    var(1),
                    NormalizedVarClass::Schematic,
                    NormalizedVarSort::Term,
                ),
            ]),
        );
        let original = fixture.core.clone();
        let bank = fixture.bank().unwrap();
        let expected = vec![
            (root, vec![0, 0], a),
            (root, vec![0, 1], duplicate),
            (root, vec![1, 0], a),
            (root, vec![1, 1], duplicate),
        ];
        for _ in 0..2 {
            assert_eq!(
                bank.query_subterms(a, TermRelation::Exact, &BTreeSet::from([root]))
                    .unwrap(),
                expected
            );
        }
        fn positions(
            fixture: &BankFixture,
            root: CoreTermId,
            id: CoreTermId,
            path: Vec<usize>,
            output: &mut Vec<(CoreTermId, Vec<usize>, CoreTermId)>,
        ) {
            output.push((root, path.clone(), id));
            for (index, child) in bank_children(&fixture.core.terms().get(id).unwrap().kind)
                .into_iter()
                .enumerate()
            {
                let mut child_path = path.clone();
                child_path.push(index);
                positions(fixture, root, child, child_path, output);
            }
        }
        let mut all_root_positions = Vec::new();
        positions(&fixture, root, root, vec![], &mut all_root_positions);
        let pattern_leaves = vec![(pattern, vec![0], x), (pattern, vec![1], x)];
        let mut all_pattern_positions = Vec::new();
        positions(
            &fixture,
            pattern,
            pattern,
            vec![],
            &mut all_pattern_positions,
        );
        for relation in [
            TermRelation::Exact,
            TermRelation::Variant,
            TermRelation::Generalization,
            TermRelation::Instance,
            TermRelation::Unification,
        ] {
            let expected = match relation {
                TermRelation::Instance | TermRelation::Unification => all_root_positions.clone(),
                _ => vec![],
            };
            assert_eq!(
                bank.query_subterms(x, relation, &BTreeSet::from([root]))
                    .unwrap(),
                expected
            );
            let expected = match relation {
                TermRelation::Exact => vec![],
                TermRelation::Variant | TermRelation::Generalization => pattern_leaves.clone(),
                _ => all_pattern_positions.clone(),
            };
            assert_eq!(
                bank.query_subterms(y, relation, &BTreeSet::from([pattern]))
                    .unwrap(),
                expected
            );
            let expected = match relation {
                TermRelation::Generalization | TermRelation::Unification => pattern_leaves.clone(),
                _ => vec![],
            };
            assert_eq!(
                bank.query_subterms(a, relation, &BTreeSet::from([pattern]))
                    .unwrap(),
                expected
            );
        }
        let visible = generated.iter().copied().collect();
        for relation in [
            TermRelation::Exact,
            TermRelation::Variant,
            TermRelation::Generalization,
            TermRelation::Instance,
            TermRelation::Unification,
        ] {
            assert_eq!(
                bank.query(generated[0], relation, &visible).unwrap(),
                generated[..2]
            );
        }
        assert_eq!(
            bank.representative(generated[0]),
            bank.representative(generated[1])
        );
        for different in &generated[2..] {
            assert_ne!(
                bank.representative(generated[0]),
                bank.representative(*different)
            );
        }
        assert_eq!(fixture.core, original);
    }

    #[test]
    fn term_bank_invalid_inputs_fail_closed() {
        use mizar_checker::type_checker::{TypeExpressionInput, TypeHeadInput, TypeNormalizer};
        use mizar_checker::typed_ast::{NormalizedTypeId, TypedNodeId, TypedSiteRef};
        use mizar_resolve::env::{SymbolEnv, SymbolEnvIndexes};

        let mut parts = core_parts();
        let x = push_term(&mut parts, CoreTermKind::Var(var(0)));
        let repeated = push_term(&mut parts, CoreTermKind::Var(var(0)));
        let mut fixture = bank_fixture(
            parts,
            context_for_classes(&[(var(0), NormalizedVarClass::Free, NormalizedVarSort::Term)]),
        );
        let valid_types = fixture.term_types.clone();
        fixture.term_types.remove(&x);
        assert!(fixture.bank().is_err());
        fixture.term_types = valid_types.clone();
        fixture
            .term_types
            .insert(CoreTermId::new(999), fixture.object);
        assert!(fixture.bank().is_err());
        fixture.term_types = valid_types.clone();
        fixture.term_types.insert(repeated, fixture.set);
        assert!(fixture.bank().is_err());
        fixture.term_types = valid_types.clone();
        fixture.term_types.insert(x, NormalizedTypeId::new(999));
        assert!(fixture.bank().is_err());
        fixture.term_types = valid_types;
        let original_context = fixture.context.clone();
        fixture.context.variable_classes.remove(&var(0));
        assert!(fixture.bank().is_err());
        fixture.context = original_context.clone();
        fixture.context.variable_roles.remove(&var(0));
        assert!(fixture.bank().is_err());
        fixture.context = original_context.clone();
        fixture
            .context
            .variable_sorts
            .insert(var(0), NormalizedVarSort::Formula);
        assert!(fixture.bank().is_err());
        fixture.context = original_context.clone();
        let mut frame = BinderFrame::new(0, var(0), role("term"), source());
        frame.source_name = Some("x".into());
        fixture.context.frames.push(frame);
        fixture.context.frames[0].role = role("wrong");
        assert!(fixture.bank().is_err());
        fixture.context = original_context;
        let bank = fixture.bank().unwrap();
        let invalid = CoreTermId::new(999);
        for relation in [
            TermRelation::Exact,
            TermRelation::Variant,
            TermRelation::Generalization,
            TermRelation::Instance,
            TermRelation::Unification,
        ] {
            assert!(bank.query(invalid, relation, &BTreeSet::from([x])).is_err());
            assert!(
                bank.query(x, relation, &BTreeSet::from([x, invalid]))
                    .is_err()
            );
            assert!(
                bank.query_subterms(invalid, relation, &BTreeSet::from([x]))
                    .is_err()
            );
            assert!(
                bank.query_subterms(x, relation, &BTreeSet::from([x, invalid]))
                    .is_err()
            );
        }
        assert!(bank.representative(invalid).is_err());
        for kind in [
            CoreTermKind::Numeral("1".into()),
            CoreTermKind::Tuple(vec![CoreTermId::new(0)]),
        ] {
            let mut parts = core_parts();
            push_term(&mut parts, kind);
            assert!(bank_fixture(parts, BinderContext::new()).bank().is_err());
        }
        for head in [
            TypeHeadInput::Unsupported("unknown".into()),
            TypeHeadInput::Unresolved("missing".into()),
        ] {
            let CoreSourceAnchor::SourceRange(range) = source().anchor else {
                unreachable!("direct fixture source")
            };
            let output = TypeNormalizer::default().normalize(
                &SymbolEnv::new(module_id(), SymbolEnvIndexes::default()),
                [TypeExpressionInput::new(
                    TypedSiteRef::Node(TypedNodeId::new(0)),
                    range,
                    "unknown",
                    head,
                )],
            );
            let unknown = output.normalized_types().iter().next().unwrap().0;
            fixture.types = output.normalized_types().clone();
            fixture.term_types.values_mut().for_each(|ty| *ty = unknown);
            assert!(fixture.bank().is_err());
        }
    }
}
