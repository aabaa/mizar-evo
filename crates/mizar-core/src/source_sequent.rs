//! Lowers immutable checked source sequents without inspecting source syntax.

use crate::core_ir::*;
pub use mizar_checker::source_sequent::{
    DefinitionExpr, DefinitionItem, DefinitionRole, DefinitionSequence, DefinitionStep,
    SourceSequentCheck,
};
use mizar_checker::type_checker::FormulaKind;
use std::collections::BTreeMap;

/// Preserves the checked definition, quantified theorem and authorized context.
pub fn lower_source_sequent(check: &SourceSequentCheck<'_>) -> Result<CoreIr, String> {
    let invalid = || "source-sequent.core.invalid_input".to_owned();
    let (predicate, theorem) = check.symbols();
    let (definition_range, theorem_range) = check.ranges();
    let source_binding = |context| {
        vec![CoreProvenance::new(
            CoreProvenancePhase::Checker,
            format!("source-sequent:source:{context:?}"),
        )]
    };
    // Imported occurrences enter this module at the citation. Retain their
    // original producer coordinates separately from the local Core anchor.
    let source_ref = |range: mizar_session::SourceRange, mut provenance: Vec<CoreProvenance>| {
        let anchor = if range.source_id == check.source().source_id() {
            range
        } else {
            if range.source_id != check.definition_source().source_id() {
                return Err(invalid());
            }
            provenance.push(CoreProvenance::new(
                CoreProvenancePhase::Checker,
                format!("source-sequent:import:{predicate:?}:{range:?}"),
            ));
            check.citation().ok_or_else(invalid)?
        };
        Ok(CoreSourceRef::direct(anchor).with_provenance(provenance))
    };
    let definition_source = source_ref(
        definition_range,
        source_binding(
            check
                .definition_source()
                .source_context()
                .ok_or_else(invalid)?,
        ),
    )?;
    let theorem_source = CoreSourceRef::direct(theorem_range).with_provenance(source_binding(
        check.source().source_context().ok_or_else(invalid)?,
    ));
    let bindings = check.bindings().collect::<Vec<_>>();
    if bindings
        .iter()
        .enumerate()
        .any(|(index, row)| index != row.0)
    {
        return Err(invalid());
    }
    let mut terms = CoreTermTable::new();
    let mut formulas = CoreFormulaTable::new();
    let mut source_map = CoreSourceMap::new();
    let mut term_bindings = Vec::new();
    for (index, range, binding) in check.terms() {
        if index != terms.len() || bindings.get(binding).is_none() {
            return Err(invalid());
        }
        let source = source_ref(
            range,
            vec![CoreProvenance::new(
                CoreProvenancePhase::Checker,
                format!("source-sequent:binding:{binding}"),
            )],
        )?;
        let id = terms.insert(CoreTerm::new(
            CoreTermKind::Var(CoreVarId::new(binding)),
            source.clone(),
        ));
        source_map.term_sources.insert(id, source);
        term_bindings.push(binding);
    }
    let mut guards = BTreeMap::new();
    for (index, kind, range, children, args) in check.formulas() {
        if index != formulas.len() {
            return Err(invalid());
        }
        let children = children
            .iter()
            .map(|child| {
                (*child < index)
                    .then_some(CoreFormulaId::new(*child))
                    .ok_or_else(invalid)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let term = |arg: usize| {
            terms
                .get(CoreTermId::new(arg))
                .map(|_| CoreTermId::new(arg))
                .ok_or_else(invalid)
        };
        let mut provenance = vec![CoreProvenance::new(
            CoreProvenancePhase::Checker,
            format!("source-sequent:formula:{index}"),
        )];
        let kind = match (kind, children.as_slice(), args) {
            (FormulaKind::TypeAssertion, [], [arg]) => {
                let binding = *term_bindings.get(*arg).ok_or_else(invalid)?;
                let (_, _, ty, _) = bindings.get(binding).ok_or_else(invalid)?;
                guards.entry(binding).or_insert(CoreFormulaId::new(index));
                CoreFormulaKind::TypePred {
                    subject: term(*arg)?,
                    ty: CoreTypePredicate::new(ty.as_str()),
                }
            }
            (FormulaKind::Membership, [], [element, set]) => {
                provenance.push(CoreProvenance::new(
                    CoreProvenancePhase::Checker,
                    check.membership().as_str(),
                ));
                CoreFormulaKind::Membership {
                    element: term(*element)?,
                    set: term(*set)?,
                }
            }
            (FormulaKind::PredicateApplication, [], [left, right]) => CoreFormulaKind::Atom {
                predicate: predicate.clone(),
                args: vec![term(*left)?, term(*right)?],
            },
            (FormulaKind::Conjunction, children, []) => CoreFormulaKind::And(children.to_vec()),
            (FormulaKind::Implication, [premise, conclusion], []) => CoreFormulaKind::Implies {
                premise: *premise,
                conclusion: *conclusion,
            },
            (FormulaKind::Biconditional, [left, right], []) => CoreFormulaKind::Iff {
                left: *left,
                right: *right,
            },
            (FormulaKind::Quantified, [body], variables) if !variables.is_empty() => {
                let binders = variables
                    .iter()
                    .map(|binding| {
                        let (_, name, _, range) = bindings.get(*binding).ok_or_else(invalid)?;
                        Ok(CoreBinder {
                            var: CoreVarId::new(*binding),
                            role: CoreVarRole::new("quantifier"),
                            ty_guard: Some(*guards.get(binding).ok_or_else(invalid)?),
                            source_name: Some((*name).to_owned()),
                            source: source_ref(*range, vec![])?,
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                CoreFormulaKind::Forall {
                    binders,
                    body: *body,
                }
            }
            _ => return Err(invalid()),
        };
        let source = source_ref(range, provenance)?;
        let id = formulas.insert(CoreFormula::new(kind, source.clone()));
        source_map.formula_sources.insert(id, source);
    }
    let root = |index| {
        formulas
            .get(CoreFormulaId::new(index))
            .map(|_| CoreFormulaId::new(index))
            .ok_or_else(invalid)
    };
    let (definition_root, theorem_root) = check.roots();
    let definition_root = root(definition_root)?;
    let theorem_root = root(theorem_root)?;
    let definiens = root(check.definiens())?;
    let mut items = CoreItemTable::new();
    let predicate_item = items.insert(CoreItem::new(
        predicate.clone(),
        CoreItemKind::Predicate,
        "public",
        definition_source.clone(),
    ));
    let mut theorem_item = CoreItem::new(
        theorem.clone(),
        CoreItemKind::Theorem,
        "public",
        theorem_source.clone(),
    );
    theorem_item.dependencies.push(predicate_item);
    let theorem_item = items.insert(theorem_item);
    source_map
        .item_sources
        .insert(predicate_item, definition_source.clone());
    source_map
        .item_sources
        .insert(theorem_item, theorem_source.clone());
    let mut definitions = CoreDefinitionTable::new();
    let params = check
        .parameters()
        .iter()
        .map(|binding| {
            let (_, name, _, range) = bindings.get(*binding).ok_or_else(invalid)?;
            Ok(CoreBinder {
                var: CoreVarId::new(*binding),
                role: CoreVarRole::new("definition-parameter"),
                ty_guard: Some(*guards.get(binding).ok_or_else(invalid)?),
                source_name: Some((*name).to_owned()),
                source: source_ref(*range, vec![])?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let definition = definitions.insert(CoreDefinition {
        owner: CoreDefinitionOwner::for_item(predicate_item),
        symbol: predicate.clone(),
        params,
        body: DefinitionBody::Formula(definiens),
        expansion: ExpansionPolicy::Transparent,
        correctness: Vec::new(),
        generated_dependencies: Vec::new(),
        source: definition_source.clone(),
    });
    source_map
        .definition_sources
        .insert(definition, definition_source);
    let mut obligation_seeds = ObligationSeedTable::new();
    let seed = obligation_seeds.insert(ObligationSeed {
        owner: theorem_item,
        kind: ObligationSeedKind::TheoremProof,
        goal: Some(theorem_root),
        context: if check.cited() {
            vec![definition_root]
        } else {
            Vec::new()
        },
        local_path: LocalProofOrProgramPath::new("proof/source-sequent"),
        label: None,
        semantic_origin: NormalizedSemanticOrigin::new(format!("{theorem:?}")),
        provenance: vec![CoreProvenance::new(
            CoreProvenancePhase::ProofSkeleton,
            "source-sequent",
        )],
        source: theorem_source.clone(),
        core_refs: vec![
            CoreNodeRef::Item(theorem_item),
            CoreNodeRef::Formula(theorem_root),
        ],
        status: ObligationSeedStatus::Active,
        diagnostics: Vec::new(),
    });
    source_map
        .obligation_sources
        .insert(seed, theorem_source.clone());
    let mut proof_nodes = CoreProofNodeTable::new();
    let terminal = proof_nodes.insert(CoreProofNode {
        kind: CoreProofNodeKind::TerminalGoal {
            obligation: seed,
            citations: if check.cited() {
                vec![CoreCitation::Symbol(predicate.clone())]
            } else {
                Vec::new()
            },
        },
        source: theorem_source.clone(),
        diagnostics: Vec::new(),
    });
    source_map
        .proof_sources
        .insert(terminal, theorem_source.clone());
    obligation_seeds
        .get_mut(seed)
        .ok_or_else(invalid)?
        .core_refs
        .push(CoreNodeRef::ProofNode(terminal));
    let mut proofs = CoreProofTable::new();
    proofs.insert(CoreProof {
        item: theorem_item,
        proposition: theorem_root,
        root: terminal,
        status: CoreProofStatus::PendingAutomaticProof,
        source: theorem_source,
    });
    CoreIr::try_new(CoreIrParts {
        source_id: check.source().source_id(),
        module_id: check.source().module().clone(),
        items,
        terms,
        formulas,
        definitions,
        proofs,
        proof_nodes,
        algorithms: CoreAlgorithmTable::new(),
        algorithm_statements: CoreAlgorithmStmtTable::new(),
        generated: GeneratedOriginTable::new(),
        obligation_seeds,
        source_map,
        diagnostics: CoreDiagnosticTable::new(),
    })
    .map_err(|error| error.to_string())
}
