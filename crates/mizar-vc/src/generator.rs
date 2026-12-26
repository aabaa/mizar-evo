//! Verification-condition generation candidates.
//!
//! This module implements the task-6 and task-7 slices specified in
//! [generator.md](../../../doc/design/mizar-vc/en/generator.md): core
//! theorem/definition/generated candidates and the currently explicit
//! goal-bearing algorithm candidates from flow-derived obligation seeds.

use crate::vc_ir::{
    AnchorCompleteness, AnchorIngredient, AnchorLabel, AnchorLabelRole, AnchorOwner,
    CanonicalSortKey, CollectionLoopObligation, ContextEntry, ContextEntryId, ContextEntryKind,
    DefinitionOpacityOverride, DefinitionUnfoldRequest, GenerationSchemaVersion, LocalContext,
    LoopInvariantPhase, PolicyKey, PolicyValue, PremiseRef, ProofHint, RangeLoopObligation,
    RegistrationCorrectnessKind, SeedAccounting, SeedIntakeMapping, SeedIntakeTable,
    SeedNoVcReason, SeedOriginRef, SeedVcMapping, SeedVcRef, VcFormulaRef, VcId, VcIr, VcIrError,
    VcKind, VcModuleRef, VcProvenance, VcProvenancePhase, VcSchemaVersion, VcSet, VcSetParts,
    VcSourceRef, VcStatus, VcText, VerifierPolicyInput, canonical_goal_hash_marker,
    hash_marker_for_payload, local_context_hash_marker,
};
use mizar_core::{
    control_flow::{
        AssertionPlacement, ContractSiteKind, ContractSitePlacement, ControlFlowExitKind,
        ControlFlowId, ControlFlowIr, ControlFlowObligationSite, ControlFlowObligationSiteKind,
        ControlFlowOutput, LoopInvariantPlacement, ObligationHandoffId, ObligationHandoffOrigin,
        ObligationSeedHandoff,
    },
    core_ir::{
        CoreAlgorithmId, CoreFormulaId, CoreNodeRef, CoreSourceAnchor, CoreSourceRef, CoreTermId,
        CoreVarId, LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeed,
        ObligationSeedKind, ObligationSeedStatus,
    },
};
use mizar_session::{BuildSnapshotId, SourceId, SourceRange};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt::{self, Write as _},
};

mod task180;

pub use task180::{ExactTask180VcError, ExactTask180VcInput, generate_exact_task180_vc};

/// Generate equality obligations for a staged, set-guarded copy program.
/// Each side is the representative of a symbolic value, local to this run.
/// The consumer must establish every equality before using the returned
/// parameter index. This produces no proof evidence or executable authority.
pub fn generate_set_copy_conditions(
    core: &mizar_core::core_ir::CoreIr,
    mut require: impl FnMut(VcKind, CoreFormulaId, usize, usize) -> Result<(), String>,
) -> Result<usize, String> {
    use mizar_core::core_ir::{
        CoreAlgorithmStmtKind as S, CoreFormulaKind as F, CoreTermKind as T,
    };
    let invalid = || "unsupported linked verification".to_owned();
    let mut entries = core.algorithms().iter();
    let (_, entry) = entries.next().ok_or_else(invalid)?;
    let result = entry.result.as_ref().ok_or_else(invalid)?.var;
    if entries.next().is_some() || !entry.contracts.requires.is_empty() {
        return Err(invalid());
    }
    let stmt = |id| {
        core.algorithm_statements()
            .get(id)
            .map(|s| &s.kind)
            .ok_or_else(invalid)
    };
    let formula = |id| core.formulas().get(id).map(|f| &f.kind).ok_or_else(invalid);
    let var = |id| match core.terms().get(id).map(|t| &t.kind) {
        Some(T::Var(v)) => Ok(*v),
        _ => Err(invalid()),
    };
    let equality = |id| match formula(id)? {
        F::Equals { left, right } => Ok((var(*left)?, var(*right)?)),
        _ => Err(invalid()),
    };
    type State = BTreeMap<CoreVarId, usize>;
    let read = |state: &State, v| state.get(&v).copied().ok_or_else(invalid);
    let assume = |state: &mut State, (x, y)| -> Result<(), String> {
        let (a, b) = (read(state, x)?, read(state, y)?);
        for value in state.values_mut() {
            if *value == b {
                *value = a;
            }
        }
        Ok(())
    };
    let mut state = State::new();
    for (index, p) in entry.params.iter().enumerate() {
        if p.var == result || state.insert(p.var, index).is_some() {
            return Err(invalid());
        }
    }
    let mut fresh = state.len();
    let mut mutable = BTreeSet::new();
    let (last, before) = entry.statements.split_last().ok_or_else(invalid)?;
    for &id in before {
        let write = |id| match stmt(id)? {
            S::AssignLocal { target, value } if mutable.contains(target) => {
                Ok((*target, var(*value)?))
            }
            _ => Err(invalid()),
        };
        match stmt(id)? {
            S::Let {
                binder,
                value: Some(value),
                ghost: false,
            } => {
                let source = read(&state, var(*value)?)?;
                if binder.var == result || state.insert(binder.var, source).is_some() {
                    return Err(invalid());
                }
                match binder.role.as_str() {
                    "local:var" => {
                        mutable.insert(binder.var);
                    }
                    "local:const" => {}
                    _ => return Err(invalid()),
                }
            }
            S::AssignLocal { .. } => {
                let (target, from) = write(id)?;
                state.insert(target, read(&state, from)?);
            }
            S::While {
                condition,
                invariants,
                decreasing,
                body,
            } if decreasing.is_empty() && !body.is_empty() => {
                let F::Not(test) = formula(*condition)? else {
                    return Err(invalid());
                };
                let guard = equality(*test)?;
                let mut pending: Vec<_> = invariants.iter().rev().copied().collect();
                let mut clauses = Vec::new();
                while let Some(clause) = pending.pop() {
                    if let F::And(parts) = formula(clause)? {
                        if parts.is_empty() || parts.iter().any(|p| p.index() >= clause.index()) {
                            return Err(invalid());
                        }
                        pending.extend(parts.iter().rev().copied());
                    } else {
                        clauses.push((clause, equality(clause)?));
                    }
                }
                let invariant = |phase| VcKind::LoopInvariant { phase };
                for &(clause, (x, y)) in &clauses {
                    require(
                        invariant(LoopInvariantPhase::Entry),
                        clause,
                        read(&state, x)?,
                        read(&state, y)?,
                    )?;
                }

                // Cut at an arbitrary boundary. Forget all written values
                // together, retaining aliases among the untouched bindings.
                let steps = body
                    .iter()
                    .copied()
                    .map(write)
                    .collect::<Result<Vec<_>, _>>()?;
                for &(target, _) in &steps {
                    state.insert(target, fresh);
                    fresh += 1;
                }
                for &(_, pair) in &clauses {
                    assume(&mut state, pair)?;
                }
                // Compute one simultaneous substitution from sequential
                // writes. After k bodies v reads the head value of W^k(v).
                let mut sources = state.keys().map(|&v| (v, v)).collect::<BTreeMap<_, _>>();
                for (target, from) in steps {
                    let source = *sources.get(&from).ok_or_else(invalid)?;
                    sources.insert(target, source);
                }
                let next = |v| sources.get(&v).copied().ok_or_else(invalid);
                // Prove preservation even without exploiting the disequality.
                for &(clause, (x, y)) in &clauses {
                    require(
                        invariant(LoopInvariantPhase::Preservation),
                        clause,
                        read(&state, next(x)?)?,
                        read(&state, next(y)?)?,
                    )?;
                }
                // Find a finite bound on iterations. Track variable identities,
                // since equal values now may come from distinct sources later.
                // A cycle without a guaranteed false guard fails the goal.
                let mut pair = guard;
                let mut seen = BTreeSet::new();
                loop {
                    pair = (next(pair.0)?, next(pair.1)?);
                    let (a, b) = (read(&state, pair.0)?, read(&state, pair.1)?);
                    if a == b || !seen.insert(pair) {
                        require(VcKind::Termination, *test, a, b)?;
                        break;
                    }
                }
                // Include the zero-trip exit. No body-only facts escape.
                assume(&mut state, guard)?;
            }
            _ => return Err(invalid()),
        }
    }
    let S::Return(Some(value)) = stmt(*last)? else {
        return Err(invalid());
    };
    let returned = read(&state, var(*value)?)?;
    for &clause in &entry.contracts.ensures {
        let (left, right) = equality(clause)?;
        if left != result || !entry.params.iter().any(|p| p.var == right) {
            return Err(invalid());
        }
        require(
            VcKind::AlgorithmPostcondition,
            clause,
            returned,
            read(&state, right)?,
        )?;
    }
    entry
        .params
        .iter()
        .position(|p| state[&p.var] == returned)
        .ok_or_else(invalid)
}

/// Materialize the same checked Core and complete raw inventory for proof and export.
pub fn generate_source_sequent(
    check: &mizar_core::source_sequent::SourceSequentCheck<'_>,
    snapshot: BuildSnapshotId,
) -> Result<(mizar_core::core_ir::CoreIr, VcSet), String> {
    let core = mizar_core::source_sequent::lower_source_sequent(check)?;
    let vcs = generate_source_theorem_vcs(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("m-seq"),
        &VcSchemaVersion::new("m-seq"),
    )?;
    Ok((core, vcs))
}

/// Generates the original raw generic VC graph without theorem-profile validation.
pub fn generate_source_theorem_vcs(
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
) -> Result<VcSet, String> {
    let flow = mizar_core::control_flow::build_control_flow_ir(core);
    let handoff = mizar_core::control_flow::build_obligation_seed_handoff(core, &flow);
    let intake = SeedIntakeTable::try_from_handoff(&handoff).map_err(|error| error.to_string())?;
    let package = core.module_id().package().as_str();
    let path = core.module_id().path().as_str();
    let candidates = CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
        schema_version: generation_schema,
        module: &VcModuleRef::new(format!(
            "package={}:{};module={}:{}",
            package.len(),
            package,
            path.len(),
            path
        )),
        intake: &intake,
        handoff: &handoff,
        flow_output: Some(&flow),
    })
    .map_err(|error| error.to_string())?;
    CoreGenerationCandidateSet::try_normalize(VcNormalizationInput {
        schema_version: vc_schema,
        snapshot,
        source: core.source_id(),
        candidates: &candidates,
    })
    .map_err(|error| error.to_string())
}

/// Generates one open symbolic request from the bounded source computation theorem.
pub fn generate_source_computation_request(
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
) -> Result<VcSet, String> {
    use mizar_core::{
        control_flow::{ObligationHandoffEntry, ObligationHandoffTable},
        core_ir::{
            CoreFormulaKind, CoreItemKind, CoreItemStatus, CoreProofNodeKind, CoreProofStatus,
            CoreProvenance, CoreProvenancePhase, CoreTermKind,
        },
    };
    let invalid = || "computation.unsupported_core_request".to_owned();
    let range = |source: &CoreSourceRef| match source.anchor {
        CoreSourceAnchor::SourceRange(range)
            if range.source_id == core.source_id() && range.start < range.end =>
        {
            Ok(range)
        }
        _ => Err(invalid()),
    };
    if core.items().len() != 1
        || core.terms().len() != 2
        || core.formulas().len() != 1
        || core.proofs().len() != 1
        || core.proof_nodes().len() != 1
        || core.obligation_seeds().len() != 1
        || !core.algorithms().is_empty()
        || !core.algorithm_statements().is_empty()
        || !core.definitions().is_empty()
        || !core.generated().is_empty()
        || !core.diagnostics().is_empty()
    {
        return Err(invalid());
    }
    let (proof_id, proof) = core.proofs().iter().next().ok_or_else(invalid)?;
    let theorem = core.items().get(proof.item).ok_or_else(invalid)?;
    let terminal = core.proof_nodes().get(proof.root).ok_or_else(invalid)?;
    let CoreProofNodeKind::ComputationGoal { obligation, steps } = &terminal.kind else {
        return Err(invalid());
    };
    let seed = core
        .obligation_seeds()
        .get(*obligation)
        .ok_or_else(invalid)?;
    let formula = core.formulas().get(proof.proposition).ok_or_else(invalid)?;
    let CoreFormulaKind::Equals { left, right } = formula.kind else {
        return Err(invalid());
    };
    let left_term = core.terms().get(left).ok_or_else(invalid)?;
    let right_term = core.terms().get(right).ok_or_else(invalid)?;
    let mut refs = vec![
        CoreNodeRef::Item(proof.item),
        CoreNodeRef::Proof(proof_id),
        CoreNodeRef::ProofNode(proof.root),
        CoreNodeRef::Formula(proof.proposition),
    ];
    refs.sort();
    if theorem.kind != CoreItemKind::Theorem
        || theorem.status != CoreItemStatus::Valid
        || theorem.visibility.as_str() != "public"
        || theorem.symbol.module() != core.module_id()
        || !theorem.dependencies.is_empty()
        || !theorem.diagnostics.is_empty()
        || proof.status != CoreProofStatus::PendingAutomaticProof
        || !terminal.diagnostics.is_empty()
        || seed.owner != proof.item
        || seed.kind != ObligationSeedKind::TheoremProof
        || seed.status != ObligationSeedStatus::Active
        || seed.goal != Some(proof.proposition)
        || !seed.context.is_empty()
        || seed.label.is_some()
        || !seed.diagnostics.is_empty()
        || seed.core_refs != refs
        || left == right
        || left_term.kind != CoreTermKind::Numeral("0".into())
        || right_term.kind != CoreTermKind::Numeral("0".into())
        || steps.is_empty()
        || !steps.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(invalid());
    }
    let key = format!("checker/theorem/{}", theorem.symbol.fqn().as_str());
    let checker =
        |suffix: &str| CoreProvenance::new(CoreProvenancePhase::Checker, format!("{key}/{suffix}"));
    let mut owner_provenance = vec![
        checker("owner"),
        CoreProvenance::new(
            CoreProvenancePhase::Resolver,
            format!("resolver/theorem/{}", theorem.symbol.fqn().as_str()),
        ),
    ];
    owner_provenance.sort();
    let mut terminal_provenance = vec![
        checker("skeleton/terminal"),
        CoreProvenance::new(
            CoreProvenancePhase::ProofSkeleton,
            format!("{key}/skeleton"),
        ),
    ];
    terminal_provenance.sort();
    if theorem.source.provenance != owner_provenance
        || proof.source.provenance != [checker("skeleton/proof")]
        || formula.source.provenance != [checker("equality")]
        || left_term.source.provenance != [checker("term")]
        || right_term.source.provenance != [checker("term")]
        || terminal.source.provenance != terminal_provenance
        || seed.source != terminal.source
        || seed.provenance != [checker("skeleton/terminal")]
        || seed.local_path.as_str() != format!("proof/{}", theorem.symbol.fqn().as_str())
        || seed.semantic_origin.as_str() != format!("{}.proof", theorem.symbol.fqn().as_str())
    {
        return Err(invalid());
    }
    let owner_range = range(&theorem.source)?;
    let goal_range = range(&formula.source)?;
    let left_range = range(&left_term.source)?;
    let right_range = range(&right_term.source)?;
    let request_range = range(&terminal.source)?;
    if range(&proof.source)? != owner_range
        || goal_range.start <= owner_range.start
        || request_range.end >= owner_range.end
        || goal_range.end >= request_range.start
        || goal_range.start != left_range.start
        || goal_range.end != right_range.end
        || left_range.end >= right_range.start
        || left_range.end - left_range.start != 1
        || right_range.end - right_range.start != 1
    {
        return Err(invalid());
    }
    let mut entries = ObligationHandoffTable::new();
    let id = entries.insert(ObligationHandoffEntry {
        seed: seed.clone(),
        origin: ObligationHandoffOrigin::ExistingCore { seed: *obligation },
        flow_site: None,
    });
    let handoff = ObligationSeedHandoff {
        entries,
        source_map: BTreeMap::from([(id, seed.source.clone())]),
    };
    let intake = SeedIntakeTable::try_from_handoff(&handoff).map_err(|error| error.to_string())?;
    let package = core.module_id().package().as_str();
    let path = core.module_id().path().as_str();
    let module = VcModuleRef::new(format!(
        "package={}:{};module={}:{}",
        package.len(),
        package,
        path.len(),
        path
    ));
    let mut candidates = CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
        schema_version: generation_schema,
        module: &module,
        intake: &intake,
        handoff: &handoff,
        flow_output: None,
    })
    .map_err(|error| error.to_string())?;
    let [candidate] = candidates.candidates.as_mut_slice() else {
        return Err(invalid());
    };
    candidate.proof_hint = Some(ProofHint {
        citations: Vec::new(),
        unfold_requests: Vec::new(),
        premise_restrictions: Vec::new(),
        solver: None,
        max_axioms: None,
        timeout: None,
        computation: Some(crate::vc_ir::ComputationHint::SymbolicRequest(
            crate::vc_ir::ProofHintKey::new(format!("by-computation(steps:{steps})")),
        )),
        provenance: source_provenance(seed, &terminal.source),
    });
    candidate.source.related = vec![
        theorem.source.clone(),
        formula.source.clone(),
        left_term.source.clone(),
        right_term.source.clone(),
    ];
    CoreGenerationCandidateSet::try_normalize(VcNormalizationInput {
        schema_version: vc_schema,
        snapshot,
        source: core.source_id(),
        candidates: &candidates,
    })
    .map_err(|error| error.to_string())
}

/// Expands an authenticated local existential registration and its independent set gate.
pub fn generate_source_existential_registration(
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
) -> Result<VcSet, String> {
    use crate::vc_ir::{
        ExpandedVcRef, ExpansionSchemaVersion, VcGeneratedFormula, VcGeneratedFormulaId,
        VcGeneratedFormulaKind, VcGeneratedFormulaShape,
    };
    use mizar_core::core_ir::*;
    let invalid = || "registration.vc.invalid_source_graph".to_owned();
    let range = |source: &CoreSourceRef| match source.anchor {
        CoreSourceAnchor::SourceRange(r) if r.source_id == core.source_id() && r.start < r.end => {
            Ok(r)
        }
        _ => Err(invalid()),
    };
    let contains = |outer: &CoreSourceRef, inner: &CoreSourceRef| -> Result<bool, String> {
        let (a, b) = (range(outer)?, range(inner)?);
        Ok(a.start <= b.start && b.end <= a.end)
    };
    let count = core.proofs().len();
    let definition_count = match count {
        1 => 1,
        3 => 2,
        _ => return Err(invalid()),
    };
    if core.items().len() != count + definition_count
        || core.definitions().len() != definition_count
        || core.generated().len() != count
        || core.proof_nodes().len() != 7 * count
        || core.terms().len() != definition_count + 4 * count
        || core.obligation_seeds().len() != 2 * count
        || !core.algorithms().is_empty()
        || !core.algorithm_statements().is_empty()
        || !core.diagnostics().is_empty()
    {
        return Err(invalid());
    }
    for (_, item) in core.items().iter() {
        if item.status != CoreItemStatus::Valid
            || item.symbol.module() != core.module_id()
            || item.visibility.as_str() != "public"
            || !item.dependencies.is_empty()
            || !item.diagnostics.is_empty()
        {
            return Err(invalid());
        }
    }
    let mut expected_formulas = BTreeSet::new();
    let mut expected_terms = BTreeSet::new();
    let mut expected_nodes = BTreeSet::new();
    let mut expected_seeds = BTreeSet::new();
    let mut patterns = BTreeSet::new();
    let mut binders_seen = BTreeSet::new();
    let mut generated_formulas = Vec::new();
    let mut vcs = Vec::new();
    let mut seed_accounting = Vec::new();
    let shared_formal = core
        .definitions()
        .iter()
        .next()
        .and_then(|(_, d)| d.params.first())
        .ok_or_else(invalid)?;
    binders_seen.insert(shared_formal.var);
    let mut previous_end = 0;
    for (proof_id, proof) in core.proofs().iter() {
        let owner = core.items().get(proof.item).ok_or_else(invalid)?;
        if range(&owner.source)?.start < previous_end {
            return Err(invalid());
        }
        previous_end = range(&owner.source)?.end;
        let origins = core
            .generated()
            .iter()
            .filter(|(_, origin)| origin.owner == proof.item)
            .collect::<Vec<_>>();
        let [(origin_id, origin)] = origins.as_slice() else {
            return Err(invalid());
        };
        let origin_id = *origin_id;
        let functor = origin.functor.as_ref().ok_or_else(invalid)?;
        if owner.kind != CoreItemKind::Registration
            || proof.status != CoreProofStatus::PendingAutomaticProof
            || origin.kind != GeneratedOriginKind::StableChoice
            || origin.key.as_str() != "choice:builtin.set"
            || !origin.params.is_empty()
            || origin.source != proof.source
            || origin.evidence.len() != 2
            || origin
                .evidence
                .iter()
                .any(|p| p.phase != CoreProvenancePhase::Checker)
            || functor.module() != core.module_id()
            || functor.local().as_str() != format!("{}::$choice_set", owner.symbol.local().as_str())
            || functor.fqn().as_str() != format!("{}::$choice_set", owner.symbol.fqn().as_str())
            || !contains(&owner.source, &proof.source)?
        {
            return Err(invalid());
        }
        let node = |id| core.proof_nodes().get(id).ok_or_else(invalid);
        let root = node(proof.root)?;
        let CoreProofNodeKind::CurrentGoal { thesis, child } = root.kind else {
            return Err(invalid());
        };
        let sequence = node(child)?;
        let CoreProofNodeKind::Sequence { children } = &sequence.kind else {
            return Err(invalid());
        };
        let [n_current, type_step, attr_step, terminal] = children.as_slice() else {
            return Err(invalid());
        };
        let nc = node(*n_current)?;
        let CoreProofNodeKind::CurrentGoal {
            thesis: n_goal,
            child: n_terminal,
        } = nc.kind
        else {
            return Err(invalid());
        };
        let nt = node(n_terminal)?;
        let CoreProofNodeKind::TerminalGoal {
            obligation: n_id,
            citations: n_citations,
        } = &nt.kind
        else {
            return Err(invalid());
        };
        for id in [
            proof.root, child, *n_current, n_terminal, *type_step, *attr_step, *terminal,
        ] {
            if !expected_nodes.insert(id) {
                return Err(invalid());
            }
        }
        let terminal = node(*terminal)?;
        let CoreProofNodeKind::TerminalGoal {
            obligation: parent_id,
            citations,
        } = &terminal.kind
        else {
            return Err(invalid());
        };
        let type_step = node(*type_step)?;
        let attr_step = node(*attr_step)?;
        let CoreProofNodeKind::Step {
            label: type_label,
            formula: witness_formula,
            justification: type_justification,
        } = &type_step.kind
        else {
            return Err(invalid());
        };
        let CoreProofNodeKind::Step {
            label: attr_label,
            formula: terminal_formula,
            justification: attr_justification,
        } = &attr_step.kind
        else {
            return Err(invalid());
        };
        let parent = core
            .obligation_seeds()
            .get(*parent_id)
            .ok_or_else(invalid)?;
        let nonempty = core.obligation_seeds().get(*n_id).ok_or_else(invalid)?;
        let required = parent
            .core_refs
            .iter()
            .filter_map(|reference| match reference {
                CoreNodeRef::Definition(id) => Some(*id),
                _ => None,
            })
            .collect::<Vec<_>>();
        if required.is_empty()
            || required.len() > definition_count
            || required.windows(2).any(|pair| pair[0] >= pair[1])
            || !expected_seeds.insert(*parent_id)
            || !expected_seeds.insert(*n_id)
        {
            return Err(invalid());
        }
        let definitions = required
            .iter()
            .map(|id| {
                let definition = core.definitions().get(*id).ok_or_else(invalid)?;
                let attribute = core
                    .items()
                    .get(definition.owner.item().ok_or_else(invalid)?)
                    .ok_or_else(invalid)?;
                let [formal] = definition.params.as_slice() else {
                    return Err(invalid());
                };
                let DefinitionBody::Formula(body) = definition.body else {
                    return Err(invalid());
                };
                if attribute.kind != CoreItemKind::Attribute
                    || definition.symbol != attribute.symbol
                    || definition.source != attribute.source
                    || definition.expansion != ExpansionPolicy::Transparent
                    || !definition.correctness.is_empty()
                    || !definition.generated_dependencies.is_empty()
                    || formal.role.as_str() != "definition-parameter"
                    || formal.source_name.is_some()
                    || !formal.source.provenance.is_empty()
                    || formal.var != shared_formal.var
                    || formal.source != shared_formal.source
                    || range(&attribute.source)?.end > range(&owner.source)?.start
                    || range(&formal.source)?.end > range(&attribute.source)?.start
                {
                    return Err(invalid());
                }
                Ok((*id, definition, attribute, formal, body))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let pattern = definitions
            .iter()
            .map(|(_, _, a, _, _)| a.symbol.clone())
            .collect::<BTreeSet<_>>();
        if pattern.len() != definitions.len() || !patterns.insert(pattern) {
            return Err(invalid());
        }
        let expected_citations = definitions
            .iter()
            .map(|(_, _, attribute, _, _)| {
                CoreCitation::Label(CoreLabelRef::new(format!(
                    "definition:{}",
                    attribute.symbol.fqn().as_str()
                )))
            })
            .collect::<Vec<_>>();
        if thesis != proof.proposition
            || parent.goal != Some(thesis)
            || nonempty.goal != Some(n_goal)
            || parent.kind != ObligationSeedKind::CheckerInitial
            || nonempty.kind != ObligationSeedKind::GeneratedNonEmptiness
            || parent.local_path.as_str() != "registration/existence"
            || nonempty.local_path.as_str() != "registration/choice-nonempty"
            || parent.semantic_origin != nonempty.semantic_origin
            || parent.semantic_origin.as_str().is_empty()
            || !n_citations.is_empty()
            || citations != &expected_citations
            || attr_justification.citations != *citations
            || type_justification.citations != [CoreCitation::Generated(origin_id)]
            || type_label.is_some()
            || attr_label.is_some()
            || type_justification.source != type_step.source
            || attr_justification.source != attr_step.source
            || terminal.source != attr_step.source
            || nonempty.source != proof.source
            || [&root.source, &sequence.source, &nc.source, &nt.source]
                .iter()
                .any(|s| **s != proof.source)
            || !contains(&parent.source, &proof.source)?
            || !contains(&owner.source, &parent.source)?
            || !contains(&proof.source, &type_step.source)?
            || !contains(&proof.source, &terminal.source)?
            || range(&type_step.source)?.end > range(&terminal.source)?.start
        {
            return Err(invalid());
        }
        for seed in [parent, nonempty] {
            if seed.owner != proof.item
                || seed.status != ObligationSeedStatus::Active
                || !seed.context.is_empty()
                || seed.label.is_some()
                || !seed.diagnostics.is_empty()
                || seed.provenance != seed.source.provenance
            {
                return Err(invalid());
            }
        }
        let formula = |id| core.formulas().get(id).ok_or_else(invalid);
        let term = |id| core.terms().get(id).ok_or_else(invalid);
        let CoreFormulaKind::Exists {
            binders,
            body: conjunction,
        } = &formula(thesis)?.kind
        else {
            return Err(invalid());
        };
        let [x] = binders.as_slice() else {
            return Err(invalid());
        };
        let CoreFormulaKind::Exists {
            binders,
            body: n_body,
        } = &formula(n_goal)?.kind
        else {
            return Err(invalid());
        };
        let [z] = binders.as_slice() else {
            return Err(invalid());
        };
        if !binders_seen.insert(x.var)
            || !binders_seen.insert(z.var)
            || x.var == z.var
            || x.ty_guard.is_some()
            || z.ty_guard.is_some()
            || x.source_name.is_some()
            || z.source_name.is_some()
            || x.role.as_str() != "registration-witness"
            || z.role.as_str() != "choice-nonempty"
            || x.source != owner.source
            || z.source != proof.source
        {
            return Err(invalid());
        }
        let CoreFormulaKind::And(conjuncts) = &formula(*conjunction)?.kind else {
            return Err(invalid());
        };
        let [parent_guard, parent_attributes @ ..] = conjuncts.as_slice() else {
            return Err(invalid());
        };
        if parent_attributes.len() != definitions.len() {
            return Err(invalid());
        }
        let type_subject = |id| match &formula(id)?.kind {
            CoreFormulaKind::TypePred { subject, ty } if ty.as_str() == "builtin.set" => {
                Ok(*subject)
            }
            _ => Err(invalid()),
        };
        let xt = type_subject(*parent_guard)?;
        let zt = type_subject(*n_body)?;
        let w = type_subject(*witness_formula)?;
        let terminal_attributes = match &formula(*terminal_formula)?.kind {
            CoreFormulaKind::Atom { .. } if definitions.len() == 1 => vec![*terminal_formula],
            CoreFormulaKind::And(attributes) if definitions.len() == 2 && attributes.len() == 2 => {
                attributes.clone()
            }
            _ => return Err(invalid()),
        };
        let CoreFormulaKind::Atom { args, .. } = &formula(terminal_attributes[0])?.kind else {
            return Err(invalid());
        };
        let [w1] = args.as_slice() else {
            return Err(invalid());
        };
        if xt == zt
            || w == *w1
            || term(xt)?.kind != CoreTermKind::Var(x.var)
            || term(zt)?.kind != CoreTermKind::Var(z.var)
            || term(xt)?.source != owner.source
            || term(zt)?.source != proof.source
            || term(w)?.kind
                != (CoreTermKind::Apply {
                    functor: functor.clone(),
                    args: Vec::new(),
                })
            || term(*w1)?.kind != term(w)?.kind
            || !contains(&type_step.source, &term(w)?.source)?
            || !contains(&terminal.source, &term(*w1)?.source)?
        {
            return Err(invalid());
        }
        expected_terms.extend([xt, zt, w, *w1]);
        for (witness, evidence) in [w, *w1].into_iter().zip(&origin.evidence) {
            let witness = term(witness)?;
            let [provenance] = witness.source.provenance.as_slice() else {
                return Err(invalid());
            };
            let node = provenance
                .key
                .as_str()
                .strip_prefix("registration/source-node#")
                .and_then(|node| node.parse::<usize>().ok())
                .ok_or_else(invalid)?;
            if evidence
                != &CoreProvenance::new(
                    CoreProvenancePhase::Checker,
                    format!(
                        "builtin-set-choice:Node(TypedNodeId({node})):{:?}",
                        range(&witness.source)?
                    ),
                )
            {
                return Err(invalid());
            }
        }
        let find = |kind: CoreFormulaKind| -> Result<CoreFormulaId, String> {
            let found = core
                .formulas()
                .iter()
                .filter(|(_, f)| f.kind == kind)
                .map(|(id, _)| id)
                .collect::<Vec<_>>();
            match found.as_slice() {
                [id] => Ok(*id),
                _ => Err(invalid()),
            }
        };
        let mut definition_formulas = Vec::new();
        let mut witness_attributes = Vec::new();
        for ((_, _, attribute, formal, body), (parent_attribute, terminal_attribute)) in definitions
            .iter()
            .zip(parent_attributes.iter().zip(&terminal_attributes))
        {
            let v = type_subject(formal.ty_guard.ok_or_else(invalid)?)?;
            if v == xt
                || v == zt
                || term(v)?.kind != CoreTermKind::Var(formal.var)
                || term(v)?.source != formal.source
                || formula(*parent_attribute)?.kind
                    != (CoreFormulaKind::Atom {
                        predicate: attribute.symbol.clone(),
                        args: vec![xt],
                    })
                || formula(*terminal_attribute)?.kind
                    != (CoreFormulaKind::Atom {
                        predicate: attribute.symbol.clone(),
                        args: vec![*w1],
                    })
            {
                return Err(invalid());
            }
            expected_terms.insert(v);
            let formal_attribute = find(CoreFormulaKind::Atom {
                predicate: attribute.symbol.clone(),
                args: vec![v],
            })?;
            let witness_attribute = find(CoreFormulaKind::Atom {
                predicate: attribute.symbol.clone(),
                args: vec![w],
            })?;
            let eq = find(CoreFormulaKind::Equals { left: v, right: v })?;
            if *body != eq && formula(*body)?.kind != CoreFormulaKind::Not(eq) {
                return Err(invalid());
            }
            expected_formulas.extend([
                formal.ty_guard.unwrap(),
                *body,
                eq,
                *parent_attribute,
                *terminal_attribute,
                formal_attribute,
                witness_attribute,
            ]);
            for (id, source) in [
                (formal.ty_guard.unwrap(), &attribute.source),
                (formal_attribute, &attribute.source),
                (*parent_attribute, &owner.source),
                (*terminal_attribute, &terminal.source),
                (witness_attribute, &type_step.source),
            ] {
                if &formula(id)?.source != source {
                    return Err(invalid());
                }
            }
            if !contains(&attribute.source, &formula(eq)?.source)?
                || !contains(&attribute.source, &formula(*body)?.source)?
            {
                return Err(invalid());
            }
            definition_formulas.push((formal.ty_guard.unwrap(), formal_attribute, *body));
            witness_attributes.push(witness_attribute);
        }
        expected_formulas.extend([
            *parent_guard,
            *conjunction,
            thesis,
            *n_body,
            n_goal,
            *witness_formula,
            *terminal_formula,
        ]);
        for (ids, source) in [
            (vec![*parent_guard, *conjunction, thesis], &owner.source),
            (vec![*n_body, n_goal], &proof.source),
            (vec![*witness_formula], &type_step.source),
            (vec![*terminal_formula], &terminal.source),
        ] {
            if ids
                .into_iter()
                .any(|id| !formula(id).is_ok_and(|f| &f.source == source))
            {
                return Err(invalid());
            }
        }
        let expected_refs = std::iter::once(CoreNodeRef::Item(proof.item))
            .chain(required.iter().copied().map(CoreNodeRef::Definition))
            .chain([
                CoreNodeRef::Generated(origin_id),
                CoreNodeRef::Term(w),
                CoreNodeRef::Term(*w1),
                CoreNodeRef::ObligationSeed(*n_id),
                CoreNodeRef::Formula(thesis),
                CoreNodeRef::Formula(*witness_formula),
                CoreNodeRef::Formula(*terminal_formula),
                CoreNodeRef::Proof(proof_id),
                CoreNodeRef::ProofNode(proof.root),
            ])
            .collect::<Vec<_>>();
        if parent.core_refs != expected_refs
            || nonempty.core_refs
                != [
                    CoreNodeRef::Item(proof.item),
                    CoreNodeRef::Generated(origin_id),
                    CoreNodeRef::Formula(n_goal),
                ]
        {
            return Err(invalid());
        }
        let mut provenance = generator_provenance(parent, "source-existential-registration");
        provenance.push(VcProvenance {
            phase: VcProvenancePhase::CoreHandoff,
            key: VcText::new(format!(
                "parent-refs={:?};nonempty-refs={:?}",
                parent.core_refs, nonempty.core_refs
            )),
            core: None,
        });
        let mut generated = |shape, kind| {
            let id = VcGeneratedFormulaId::new(generated_formulas.len());
            generated_formulas.push(VcGeneratedFormula {
                id,
                kind,
                shape,
                provenance: provenance.clone(),
            });
            VcFormulaRef::Generated(id)
        };
        // This fact is licensed only after replay of the independent bare-set inhabitation gate.
        let choice_type = generated(
            VcGeneratedFormulaShape::Ref(VcFormulaRef::Core(*witness_formula)),
            VcGeneratedFormulaKind::GeneratedTypeObligation,
        );
        let mut guarded_definitions = Vec::new();
        for (guard, formal_attribute, body) in definition_formulas {
            let not_guard = generated(
                VcGeneratedFormulaShape::Not(VcFormulaRef::Core(guard)),
                VcGeneratedFormulaKind::NegatedPremise,
            );
            let not_attribute = generated(
                VcGeneratedFormulaShape::Not(VcFormulaRef::Core(formal_attribute)),
                VcGeneratedFormulaKind::NegatedPremise,
            );
            let not_body = generated(
                VcGeneratedFormulaShape::Not(VcFormulaRef::Core(body)),
                VcGeneratedFormulaKind::NegatedPremise,
            );
            let forward = generated(
                VcGeneratedFormulaShape::Or(vec![not_attribute, VcFormulaRef::Core(body)]),
                VcGeneratedFormulaKind::Conjunction,
            );
            let backward = generated(
                VcGeneratedFormulaShape::Or(vec![not_body, VcFormulaRef::Core(formal_attribute)]),
                VcGeneratedFormulaKind::Conjunction,
            );
            let equivalent = generated(
                VcGeneratedFormulaShape::And(vec![forward, backward]),
                VcGeneratedFormulaKind::Conjunction,
            );
            let guarded_definition = generated(
                VcGeneratedFormulaShape::Or(vec![not_guard, equivalent]),
                VcGeneratedFormulaKind::Conjunction,
            );
            guarded_definitions.push(guarded_definition);
        }
        let attributed_goal = if witness_attributes.len() == 1 {
            VcFormulaRef::Core(witness_attributes[0])
        } else {
            generated(
                VcGeneratedFormulaShape::And(
                    witness_attributes
                        .iter()
                        .copied()
                        .map(VcFormulaRef::Core)
                        .collect(),
                ),
                VcGeneratedFormulaKind::Conjunction,
            )
        };
        let local_context =
            LocalContext::try_new(Vec::new(), Vec::new()).map_err(|e| e.to_string())?;
        let kind = VcKind::RegistrationStyleCorrectness {
            style: RegistrationCorrectnessKind::Registration,
        };
        let handoff = ObligationHandoffId::new(parent_id.index());
        let first_vc = vcs.len();
        let leaves = [VcFormulaRef::Core(*witness_formula), attributed_goal]
            .into_iter()
            .enumerate()
            .map(|(index, goal)| {
                let mut premises = vec![PremiseRef::GeneratedFact {
                    formula: choice_type,
                }];
                if index == 1 {
                    premises.extend(
                        guarded_definitions
                            .iter()
                            .copied()
                            .map(|formula| PremiseRef::GeneratedFact { formula }),
                    );
                }
                VcIr {
                    id: VcId::new(first_vc + index),
                    kind: kind.clone(),
                    source: VcSourceRef {
                        primary: parent.source.clone(),
                        related: vec![
                            proof.source.clone(),
                            nonempty.source.clone(),
                            type_step.source.clone(),
                            terminal.source.clone(),
                        ],
                    },
                    seed: SeedVcRef { handoff },
                    anchor: anchor_for_seed(AnchorForSeedInput {
                        schema_version: generation_schema,
                        seed: parent,
                        kind: &kind,
                        owner: AnchorOwner::Registration(proof.item),
                        label: None,
                        source: &parent.source,
                        goal,
                        local_context: &local_context,
                    }),
                    local_context: local_context.clone(),
                    premises,
                    goal,
                    proof_hint: None,
                    status: VcStatus::Open,
                    provenance: provenance.clone(),
                }
            })
            .collect::<Vec<_>>();
        vcs.extend(leaves);
        seed_accounting.extend([
            SeedAccounting {
                handoff,
                origin: SeedOriginRef::ExistingCore { seed: *parent_id },
                seed_status: parent.status,
                mapping: SeedVcMapping::Expanded {
                    vcs: (0..2)
                        .map(|i| ExpandedVcRef {
                            expansion_index: i,
                            vc: VcId::new(first_vc + i),
                        })
                        .collect(),
                    expansion_schema: ExpansionSchemaVersion::new(
                        "source-existential-registration-v1",
                    ),
                },
            },
            SeedAccounting {
                handoff: ObligationHandoffId::new(n_id.index()),
                origin: SeedOriginRef::ExistingCore { seed: *n_id },
                seed_status: nonempty.status,
                mapping: SeedVcMapping::NoConcreteVc {
                    reason: SeedNoVcReason::BuiltinSetInhabitation { origin: origin_id },
                },
            },
        ]);
    }
    let full = core
        .definitions()
        .iter()
        .map(|(_, definition)| definition.symbol.clone())
        .collect::<BTreeSet<_>>();
    let mut expected_patterns = full
        .iter()
        .map(|symbol| [symbol.clone()].into_iter().collect())
        .collect::<BTreeSet<_>>();
    expected_patterns.insert(full);
    if patterns != expected_patterns
        || expected_formulas.len() != core.formulas().len()
        || expected_terms.len() != core.terms().len()
        || expected_nodes.len() != core.proof_nodes().len()
        || expected_seeds.len() != core.obligation_seeds().len()
    {
        return Err(invalid());
    }
    let mut sources = CoreSourceMap::new();
    sources
        .item_sources
        .extend(core.items().iter().map(|(id, n)| (id, n.source.clone())));
    sources
        .term_sources
        .extend(core.terms().iter().map(|(id, n)| (id, n.source.clone())));
    sources
        .formula_sources
        .extend(core.formulas().iter().map(|(id, n)| (id, n.source.clone())));
    sources.definition_sources.extend(
        core.definitions()
            .iter()
            .map(|(id, definition)| (id, definition.source.clone())),
    );
    sources.generated_sources.extend(
        core.generated()
            .iter()
            .map(|(id, origin)| (id, origin.source.clone())),
    );
    sources.obligation_sources.extend(
        core.obligation_seeds()
            .iter()
            .map(|(id, n)| (id, n.source.clone())),
    );
    for (id, n) in core.proof_nodes().iter() {
        if !n.diagnostics.is_empty() {
            return Err(invalid());
        }
        sources.proof_sources.insert(id, n.source.clone());
    }
    if &sources != core.source_map() {
        return Err(invalid());
    }
    for source in sources
        .item_sources
        .values()
        .chain(sources.term_sources.values())
        .chain(sources.formula_sources.values())
        .chain(sources.proof_sources.values())
        .chain(sources.obligation_sources.values())
    {
        range(source)?;
        if source != &shared_formal.source {
            let [provenance] = source.provenance.as_slice() else {
                return Err(invalid());
            };
            if provenance.phase != CoreProvenancePhase::Checker
                || provenance
                    .key
                    .as_str()
                    .strip_prefix("registration/source-node#")
                    .and_then(|node| node.parse::<usize>().ok())
                    .is_none()
            {
                return Err(invalid());
            }
        }
    }
    seed_accounting.sort_by_key(|row| row.handoff);
    VcSet::try_new(VcSetParts {
        schema_version: vc_schema.clone(),
        snapshot,
        source: core.source_id(),
        module: VcModuleRef::new(format!(
            "package={}:{};module={}:{}",
            core.module_id().package().as_str().len(),
            core.module_id().package().as_str(),
            core.module_id().path().as_str().len(),
            core.module_id().path().as_str()
        )),
        generated_formulas,
        vcs,
        seed_accounting,
    })
    .map_err(|e| e.to_string())
}

/// Generates the open theorem obligation of an authenticated void-algorithm claim.
pub fn generate_source_void_claim(
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
) -> Result<VcSet, String> {
    use mizar_core::{
        control_flow::{build_control_flow_ir, build_obligation_seed_handoff},
        core_ir::{
            CoreAlgorithmStmtKind, CoreContractSet, CoreFormulaKind, CoreItemKind, CoreItemStatus,
            CoreProofNodeKind, CoreProofStatus, CoreProvenance, CoreProvenancePhase, CoreTermKind,
        },
    };
    let invalid = || "algorithms.claim.unsupported_core".to_owned();
    let range = |source: &CoreSourceRef| match source.anchor {
        CoreSourceAnchor::SourceRange(range)
            if range.source_id == core.source_id() && range.start < range.end =>
        {
            Ok(range)
        }
        _ => Err(invalid()),
    };
    let contains = |outer: SourceRange, inner: SourceRange| {
        outer.start <= inner.start && inner.end <= outer.end
    };
    if core.items().len() != 2
        || core.algorithms().len() != 1
        || core.algorithm_statements().len() != 1
        || core.proofs().len() != 1
        || core.proof_nodes().len() != 2
        || core.obligation_seeds().len() != 1
        || core.terms().len() != 6
        || core.formulas().len() != 5
        || !core.definitions().is_empty()
        || !core.generated().is_empty()
        || !core.diagnostics().is_empty()
    {
        return Err(invalid());
    }
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let algorithm_item = core.items().get(algorithm.item).ok_or_else(invalid)?;
    let [statement_id] = algorithm.statements.as_slice() else {
        return Err(invalid());
    };
    let statement = core
        .algorithm_statements()
        .get(*statement_id)
        .ok_or_else(invalid)?;
    let (proof_id, proof) = core.proofs().iter().next().ok_or_else(invalid)?;
    let theorem = core.items().get(proof.item).ok_or_else(invalid)?;
    let root = core.proof_nodes().get(proof.root).ok_or_else(invalid)?;
    let CoreProofNodeKind::IntroduceBinder {
        binder: local,
        child,
    } = &root.kind
    else {
        return Err(invalid());
    };
    let terminal = core.proof_nodes().get(*child).ok_or_else(invalid)?;
    let CoreProofNodeKind::TerminalGoal {
        obligation,
        citations,
    } = &terminal.kind
    else {
        return Err(invalid());
    };
    let seed = core
        .obligation_seeds()
        .get(*obligation)
        .ok_or_else(invalid)?;
    let proposition = core.formulas().get(proof.proposition).ok_or_else(invalid)?;
    let CoreFormulaKind::Forall { binders, body } = &proposition.kind else {
        return Err(invalid());
    };
    let [quantifier] = binders.as_slice() else {
        return Err(invalid());
    };
    let guard = quantifier.ty_guard.ok_or_else(invalid)?;
    let local_guard = local.ty_guard.ok_or_else(invalid)?;
    let goal = seed.goal.ok_or_else(invalid)?;
    if algorithm_item.kind != CoreItemKind::Algorithm
        || algorithm_item.symbol != algorithm.symbol
        || algorithm.symbol.module() != core.module_id()
        || algorithm_item.status != CoreItemStatus::Valid
        || algorithm_item.visibility.as_str() != "public"
        || !algorithm_item.dependencies.is_empty()
        || !algorithm_item.diagnostics.is_empty()
        || !theorem.diagnostics.is_empty()
        || !algorithm.params.is_empty()
        || algorithm.result.is_some()
        || algorithm.contracts != CoreContractSet::default()
        || !algorithm.ghost_effects.is_empty()
        || !algorithm.diagnostics.is_empty()
        || statement.owner != algorithm_id
        || statement.kind != CoreAlgorithmStmtKind::Return(None)
        || !statement.diagnostics.is_empty()
        || theorem.kind != CoreItemKind::Theorem
        || theorem.status != CoreItemStatus::Valid
        || theorem.visibility.as_str() != "public"
        || theorem.symbol.module() != core.module_id()
        || theorem.dependencies != [algorithm.item]
        || proof.status != CoreProofStatus::PendingAutomaticProof
        || proof.root == *child
        || !root.diagnostics.is_empty()
        || !terminal.diagnostics.is_empty()
        || !citations.is_empty()
        || seed.owner != proof.item
        || seed.kind != ObligationSeedKind::TheoremProof
        || seed.status != ObligationSeedStatus::Active
        || seed.context != [local_guard]
        || seed.label.is_some()
        || !seed.diagnostics.is_empty()
        || quantifier.var == local.var
        || quantifier.role.as_str() != "quantifier"
        || local.role.as_str() != "proof-let"
        || quantifier.source_name.as_ref().is_none_or(String::is_empty)
        || local.source_name.as_ref().is_none_or(String::is_empty)
    {
        return Err(invalid());
    }
    let key = format!("checker/theorem/{}", theorem.symbol.fqn().as_str());
    let skeleton = format!("{key}/skeleton");
    let checker =
        |suffix: &str| CoreProvenance::new(CoreProvenancePhase::Checker, format!("{key}/{suffix}"));
    let terminal_provenance = checker("skeleton/terminal");
    let mut terminal_sources = vec![
        terminal_provenance.clone(),
        CoreProvenance::new(CoreProvenancePhase::ProofSkeleton, skeleton.clone()),
    ];
    terminal_sources.sort();
    let mut theorem_sources = vec![
        checker("owner"),
        CoreProvenance::new(
            CoreProvenancePhase::Resolver,
            format!("resolver/theorem/{}", theorem.symbol.fqn().as_str()),
        ),
    ];
    theorem_sources.sort();
    if theorem.source.provenance != theorem_sources
        || proof.source.provenance != [checker("skeleton/proof")]
        || proposition.source.provenance != [checker("proposition")]
        || quantifier.source.provenance != [checker("quantifier")]
        || !local.source.provenance.is_empty()
        || root.source.provenance != [checker("skeleton/let")]
        || terminal.source.provenance != terminal_sources
        || seed.source.provenance != terminal_sources
        || seed.provenance != [terminal_provenance]
        || !algorithm_item.source.provenance.is_empty()
        || seed.local_path.as_str() != format!("proof/{}", theorem.symbol.fqn().as_str())
        || seed.semantic_origin.as_str() != format!("{}.proof", theorem.symbol.fqn().as_str())
    {
        return Err(invalid());
    }
    for source in [&algorithm.source, &statement.source] {
        let [provenance] = source.provenance.as_slice() else {
            return Err(invalid());
        };
        if provenance.phase != CoreProvenancePhase::Checker
            || provenance
                .key
                .as_str()
                .strip_prefix("algorithm/source-node#")
                .is_none_or(|id| id.parse::<usize>().is_err())
        {
            return Err(invalid());
        }
    }
    let algorithm_range = range(&algorithm.source)?;
    let claim_range = range(&seed.source)?;
    let theorem_range = range(&theorem.source)?;
    let quantifier_range = range(&quantifier.source)?;
    let local_range = range(&local.source)?;
    let terminal_range = range(&terminal.source)?;
    let return_range = range(&statement.source)?;
    if range(&algorithm_item.source)? != algorithm_range
        || return_range.start <= algorithm_range.start
        || return_range.end >= algorithm_range.end
        || algorithm_range.end >= claim_range.start
        || claim_range.start >= theorem_range.start
        || theorem_range.end >= claim_range.end
        || range(&proof.source)? != theorem_range
        || range(&proposition.source)? != theorem_range
        || !contains(theorem_range, quantifier_range)
        || !contains(theorem_range, terminal_range)
        || quantifier_range.end >= local_range.start
        || local_range.end >= terminal_range.start
        || range(&root.source)? != local_range
    {
        return Err(invalid());
    }
    let mut used_terms = BTreeSet::new();
    let mut used_formulas = BTreeSet::from([proof.proposition]);
    for (binder, equality_id, guard_id, suffix, outer) in [
        (quantifier, *body, guard, "binder", theorem_range),
        (local, goal, local_guard, "proof-let", terminal_range),
    ] {
        let equality = core.formulas().get(equality_id).ok_or_else(invalid)?;
        let type_guard = core.formulas().get(guard_id).ok_or_else(invalid)?;
        let CoreFormulaKind::Equals { left, right } = equality.kind else {
            return Err(invalid());
        };
        let CoreFormulaKind::TypePred { subject, ref ty } = type_guard.kind else {
            return Err(invalid());
        };
        let equality_range = range(&equality.source)?;
        let binder_range = range(&binder.source)?;
        let guard_range = range(&type_guard.source)?;
        if !used_formulas.insert(equality_id)
            || !used_formulas.insert(guard_id)
            || ty.as_str() != "set"
            || equality.source.provenance != [checker("equality")]
            || type_guard.source.provenance != [checker(suffix)]
            || !contains(outer, equality_range)
            || !contains(binder_range, guard_range)
            || (suffix == "binder"
                && (equality_range.start <= quantifier_range.end
                    || equality_range.end >= local_range.start))
            || (suffix == "binder"
                && (guard_range.start != quantifier_range.start
                    || guard_range.end >= quantifier_range.end))
            || (suffix == "proof-let" && guard_range != local_range)
        {
            return Err(invalid());
        }
        for (id, term_suffix, term_outer) in [
            (left, "term", equality_range),
            (right, "term", equality_range),
            (subject, suffix, guard_range),
        ] {
            let term = core.terms().get(id).ok_or_else(invalid)?;
            if !used_terms.insert(id)
                || term.kind != CoreTermKind::Var(binder.var)
                || term.source.provenance != [checker(term_suffix)]
                || !contains(term_outer, range(&term.source)?)
                || (id == subject && range(&term.source)? != guard_range)
            {
                return Err(invalid());
            }
        }
        let left_range = range(&core.terms().get(left).ok_or_else(invalid)?.source)?;
        let right_range = range(&core.terms().get(right).ok_or_else(invalid)?.source)?;
        if equality_range.start != left_range.start
            || equality_range.end != right_range.end
            || (suffix == "proof-let"
                && (equality_range.start <= outer.start || equality_range.end >= outer.end))
            || left_range.end >= right_range.start
        {
            return Err(invalid());
        }
    }
    let mut references = vec![
        CoreNodeRef::Item(algorithm.item),
        CoreNodeRef::Item(proof.item),
        CoreNodeRef::Algorithm(algorithm_id),
        CoreNodeRef::Proof(proof_id),
        CoreNodeRef::ProofNode(*child),
        CoreNodeRef::Formula(goal),
        CoreNodeRef::Formula(local_guard),
    ];
    references.sort();
    if seed.core_refs != references
        || used_terms.len() != core.terms().len()
        || used_formulas.len() != core.formulas().len()
    {
        return Err(invalid());
    }
    let flow = build_control_flow_ir(core);
    let (flow_id, cfg) = flow.flows.iter().next().ok_or_else(invalid)?;
    if flow.flows.len() != 1
        || cfg.algorithm != algorithm_id
        || cfg.item != algorithm.item
        || !cfg.diagnostics.is_empty()
    {
        return Err(invalid());
    }
    let handoff = build_obligation_seed_handoff(core, &flow);
    if handoff.entries.len() != 2 {
        return Err(invalid());
    }
    for (_, entry) in handoff.entries.iter() {
        match entry.origin {
            ObligationHandoffOrigin::ExistingCore { seed: id }
                if id == *obligation && entry.seed == *seed && entry.flow_site.is_none() => {}
            ObligationHandoffOrigin::FlowDerived { flow, algorithm }
                if flow == flow_id
                    && algorithm == algorithm_id
                    && entry.seed.kind == ObligationSeedKind::AlgorithmTermination
                    && entry.seed.owner == cfg.item
                    && entry.seed.status == ObligationSeedStatus::Deferred
                    && entry.seed.goal.is_none()
                    && entry.seed.context.is_empty()
                    && entry.seed.diagnostics.is_empty()
                    && entry.flow_site.as_ref().is_some_and(|site| {
                        site.kind == ControlFlowObligationSiteKind::PartialTermination
                    }) => {}
            _ => return Err(invalid()),
        }
    }
    let intake = SeedIntakeTable::try_from_handoff(&handoff).map_err(|error| error.to_string())?;
    let package = core.module_id().package().as_str();
    let path = core.module_id().path().as_str();
    let module = VcModuleRef::new(format!(
        "package={}:{};module={}:{}",
        package.len(),
        package,
        path.len(),
        path
    ));
    let candidates = CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
        schema_version: generation_schema,
        module: &module,
        intake: &intake,
        handoff: &handoff,
        flow_output: Some(&flow),
    })
    .map_err(|error| error.to_string())?;
    let raw = CoreGenerationCandidateSet::try_normalize(VcNormalizationInput {
        schema_version: vc_schema,
        snapshot,
        source: core.source_id(),
        candidates: &candidates,
    })
    .map_err(|error| error.to_string())?;
    let [vc] = raw.vcs() else {
        return Err(invalid());
    };
    let mut vc = vc.clone();
    vc.source.related = vec![
        algorithm.source.clone(),
        theorem.source.clone(),
        terminal.source.clone(),
    ];
    VcSet::try_new(VcSetParts {
        schema_version: vc_schema.clone(),
        snapshot,
        source: core.source_id(),
        module,
        generated_formulas: Vec::new(),
        vcs: vec![vc],
        seed_accounting: raw.seed_accounting().to_vec(),
    })
    .map_err(|error| error.to_string())
}

/// Generation and VC encodings reserved for source-bound non-unary records.
pub const ALGORITHM_GENERATION_V2: &str = "mizar-vc-generation-source-algorithm-v2";
pub const ALGORITHM_VC_V2: &str = "mizar-vc-vcset-source-algorithm-v2";

/// Generates open contract and inhabitation obligations for authenticated bounded algorithms.
pub fn generate_source_algorithm_postconditions(
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
) -> Result<VcSet, String> {
    use crate::vc_ir::{
        VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind, VcGeneratedFormulaShape,
        VcProgramValue,
    };
    use mizar_core::{
        control_flow::{
            AssignmentEffectTarget, ControlFlowStatementPlacement, ControlFlowTerminator,
            LocalDeclaration, LocalKind, LocalMutability, Reachability, build_control_flow_ir,
            build_obligation_seed_handoff,
        },
        core_ir::{
            CoreAlgorithmStmtKind, CoreFormulaKind, CoreItemKind, CoreItemStatus, CoreNodeRef,
            CoreProvenancePhase, CoreSourceMap, CoreTermKind,
        },
    };
    let invalid = || "algorithms.postcondition.unsupported_core".to_owned();
    let range = |source: &CoreSourceRef| match source.anchor {
        CoreSourceAnchor::SourceRange(range)
            if range.source_id == core.source_id() && range.start < range.end =>
        {
            Ok(range)
        }
        _ => Err(invalid()),
    };
    let checked_source = |source: &CoreSourceRef, assignment: bool| {
        let span = range(source)?;
        let (provenance, rest) = source.provenance.split_last().ok_or_else(invalid)?;
        if rest.len() != usize::from(assignment) {
            return Err(invalid());
        }
        let site = |p: &mizar_core::core_ir::CoreProvenance| {
            p.key
                .as_str()
                .strip_prefix("algorithm/source-node#")
                .and_then(|id| id.parse::<usize>().ok())
                .filter(|_| p.phase == CoreProvenancePhase::Checker)
                .map(mizar_checker::typed_ast::TypedNodeId::new)
                .ok_or_else(invalid)
        };
        let id = site(provenance)?;
        if assignment && site(&rest[0])? == id {
            return Err(invalid());
        }
        if let Some(tree) = core.algorithm_source()
            && (tree.node(id).ok_or_else(invalid)?.anchor
                != mizar_session::SourceAnchor::Range(span)
                || provenance.key.as_str() != format!("algorithm/source-node#{}", id.index()))
        {
            return Err(invalid());
        }
        Ok(id)
    };
    if core.items().len() != 1
        || core.algorithms().len() != 1
        || !core.definitions().is_empty()
        || !core.proofs().is_empty()
        || !core.proof_nodes().is_empty()
        || !core.generated().is_empty()
        || !core.diagnostics().is_empty()
    {
        return Err(invalid());
    }
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let item = core.items().get(algorithm.item).ok_or_else(invalid)?;
    let parameters = &algorithm.params;
    let generalized = core.algorithm_source().is_some();
    if generalized != (generation_schema.as_str() == ALGORITHM_GENERATION_V2)
        || generalized != (vc_schema.as_str() == ALGORITHM_VC_V2)
        || (!generalized && parameters.len() != 1)
    {
        return Err(invalid());
    };
    let result = algorithm.result.as_ref().ok_or_else(invalid)?;
    let last = algorithm.statements.last().ok_or_else(invalid)?;
    // The conditional profile has exactly one value return per arm and no join reads.
    let branch = match &core
        .algorithm_statements()
        .get(*last)
        .ok_or_else(invalid)?
        .kind
    {
        CoreAlgorithmStmtKind::If {
            condition,
            then_body,
            else_body,
        } if generalized && algorithm.statements.len() == 1 => {
            let ([yes], [no]) = (then_body.as_slice(), else_body.as_slice()) else {
                return Err(invalid());
            };
            Some((*condition, yes, no))
        }
        _ => None,
    };
    let statement_id = branch.map_or(last, |(_, yes, _)| yes);
    let stateful = algorithm.statements.len() > 1;
    let mut statement_order = algorithm.statements.clone();
    if let Some((_, yes, no)) = branch {
        statement_order.extend([*yes, *no]);
    }
    let mut source_loop = None;
    if algorithm.statements.iter().any(|id| {
        core.algorithm_statements()
            .get(*id)
            .is_some_and(|row| matches!(row.kind, CoreAlgorithmStmtKind::While { .. }))
    }) {
        let [initial, loop_id, returned] = algorithm.statements.as_slice() else {
            return Err(invalid());
        };
        let CoreAlgorithmStmtKind::Let {
            binder,
            value: Some(_),
            ghost: false,
        } = &core
            .algorithm_statements()
            .get(*initial)
            .ok_or_else(invalid)?
            .kind
        else {
            return Err(invalid());
        };
        let loop_row = core
            .algorithm_statements()
            .get(*loop_id)
            .ok_or_else(invalid)?;
        let CoreAlgorithmStmtKind::While {
            condition,
            invariants,
            decreasing,
            body,
        } = &loop_row.kind
        else {
            return Err(invalid());
        };
        let [invariant] = invariants.as_slice() else {
            return Err(invalid());
        };
        let [assignment] = body.as_slice() else {
            return Err(invalid());
        };
        let assignment_row = core
            .algorithm_statements()
            .get(*assignment)
            .ok_or_else(invalid)?;
        if binder.role.as_str() != "local:var"
            || !decreasing.is_empty()
            || algorithm.contracts.ensures.len() != 1
            || !matches!(assignment_row.kind, CoreAlgorithmStmtKind::AssignLocal { target, .. } if target == binder.var)
            || range(&assignment_row.source)?.end >= range(&loop_row.source)?.end
            || range(
                &core
                    .algorithm_statements()
                    .get(*returned)
                    .ok_or_else(invalid)?
                    .source,
            )?
            .start
                <= range(&loop_row.source)?.end
        {
            return Err(invalid());
        }
        source_loop = Some((*loop_id, *condition, *invariant, *assignment));
        statement_order = vec![*initial, *loop_id, *assignment, *returned];
    }
    if core.algorithm_statements().len() != statement_order.len()
        || statement_order.iter().collect::<BTreeSet<_>>().len() != statement_order.len()
    {
        return Err(invalid());
    }
    let statement = core
        .algorithm_statements()
        .get(*statement_id)
        .ok_or_else(invalid)?;
    let CoreAlgorithmStmtKind::Return(Some(returned)) = statement.kind else {
        return Err(invalid());
    };
    let mut returns = vec![(*statement_id, returned)];
    if let Some((_, _, no)) = branch {
        let CoreAlgorithmStmtKind::Return(Some(value)) = core
            .algorithm_statements()
            .get(*no)
            .ok_or_else(invalid)?
            .kind
        else {
            return Err(invalid());
        };
        returns.push((*no, value));
    }
    let contracts = &algorithm.contracts;
    if item.kind != CoreItemKind::Algorithm
        || item.status != CoreItemStatus::Valid
        || item.visibility.as_str() != "public"
        || item.symbol != algorithm.symbol
        || item.symbol.module() != core.module_id()
        || item.source.anchor != algorithm.source.anchor
        || !item.source.provenance.is_empty()
        || !item.dependencies.is_empty()
        || !algorithm.ghost_effects.is_empty()
        || result.role.as_str() != "result"
        || result.source_name.is_some()
        || !contracts.recipes.is_empty()
        || !contracts.requires.is_empty()
        || !contracts.assertions.is_empty()
        || !contracts.invariants.is_empty()
        || !contracts.decreasing.is_empty()
        || (branch.is_none() && contracts.ensures.len() > 1)
    {
        return Err(invalid());
    }
    let owner = checked_source(&algorithm.source, false)?;
    let result_site = checked_source(&result.source, false)?;
    let owner_range = range(&algorithm.source)?;
    for parameter in parameters {
        if parameter.role.as_str() != "parameter"
            || !parameter.source.provenance.is_empty()
            || range(&parameter.source)?.end > owner_range.start
        {
            return Err(invalid());
        }
    }
    let result_range = range(&result.source)?;
    let return_range = range(&statement.source)?;
    if owner_range.start >= result_range.start
        || result_range.end >= return_range.start
        || return_range.end > owner_range.end
    {
        return Err(invalid());
    }
    for (_, term) in core.terms().iter() {
        let site = checked_source(&term.source, false)?;
        if let (Some(tree), CoreTermKind::Numeral(value)) = (core.algorithm_source(), &term.kind) {
            let numeral = tree.node(site).ok_or_else(invalid)?;
            let [leaf] = numeral.children.as_slice() else {
                return Err(invalid());
            };
            let token = tree.node(*leaf).ok_or_else(invalid)?;
            if numeral.kind.as_str() != "NumeralTerm"
                || token.anchor != numeral.anchor
                || value != "0"
                || token.kind.as_str() != r#"Token(SurfaceToken { kind: Numeral, text: "0" })"#
            {
                return Err(invalid());
            }
        }
    }
    for (_, formula) in core.formulas().iter() {
        let site = checked_source(&formula.source, false)?;
        if let Some(tree) = core.algorithm_source() {
            let syntax = tree.node(site).ok_or_else(invalid)?;
            let kind = syntax.kind.as_str();
            let valid = match formula.kind {
                CoreFormulaKind::Equals { left, right } => {
                    let [l, op, r] = syntax.children.as_slice() else {
                        return Err(invalid());
                    };
                    let op = tree.node(*op).ok_or_else(invalid)?;
                    for (edge, term) in [(*l, left), (*r, right)] {
                        let expression = tree.node(edge).ok_or_else(invalid)?;
                        let row = core.terms().get(term).ok_or_else(invalid)?;
                        if expression.kind.as_str() != "TermExpression"
                            || expression.children != [checked_source(&row.source, false)?]
                        {
                            return Err(invalid());
                        }
                    }
                    kind == "BuiltinPredicateApplication"
                        && op.kind.as_str()
                            == r#"Token(SurfaceToken { kind: ReservedSymbol, text: "=" })"#
                        && op.children.is_empty()
                }
                CoreFormulaKind::Not(inner) => {
                    let [op, child] = syntax.children.as_slice() else {
                        return Err(invalid());
                    };
                    let op = tree.node(*op).ok_or_else(invalid)?;
                    let row = core.formulas().get(inner).ok_or_else(invalid)?;
                    kind == "PrefixFormula(Not)"
                        && op.kind.as_str()
                            == r#"Token(SurfaceToken { kind: ReservedWord, text: "not" })"#
                        && op.children.is_empty()
                        && *child == checked_source(&row.source, false)?
                }
                CoreFormulaKind::TypePred { .. } => {
                    site == result_site
                        || kind.starts_with("Token(SurfaceToken \x7b kind: Identifier,")
                }
                _ => false,
            };
            if !valid {
                return Err(invalid());
            }
        }
    }
    let pick = match algorithm.statements.as_slice() {
        [id, _] => match &core
            .algorithm_statements()
            .get(*id)
            .ok_or_else(invalid)?
            .kind
        {
            CoreAlgorithmStmtKind::Pick {
                binder,
                witness_ty: Some(guard),
                ghost: false,
            } if binder.role.as_str() == "pick"
                && binder.source_name.is_none()
                && binder.ty_guard == Some(*guard)
                && binder.source.provenance.is_empty()
                && contracts.ensures.len() == 1 =>
            {
                Some((*id, binder))
            }
            _ => None,
        },
        _ => None,
    };
    if (generalized && pick.is_some())
        || core.obligation_seeds().len() != usize::from(pick.is_some())
    {
        return Err(invalid());
    }
    let mut sources = CoreSourceMap::new();
    sources
        .item_sources
        .extend(core.items().iter().map(|(id, n)| (id, n.source.clone())));
    sources
        .term_sources
        .extend(core.terms().iter().map(|(id, n)| (id, n.source.clone())));
    sources
        .formula_sources
        .extend(core.formulas().iter().map(|(id, n)| (id, n.source.clone())));
    sources.algorithm_sources.extend(
        core.algorithm_statements()
            .iter()
            .map(|(id, n)| (id, n.source.clone())),
    );
    sources.obligation_sources.extend(
        core.obligation_seeds()
            .iter()
            .map(|(id, n)| (id, n.source.clone())),
    );
    if &sources != core.source_map() {
        return Err(invalid());
    }
    let mut binders = parameters.iter().collect::<Vec<_>>();
    binders.push(result);
    for id in &algorithm.statements {
        let statement = core.algorithm_statements().get(*id).ok_or_else(invalid)?;
        if let CoreAlgorithmStmtKind::Let {
            binder,
            value: Some(_),
            ghost: _,
        } = &statement.kind
        {
            if !matches!(binder.role.as_str(), "local:var" | "local:const")
                || !binder.source.provenance.is_empty()
            {
                return Err(invalid());
            }
            binders.push(binder);
        }
    }
    if let Some((_, binder)) = pick {
        binders.push(binder);
    }
    if binders
        .iter()
        .map(|binder| binder.var)
        .collect::<BTreeSet<_>>()
        .len()
        != binders.len()
    {
        return Err(invalid());
    }
    let mut used_terms = BTreeSet::new();
    let mut used_formulas = BTreeSet::new();
    for binder in &binders {
        let guard = binder.ty_guard.ok_or_else(invalid)?;
        let formula = core.formulas().get(guard).ok_or_else(invalid)?;
        let CoreFormulaKind::TypePred { subject, ty } = &formula.kind else {
            return Err(invalid());
        };
        let term = core.terms().get(*subject).ok_or_else(invalid)?;
        if ty.as_str()
            != if pick.is_some_and(|(_, p)| p.var == binder.var) {
                "set"
            } else {
                "object"
            }
            || term.kind != CoreTermKind::Var(binder.var)
            || term.source != formula.source
            || term.source.anchor != binder.source.anchor
            || (binder.var == result.var && term.source != binder.source)
            || !used_terms.insert(*subject)
            || !used_formulas.insert(guard)
        {
            return Err(invalid());
        }
    }
    let inhabitation = if let Some((pick_id, binder)) = pick {
        let pick_row = core
            .algorithm_statements()
            .get(pick_id)
            .ok_or_else(invalid)?;
        let choice_range = range(&pick_row.source)?;
        if choice_range.start <= return_range.start
            || choice_range.end >= return_range.end
            || binder.source.anchor != pick_row.source.anchor
            || core.terms().get(returned).is_none_or(|term| {
                term.kind != CoreTermKind::Var(binder.var) || term.source != pick_row.source
            })
        {
            return Err(invalid());
        }
        let (seed_id, seed) = core.obligation_seeds().iter().next().ok_or_else(invalid)?;
        let goal = seed.goal.ok_or_else(invalid)?;
        let formula = core.formulas().get(goal).ok_or_else(invalid)?;
        let CoreFormulaKind::Exists { binders: qs, body } = &formula.kind else {
            return Err(invalid());
        };
        let [q] = qs.as_slice() else {
            return Err(invalid());
        };
        let body_row = core.formulas().get(*body).ok_or_else(invalid)?;
        let CoreFormulaKind::TypePred { subject, ty } = &body_row.kind else {
            return Err(invalid());
        };
        let q_term = core.terms().get(*subject).ok_or_else(invalid)?;
        if binders.iter().any(|binder| binder.var == q.var)
            || q.role.as_str() != "term-binder"
            || q.ty_guard.is_some()
            || q.source_name.is_some()
            || q.source != pick_row.source
            || q_term.kind != CoreTermKind::Var(q.var)
            || ty.as_str() != "set"
            || q_term.source != pick_row.source
            || body_row.source != pick_row.source
            || formula.source != pick_row.source
            || !used_terms.insert(*subject)
            || !used_formulas.insert(*body)
            || !used_formulas.insert(goal)
            || seed.owner != algorithm.item
            || seed.kind != ObligationSeedKind::GeneratedNonEmptiness
            || seed.status != ObligationSeedStatus::Active
            || !seed.context.is_empty()
            || seed.label.is_some()
            || !seed.diagnostics.is_empty()
            || seed.local_path.as_str() != "algorithm/pick-nonempty"
            || seed.semantic_origin.as_str() != "algorithm/runtime-pick"
            || seed.source != pick_row.source
            || seed.provenance != pick_row.source.provenance
            || seed.core_refs
                != [
                    CoreNodeRef::Item(algorithm.item),
                    CoreNodeRef::Algorithm(algorithm_id),
                    CoreNodeRef::AlgorithmStmt(pick_id),
                    CoreNodeRef::Formula(goal),
                ]
        {
            return Err(invalid());
        }
        Some((seed_id, seed))
    } else {
        None
    };
    let inputs = parameters.iter().map(|p| p.var).collect::<BTreeSet<_>>();
    // The lowered term ID survives a change of its variable. Resolve the retained
    // syntax against declarations visible at the use, before building any VC.
    let mut reads = BTreeMap::new();
    let mut names = BTreeMap::new();
    let mut statements = Vec::new();
    let mut formula_roots = BTreeMap::new();
    let identifier =
        |name: &str| format!("Token(SurfaceToken {{ kind: Identifier, text: {name:?} }})");
    let word = |text: &str| format!("Token(SurfaceToken {{ kind: ReservedWord, text: {text:?} }})");
    let symbol =
        |text: &str| format!("Token(SurfaceToken {{ kind: ReservedSymbol, text: {text:?} }})");
    if let Some(source) = core.algorithm_source() {
        let lookup = |id| source.node(id).ok_or_else(invalid);
        let kind = |id| Ok::<_, String>(lookup(id)?.kind.as_str());
        // Table IDs survive into the VC. Check the lowering order even when
        // rows, references and their source maps are renumbered together.
        let reads_end = core
            .terms()
            .len()
            .checked_sub(binders.len())
            .ok_or_else(invalid)?;
        // Checker sorts uses and equalities by textual node key. Lowering
        // adds storage guards in declaration order, then the result guard.
        let uses = core
            .terms()
            .iter()
            .take(reads_end)
            .map(|(_, t)| &t.source.provenance[0].key);
        let ends = core
            .algorithm_statements()
            .iter()
            .map(|(_, s)| range(&s.source).map(|r| r.end).ok());
        let roots = core.formulas().iter().map(|(_, f)| {
            let start = range(&f.source).map(|r| r.start).ok();
            match f.kind {
                CoreFormulaKind::TypePred { .. } => {
                    (u8::from(f.source == result.source), start, None)
                }
                CoreFormulaKind::Equals { .. } => (2, None, Some(&f.source.provenance[0].key)),
                _ => (3, start, None),
            }
        });
        if !uses.is_sorted() || !ends.is_sorted() || !roots.is_sorted()
            || core.formulas().iter().take(binders.len()).any(|(id, f)| {
                !matches!(f.kind, CoreFormulaKind::TypePred { subject, .. } if subject.index() == reads_end + id.index())
            })
        {
            return Err(invalid());
        }
        let definition = lookup(owner)?;
        let mut header = definition.children.as_slice();
        if algorithm.declared_terminating {
            let (clause, rest) = header.split_first().ok_or_else(invalid)?;
            let [keyword] = lookup(*clause)?.children.as_slice() else {
                return Err(invalid());
            };
            if kind(*clause)? != "AlgorithmTerminationClause"
                || kind(*keyword)? != word("terminating")
            {
                return Err(invalid());
            }
            header = rest;
        }
        let [keyword, name, params, arrow, ty, clauses @ .., body, semi] = header else {
            return Err(invalid());
        };
        // Resolver identity for the sole public algorithm in the sole definition block.
        let module = core.module_id();
        let path = module.path().as_str();
        let namespace = path
            .replace('\\', "\\\\")
            .replace(':', "\\c")
            .replace('|', "\\p")
            .replace('/', "\\s");
        let local = algorithm.symbol.local().as_str();
        let spelling = local.strip_prefix(&format!(
            "contribution=0:namespace={namespace}:owner=definition-block#0/algorithm-definition#0:\
             shell=algorithm-definition:kind=algorithm:name="
        ))
            .and_then(|s| s.strip_suffix(
                ":notation=_:arity=_:definition=algorithm:registration=_:policy=non-overloadable:\
                 slot=non-overloadable:_:algorithm:_"))
            .ok_or_else(invalid)?;
        if definition.kind.as_str() != "AlgorithmDefinition"
            || kind(*keyword)? != word("algorithm")
            || kind(*name)? != identifier(spelling)
            || algorithm.symbol.fqn().as_str()
                != format!("{}::{path}::{local}", module.package().as_str())
            || kind(*params)? != "AlgorithmParameters"
            || kind(*arrow)? != symbol("->")
            || *ty != result_site
            || kind(*ty)? != "TypeExpression"
            || clauses
                .iter()
                .any(|&c| kind(c).as_deref() != Ok("AlgorithmEnsuresClause"))
            || kind(*body)? != "AlgorithmBody"
            || kind(*semi)? != symbol(";")
        {
            return Err(invalid());
        }
        // Root also indexes tokens directly. Walk only the syntax edges, in
        // written order, and require one parent per occurrence.
        let root = source.root().ok_or_else(invalid)?;
        let mut pending = vec![(root, None)];
        let mut seen = vec![false; source.len()];
        let mut declarations = Vec::new();
        while let Some((site, parent)) = pending.pop() {
            let node = lookup(site)?;
            if std::mem::replace(&mut seen[site.index()], true)
                || node
                    .resolved_node
                    .is_none_or(|id| id.index() != site.index())
            {
                return Err(invalid());
            }
            let mizar_session::SourceAnchor::Range(span) = node.anchor else {
                return Err(invalid());
            };
            let mut end = span.end;
            for &child in node.children.iter().rev() {
                let edge = lookup(child)?;
                if site == root && edge.kind.as_str().starts_with("Token(") {
                    continue;
                }
                let mizar_session::SourceAnchor::Range(at) = edge.anchor else {
                    return Err(invalid());
                };
                if at.source_id != core.source_id()
                    || at.start < span.start
                    || at.end > end
                    || at.start >= at.end
                {
                    return Err(invalid());
                }
                end = at.start;
                pending.push((child, Some(site)));
            }
            let parent_kind = parent.map(lookup).transpose()?.map(|n| n.kind.as_str());
            let children = node.children.as_slice();
            let valid = match node.kind.as_str() {
                "DefinitionBlockItem" => matches!(children, [kw, groups @ .., algorithm, end, semi]
                    if kind(*kw)? == word("definition") && *algorithm == owner
                    && groups.iter().all(|&id| kind(id).as_deref() == Ok("DefinitionParameter"))
                    && kind(*end)? == word("end") && kind(*semi)? == symbol(";")),
                "DefinitionParameter" => matches!(children, [kw, group, semi]
                    if kind(*kw)? == word("let") && kind(*group)? == "QualifiedVariableSegment" && kind(*semi)? == symbol(";")),
                "QualifiedVariableSegment" => {
                    let [ids @ .., be, ty] = children else {
                        return Err(invalid());
                    };
                    if ids.len() % 2 == 0
                        || kind(*be)? != word("be")
                        || kind(*ty)? != "TypeExpression"
                    {
                        return Err(invalid());
                    }
                    for (i, &id) in ids.iter().enumerate() {
                        if i % 2 == 0 {
                            declarations.push(id);
                        } else if kind(id)? != symbol(",") {
                            return Err(invalid());
                        }
                    }
                    parent_kind == Some("DefinitionParameter")
                }
                "TypeExpression" => {
                    matches!(children, [head] if kind(*head)? == "TypeHead" && lookup(*head)?.anchor == node.anchor)
                }
                "TypeHead" => {
                    matches!(children, [ty] if kind(*ty)? == word("object") && lookup(*ty)?.anchor == node.anchor)
                }
                "AlgorithmDefinition" => {
                    site == owner && parent_kind == Some("DefinitionBlockItem")
                }
                "AlgorithmEnsuresClause" => {
                    parent == Some(owner)
                        && matches!(children, [kw, expr]
                    if kind(*kw)? == word("ensures") && kind(*expr)? == "FormulaExpression")
                }
                "AlgorithmBody" => {
                    parent == Some(owner)
                        && matches!(children, [kw, list, end]
                    if kind(*kw)? == word("do") && kind(*list)? == "AlgorithmStatementList" && kind(*end)? == word("end"))
                }
                "AlgorithmParameters" => parent == Some(owner),
                "VariableBinding" => matches!(children, [_, assign, expr]
                    if kind(*assign)? == symbol(":=") && kind(*expr)? == "TermExpression"),
                "TermExpression" => {
                    matches!(children, [term] if matches!(kind(*term)?, "NumeralTerm" | "TermReference"))
                }
                "AlgorithmStatementList" => match parent_kind {
                    Some("AlgorithmBody") => node.children.len() == algorithm.statements.len(),
                    Some("IfStatement" | "WhileStatement") => node.children.len() == 1,
                    _ => false,
                },
                // Every expression is consumed below. The only supported prefix
                // is a single Not at its root, never an extra or nested edge.
                "FormulaExpression" => {
                    let [root] = node.children.as_slice() else {
                        return Err(invalid());
                    };
                    formula_roots.insert(site, *root).is_none()
                }
                "PrefixFormula(Not)" => parent_kind == Some("FormulaExpression"),
                kind if kind.starts_with("Prefix") || kind.starts_with("BinaryFormula") => false,
                "BuiltinPredicateApplication" => {
                    matches!(
                        parent_kind,
                        Some("FormulaExpression" | "PrefixFormula(Not)")
                    )
                }
                r#"Token(SurfaceToken { kind: ReservedSymbol, text: "=" })"# => {
                    parent_kind == Some("BuiltinPredicateApplication")
                }
                r#"Token(SurfaceToken { kind: ReservedWord, text: "not" })"# => {
                    parent_kind == Some("PrefixFormula(Not)")
                }
                token if token.starts_with("Token(") => children.is_empty(),
                _ => true,
            };
            if !valid {
                return Err(invalid());
            }
            if parent_kind == Some("AlgorithmStatementList") {
                statements.push(site);
            }
            if !matches!(node.kind.as_str(), "TermReference" | "Lvalue") {
                continue;
            }
            let [id] = node.children.as_slice() else {
                return Err(invalid());
            };
            let token = lookup(*id)?;
            if token.anchor != node.anchor
                || reads.insert(span.start, (site, node, token)).is_some()
            {
                return Err(invalid());
            }
        }
        if seen.contains(&false)
            || statements.len() != statement_order.len()
            || declarations.len() != parameters.len()
            || result.var.index()
                != if contracts.ensures.is_empty() {
                    binders.len() - 1
                } else {
                    parameters.len()
                }
        {
            return Err(invalid());
        }
        for binder in &binders {
            let name = if binder.var == result.var {
                "result"
            } else {
                binder.source_name.as_deref().ok_or_else(invalid)?
            };
            let token = identifier(name);
            if binder.role.as_str() == "parameter" {
                let declaration =
                    lookup(*declarations.get(binder.var.index()).ok_or_else(invalid)?)?;
                if declaration.anchor != mizar_session::SourceAnchor::Range(range(&binder.source)?)
                    || declaration.kind.as_str() != token
                {
                    return Err(invalid());
                }
            }
            names.insert(binder.var, token);
        }
    }
    let mut check_read = |at: &CoreSourceRef, var, scope: &[&mizar_core::core_ir::CoreBinder]| {
        if !generalized {
            return Ok(());
        }
        let span = range(at)?;
        let (site, node, token) = reads.remove(&span.start).ok_or_else(invalid)?;
        let key = format!("algorithm/source-node#{}", site.index());
        let expected = scope
            .iter()
            .rev()
            .find(|binder| names[&binder.var] == token.kind.as_str());
        if expected.is_none_or(|binder| binder.var != var)
            || at.provenance[0].key.as_str() != key
            || (node.kind.as_str() == "Lvalue") != (at.provenance.len() == 2)
            || (at.provenance.len() == 1 && node.anchor != mizar_session::SourceAnchor::Range(span))
        {
            return Err(invalid());
        }
        Ok(())
    };
    let mut check_formula = |expression, id| {
        let formula = core.formulas().get(id).ok_or_else(invalid)?;
        if formula_roots.remove(&expression) != Some(checked_source(&formula.source, false)?) {
            return Err(invalid());
        }
        Ok(())
    };
    let mut available = inputs.clone();
    let mut assertions = BTreeMap::new();
    let mut visible = parameters.iter().collect::<Vec<_>>();
    let mut snapshot_names = BTreeSet::new();
    let mut ghost_locals = BTreeSet::new();
    let mut ghost_writes = Vec::new();
    let mut previous_end = result_range.end;
    for (index, id) in statement_order.iter().enumerate() {
        let current = core.algorithm_statements().get(*id).ok_or_else(invalid)?;
        let current_range = range(&current.source)?;
        if (current_range.start < previous_end && !(pick.is_some() && id == statement_id))
            || current_range.end > owner_range.end
        {
            return Err(invalid());
        }
        previous_end = current_range.end;
        let site = checked_source(
            &current.source,
            matches!(current.kind, CoreAlgorithmStmtKind::AssignLocal { .. }),
        )?;
        if let Some(source) = core.algorithm_source() {
            let syntax = source.node(site).ok_or_else(invalid)?;
            let token = |id| Ok::<_, String>(source.node(id).ok_or_else(invalid)?.kind.as_str());
            if token(*syntax.children.last().ok_or_else(invalid)?)? != symbol(";") {
                return Err(invalid());
            }
            let kind = match (&current.kind, syntax.children.as_slice()) {
                (CoreAlgorithmStmtKind::Return(_), [kw, expr, _])
                    if token(*kw)? == word("return") && token(*expr)? == "TermExpression" =>
                {
                    "ReturnStatement"
                }
                (
                    CoreAlgorithmStmtKind::If { condition, .. },
                    [kw, guard, start, yes, other, no, end, _],
                ) if token(*kw)? == word("if")
                    && token(*start)? == word("do")
                    && token(*yes)? == "AlgorithmStatementList"
                    && token(*other)? == word("else")
                    && token(*no)? == "AlgorithmStatementList"
                    && token(*end)? == word("end") =>
                {
                    check_formula(*guard, *condition)?;
                    "IfStatement"
                }
                (
                    CoreAlgorithmStmtKind::While {
                        condition,
                        invariants,
                        ..
                    },
                    [kw, guard, start, clause, body, end, _],
                ) if token(*kw)? == word("while")
                    && token(*start)? == word("do")
                    && token(*body)? == "AlgorithmStatementList"
                    && token(*end)? == word("end") =>
                {
                    let clause = source.node(*clause).ok_or_else(invalid)?;
                    let [kw, invariant, semi] = clause.children.as_slice() else {
                        return Err(invalid());
                    };
                    if clause.kind.as_str() != "LoopInvariantClause"
                        || token(*kw)? != word("invariant")
                        || token(*semi)? != symbol(";")
                    {
                        return Err(invalid());
                    }
                    check_formula(*guard, *condition)?;
                    check_formula(*invariant, invariants[0])?;
                    "WhileStatement"
                }
                (CoreAlgorithmStmtKind::Assert { formula }, [kw, expression, _])
                    if token(*kw)? == word("assert") =>
                {
                    check_formula(*expression, *formula)?;
                    "AssertStatement"
                }
                (
                    CoreAlgorithmStmtKind::Let {
                        binder,
                        ghost,
                        value: Some(_),
                    },
                    [prefix @ .., role, binding, _],
                ) => {
                    let written_ghost = matches!(prefix, [kw] if token(*kw)? == word("ghost"));
                    let binding = source.node(*binding).ok_or_else(invalid)?;
                    let declaration = source
                        .node(*binding.children.first().ok_or_else(invalid)?)
                        .ok_or_else(invalid)?;
                    if (!prefix.is_empty() && !written_ghost)
                        || *ghost != written_ghost
                        || token(*role)?
                            != word(if binder.role.as_str() == "local:var" {
                                "var"
                            } else {
                                "const"
                            })
                        || binding.kind.as_str() != "VariableBinding"
                        || binder.var.index()
                            != visible.len() + usize::from(!contracts.ensures.is_empty())
                        || declaration.anchor
                            != mizar_session::SourceAnchor::Range(range(&binder.source)?)
                        || declaration.kind.as_str() != names[&binder.var]
                    {
                        return Err(invalid());
                    }
                    if written_ghost {
                        ghost_locals.insert(binder.var);
                        ghost_writes.push(*id);
                    }
                    "VariableDeclaration"
                }
                (CoreAlgorithmStmtKind::AssignLocal { target, .. }, [place, assign, value, _])
                    if token(*place)? == "Lvalue"
                        && token(*assign)? == symbol(":=")
                        && token(*value)? == "TermExpression" =>
                {
                    if ghost_locals.contains(target) {
                        ghost_writes.push(*id);
                    }
                    "AssignmentStatement"
                }
                (CoreAlgorithmStmtKind::Snapshot { name, .. }, [kw, written, _])
                    if token(*kw)? == word("snapshot") && token(*written)? == identifier(name) =>
                {
                    "SnapshotStatement"
                }
                _ => return Err(invalid()),
            };
            if statements[index] != site || syntax.kind.as_str() != kind {
                return Err(invalid());
            }
        }
        let terms = match &current.kind {
            CoreAlgorithmStmtKind::Pick { binder, .. }
                if pick.is_some_and(|(pick_id, _)| pick_id == *id) =>
            {
                available.insert(binder.var);
                Vec::new()
            }
            CoreAlgorithmStmtKind::Let {
                binder,
                value: Some(value),
                ghost: _,
            } => {
                let declaration = range(&binder.source)?;
                if declaration.start <= current_range.start
                    || declaration.end >= current_range.end
                    || declaration.end
                        > range(&core.terms().get(*value).ok_or_else(invalid)?.source)?.start
                {
                    return Err(invalid());
                }
                vec![*value]
            }
            CoreAlgorithmStmtKind::AssignLocal { target, value }
                if binders
                    .iter()
                    .any(|binder| binder.var == *target && binder.role.as_str() == "local:var")
                    && available.contains(target) =>
            {
                check_read(&current.source, *target, &visible)?;
                vec![*value]
            }
            CoreAlgorithmStmtKind::Snapshot { name, captures } => {
                let expected = visible
                    .iter()
                    .enumerate()
                    .filter_map(|(index, binder)| {
                        (!visible[index + 1..]
                            .iter()
                            .any(|later| later.source_name == binder.source_name))
                        .then_some(binder.var)
                    })
                    .collect::<Vec<_>>();
                if name.is_empty() || !snapshot_names.insert(name) || *captures != expected {
                    return Err(invalid());
                }
                Vec::new()
            }
            CoreAlgorithmStmtKind::While {
                condition,
                invariants,
                ..
            } => {
                let outer = core.formulas().get(*condition).ok_or_else(invalid)?;
                let CoreFormulaKind::Not(inner) = outer.kind else {
                    return Err(invalid());
                };
                let invariant = invariants[0];
                let condition_range = range(&outer.source)?;
                let invariant_range =
                    range(&core.formulas().get(invariant).ok_or_else(invalid)?.source)?;
                if source_loop.is_none_or(|(loop_id, _, _, _)| loop_id != *id)
                    || condition_range.start <= current_range.start
                    || condition_range.end >= invariant_range.start
                    || invariant_range.end >= current_range.end
                    || !used_formulas.insert(*condition)
                {
                    return Err(invalid());
                }
                let mut operands = Vec::new();
                for formula in [inner, invariant] {
                    let formula_row = core.formulas().get(formula).ok_or_else(invalid)?;
                    let CoreFormulaKind::Equals { left, right } = formula_row.kind else {
                        return Err(invalid());
                    };
                    let span = range(&formula_row.source)?;
                    if !used_formulas.insert(formula)
                        || range(&core.terms().get(left).ok_or_else(invalid)?.source)?.start
                            != span.start
                        || range(&core.terms().get(right).ok_or_else(invalid)?.source)?.end
                            != span.end
                        || (formula == inner
                            && (span.start <= condition_range.start
                                || span.end != condition_range.end))
                    {
                        return Err(invalid());
                    }
                    operands.extend([left, right]);
                }
                previous_end = invariant_range.end;
                operands
            }
            CoreAlgorithmStmtKind::Assert { formula }
            | CoreAlgorithmStmtKind::If {
                condition: formula, ..
            } => {
                let outer = core.formulas().get(*formula).ok_or_else(invalid)?;
                let outer_span = range(&outer.source)?;
                let entry = if let CoreFormulaKind::Not(child) = outer.kind {
                    let inner = core.formulas().get(child).ok_or_else(invalid)?;
                    let inner_span = range(&inner.source)?;
                    if !used_formulas.insert(child)
                        || inner_span.start <= outer_span.start
                        || inner_span.end != outer_span.end
                    {
                        return Err(invalid());
                    }
                    inner
                } else {
                    outer
                };
                let CoreFormulaKind::Equals { left, right } = entry.kind else {
                    return Err(invalid());
                };
                let span = range(&entry.source)?;
                if outer_span.start <= current_range.start
                    || outer_span.end >= current_range.end
                    || !used_formulas.insert(*formula)
                    || range(&core.terms().get(left).ok_or_else(invalid)?.source)?.start
                        != span.start
                    || range(&core.terms().get(right).ok_or_else(invalid)?.source)?.end != span.end
                {
                    return Err(invalid());
                }
                if matches!(current.kind, CoreAlgorithmStmtKind::If { .. }) {
                    if branch.is_none() {
                        return Err(invalid());
                    }
                    previous_end = outer_span.end;
                } else {
                    assertions.insert(*id, *formula);
                }
                vec![left, right]
            }
            CoreAlgorithmStmtKind::Return(Some(value)) if returns.contains(&(*id, *value)) => {
                vec![*value]
            }
            _ => return Err(invalid()),
        };
        let mut operand_end = current_range.start;
        for term_id in terms {
            let term = core.terms().get(term_id).ok_or_else(invalid)?;
            let span = range(&term.source)?;
            if let CoreTermKind::Var(var) = term.kind {
                check_read(&term.source, var, &visible)?;
            }
            let closed = parameters.is_empty()
                && !stateful
                && matches!(&term.kind, CoreTermKind::Numeral(n) if n == "0");
            if !(closed || matches!(term.kind, CoreTermKind::Var(var) if available.contains(&var)))
                || span.start < operand_end
                || span.end > current_range.end
                || !used_terms.insert(term_id)
            {
                return Err(invalid());
            }
            operand_end = span.end;
        }
        if let CoreAlgorithmStmtKind::Let { binder, .. } = &current.kind {
            available.insert(binder.var);
            visible.push(binder);
        }
    }
    let mut substituted = None;
    for ensures in &contracts.ensures {
        let formula = core.formulas().get(*ensures).ok_or_else(invalid)?;
        let CoreFormulaKind::Equals { left, right } = formula.kind else {
            return Err(invalid());
        };
        let ensures_range = range(&formula.source)?;
        let mut operands = Vec::new();
        let mut previous_end = ensures_range.start;
        for term_id in [left, right] {
            let term = core.terms().get(term_id).ok_or_else(invalid)?;
            let term_range = range(&term.source)?;
            if let CoreTermKind::Var(var) = term.kind {
                check_read(&term.source, var, &binders[..=parameters.len()])?;
            }
            if !used_terms.insert(term_id)
                || term_range.start < previous_end
                || term_range.end > ensures_range.end
            {
                return Err(invalid());
            }
            previous_end = term_range.end;
            operands.push(match term.kind {
                CoreTermKind::Var(var) if var == result.var => returned,
                CoreTermKind::Var(var) if inputs.contains(&var) => term_id,
                CoreTermKind::Numeral(ref n) if parameters.is_empty() && n == "0" => term_id,
                _ => return Err(invalid()),
            });
        }
        if ensures_range.start != range(&core.terms().get(left).ok_or_else(invalid)?.source)?.start
            || ensures_range.end != range(&core.terms().get(right).ok_or_else(invalid)?.source)?.end
            || ensures_range.start <= result_range.end
            || ensures_range.end
                >= range(
                    &core
                        .algorithm_statements()
                        .get(algorithm.statements[0])
                        .ok_or_else(invalid)?
                        .source,
                )?
                .start
            || !used_formulas.insert(*ensures)
        {
            return Err(invalid());
        }
        if stateful {
            substituted = Some((operands[0], operands[1]));
        }
    }
    if !reads.is_empty() || used_formulas.len() != core.formulas().len() {
        return Err(invalid());
    }
    let mut header_terms = core
        .terms()
        .iter()
        .filter(|(id, _)| !used_terms.contains(id))
        .map(|(_, term)| Ok((range(&term.source)?, term)))
        .collect::<Result<Vec<_>, String>>()?;
    header_terms.sort_by_key(|(span, _)| span.start);
    if header_terms.len() != parameters.len() {
        return Err(invalid());
    }
    let mut end = owner_range.start;
    for ((span, term), parameter) in header_terms.iter().zip(parameters) {
        if span.start <= end
            || span.end >= result_range.start
            || term.kind != CoreTermKind::Var(parameter.var)
        {
            return Err(invalid());
        }
        end = span.end;
    }
    let mut correspondence = Vec::new();
    let mut source_key = String::new();
    if let Some(source) = core.algorithm_source() {
        // CFG and expected_sites both use Core order. Match each plain clause
        // to its original equality occurrence first, even for identical goals.
        let definition = source.node(owner).ok_or_else(invalid)?;
        let mut ensures = contracts.ensures.iter();
        for &child in &definition.children {
            let clause = source.node(child).ok_or_else(invalid)?;
            if clause.kind.as_str() != "AlgorithmEnsuresClause" {
                continue;
            }
            let [_, expression] = clause.children.as_slice() else {
                return Err(invalid());
            };
            check_formula(*expression, *ensures.next().ok_or_else(invalid)?)?;
        }
        if ensures.next().is_some() || !formula_roots.is_empty() {
            return Err(invalid());
        }
        // Bind even zero-clause sets and equal-width edits to the checked tree.
        // This key is never a replacement for the structural checks or replay.
        let mut encoding = Vec::new();
        for (_, node) in source.iter() {
            let kind = node.kind.as_str().as_bytes();
            encoding.extend((kind.len() as u64).to_be_bytes());
            encoding.extend(kind);
            if let mizar_session::SourceAnchor::Range(span) = node.anchor {
                encoding.extend(span.start.to_be_bytes());
                encoding.extend(span.end.to_be_bytes());
            }
            encoding.extend((node.children.len() as u64).to_be_bytes());
            for child in &node.children {
                encoding.extend((child.index() as u64).to_be_bytes());
            }
        }
        let digest = mizar_session::bridge_fingerprint_hash(ALGORITHM_GENERATION_V2, &encoding);
        source_key = format!(";algorithm-v2={}", digest.to_lower_hex());
        let mut headers = source
            .iter()
            .filter(|(_, n)| n.kind.as_str() == "AlgorithmParameters");
        let (_, header) = headers.next().ok_or_else(invalid)?;
        let [open, written @ .., close] = header.children.as_slice() else {
            return Err(invalid());
        };
        if headers.next().is_some()
            || written.len() != (2 * parameters.len()).saturating_sub(1)
            || source.node(*open).ok_or_else(invalid)?.kind.as_str() != symbol("(")
            || source.node(*close).ok_or_else(invalid)?.kind.as_str() != symbol(")")
            || written.iter().skip(1).step_by(2).any(|id| {
                source
                    .node(*id)
                    .is_none_or(|n| n.kind.as_str() != symbol(","))
            })
        {
            return Err(invalid());
        }
        for ((site, (_, term)), parameter) in
            written.iter().step_by(2).zip(&header_terms).zip(parameters)
        {
            let token = source.node(*site).ok_or_else(invalid)?;
            let name = parameter.source_name.as_deref().ok_or_else(invalid)?;
            if token.anchor != mizar_session::SourceAnchor::Range(range(&term.source)?)
                || token.kind.as_str() != identifier(name)
                || term.source.provenance[0].key.as_str()
                    != format!("algorithm/source-node#{}", site.index())
            {
                return Err(invalid());
            }
            correspondence.extend([parameter.source.clone(), term.source.clone()]);
        }
        // Object storage is same-value. Link the result guard to the checked
        // type of this exact read, independently of any postcondition equality.
        for &(_, returned) in &returns {
            let value = core.terms().get(returned).ok_or_else(invalid)?;
            match &value.kind {
                CoreTermKind::Var(var) => {
                    let binder = binders
                        .iter()
                        .find(|b| b.var == *var && b.var != result.var)
                        .ok_or_else(invalid)?;
                    let guard = core
                        .formulas()
                        .get(binder.ty_guard.ok_or_else(invalid)?)
                        .ok_or_else(invalid)?;
                    correspondence.push(guard.source.clone());
                }
                CoreTermKind::Numeral(n) if n == "0" && parameters.is_empty() => {}
                _ => return Err(invalid()),
            }
            correspondence.extend([value.source.clone(), result.source.clone()]);
        }
    }
    let flow_output = build_control_flow_ir(core);
    let (flow_id, flow) = flow_output.flows.iter().next().ok_or_else(invalid)?;
    let block = flow.blocks.get(flow.entry).ok_or_else(invalid)?;
    let context = flow.contexts.get(block.context_in).ok_or_else(invalid)?;
    let mut locals = flow
        .locals
        .iter()
        .filter(|(_, row)| row.kind == LocalKind::Parameter);
    let mut initialized = BTreeSet::new();
    for parameter in parameters {
        let (id, local) = locals.next().ok_or_else(invalid)?;
        if local.algorithm != algorithm_id
            || local.binder != *parameter
            || local.declaration != LocalDeclaration::Parameter
            || local.ghost
            || local.mutability != LocalMutability::Immutable
            || local.initialized_at.is_some()
            || local.source != parameter.source
            || !initialized.insert(id)
        {
            return Err(invalid());
        }
    }
    if locals.next().is_some()
        || !initialized.iter().eq(&context.definitely_initialized)
        || !flow.locals.iter().any(|(_, local)| {
            local.kind == LocalKind::Result
                && local.binder == *result
                && local.algorithm == algorithm_id
        })
    {
        return Err(invalid());
    }
    let return_block = if let Some((loop_statement, condition, invariant, assignment)) = source_loop
    {
        let Some(ControlFlowStatementPlacement::LoopHeader { loop_id, header }) =
            flow.source_map.statement_placements.get(&loop_statement)
        else {
            return Err(invalid());
        };
        let loop_row = flow.loops.get(*loop_id).ok_or_else(invalid)?;
        let header_block = flow.blocks.get(*header).ok_or_else(invalid)?;
        let body_block = flow.blocks.get(loop_row.body).ok_or_else(invalid)?;
        if flow.loops.len() != 1
            || flow.blocks.len() != 4
            || loop_row.header != *header
            || loop_row.algorithm != algorithm_id
            || loop_row.condition != condition
            || loop_row.invariants != [invariant]
            || !loop_row.decreasing.is_empty()
            || block.terminator != ControlFlowTerminator::Goto(*header)
            || header_block.terminator
                != (ControlFlowTerminator::Branch {
                    condition,
                    then_block: loop_row.body,
                    else_block: loop_row.exit,
                })
            || body_block.statements != [assignment]
            || body_block.terminator != ControlFlowTerminator::Goto(*header)
            || flow.contracts.loop_invariants.len() != 2
            || flow.termination.partial_sites.len() != 2
        {
            return Err(invalid());
        }
        loop_row.exit
    } else {
        flow.entry
    };
    let return_blocks = if let Some((condition, _, _)) = branch {
        let ControlFlowTerminator::Branch {
            condition: tested,
            then_block,
            else_block,
        } = block.terminator
        else {
            return Err(invalid());
        };
        if tested != condition || flow.blocks.len() != 4 || then_block == else_block {
            return Err(invalid());
        }
        vec![then_block, else_block]
    } else {
        vec![return_block]
    };
    let mut expected_sites = Vec::new();
    for (index, ((exit_id, exit), &(id, value))) in flow.exits.iter().zip(&returns).enumerate() {
        let block = flow.blocks.get(exit.from).ok_or_else(invalid)?;
        if exit.kind != ControlFlowExitKind::Return
            || exit.statement != Some(id)
            || exit.algorithm != algorithm_id
            || exit.from != return_blocks[index]
            || block.reachable != Reachability::Reachable
            || block.terminator != ControlFlowTerminator::Return(Some(value))
        {
            return Err(invalid());
        }
        if let Some((condition, _, _)) = branch {
            let context = flow.contexts.get(block.context_in).ok_or_else(invalid)?;
            if context
                .path_conditions
                .iter()
                .copied()
                .ne((index == 0).then_some(condition))
                || context
                    .negated_path_conditions
                    .iter()
                    .copied()
                    .ne((index == 1).then_some(condition))
                || !initialized.iter().eq(&context.definitely_initialized)
            {
                return Err(invalid());
            }
        }
        for &clause in &contracts.ensures {
            expected_sites.push((exit_id, exit.from, id, clause, value, index));
        }
    }
    if flow_output.flows.len() != 1
        || flow.item != algorithm.item
        || flow.algorithm != algorithm_id
        || flow.symbol != algorithm.symbol
        || (branch.is_none() && source_loop.is_none() && flow.blocks.len() != 1)
        || flow.exits.len() != returns.len()
        || flow.locals.len() != binders.len()
        || (!stateful && branch.is_none() && flow.contexts.len() != 1)
        || !flow.diagnostics.is_empty()
        || block.reachable != Reachability::Reachable
        || !context.available_facts.is_empty()
        || !context.path_conditions.is_empty()
        || (!stateful && !flow.assignment_effects.is_empty())
        || !flow.call_sites.is_empty()
        || (source_loop.is_none() && !flow.loops.is_empty())
        || (!stateful && !flow.context_facts.is_empty())
    {
        return Err(invalid());
    }
    if let Some((pick_id, binder)) = pick {
        let (local_id, local) = flow
            .locals
            .iter()
            .find(|(_, local)| local.binder.var == binder.var)
            .ok_or_else(invalid)?;
        let mut effects = flow.assignment_effects.iter();
        let (_, effect) = effects.next().ok_or_else(invalid)?;
        if effects.next().is_some() {
            return Err(invalid());
        }
        if local.declaration != LocalDeclaration::PickRuntime
            || local.binder != *binder
            || local.kind
                != (LocalKind::Pick {
                    witness_ty: binder.ty_guard,
                })
            || local.mutability != LocalMutability::Immutable
            || local.ghost
            || local.initialized_at != Some(pick_id)
            || effect.statement != pick_id
            || effect.target != AssignmentEffectTarget::Local(local_id)
            || !flow.context_facts.is_empty()
            || !flow.ghost_effects.ghost_assignment_effects.is_empty()
        {
            return Err(invalid());
        }
    }
    let handoff = build_obligation_seed_handoff(core, &flow_output);
    let ghost_effects = &flow.ghost_effects.ghost_assignment_effects;
    if generalized
        && (ghost_effects.len() != ghost_writes.len()
            || ghost_effects
                .iter()
                .zip(&ghost_writes)
                .any(|(effect, statement)| {
                    flow.assignment_effects
                        .get(*effect)
                        .is_none_or(|row| row.statement != *statement)
                }))
    {
        return Err(invalid());
    }
    if handoff.entries.len()
        != 1 + usize::from(pick.is_some())
            + expected_sites.len()
            + assertions.len()
            + ghost_effects.len()
            + if source_loop.is_some() { 3 } else { 0 }
    {
        return Err(invalid());
    }
    let mut matched_sites = BTreeSet::new();
    for (_, entry) in handoff.entries.iter() {
        if let ObligationHandoffOrigin::ExistingCore { seed } = entry.origin {
            if inhabitation.is_none_or(|(id, row)| id != seed || row != &entry.seed)
                || entry.flow_site.is_some()
            {
                return Err(invalid());
            }
            continue;
        }
        let site = entry.flow_site.as_ref().ok_or_else(invalid)?;
        if entry.origin
            != (ObligationHandoffOrigin::FlowDerived {
                flow: flow_id,
                algorithm: algorithm_id,
            })
            || entry.seed.owner != algorithm.item
            || entry.seed.status != ObligationSeedStatus::Deferred
            || !entry.seed.context.is_empty()
            || !entry.seed.diagnostics.is_empty()
        {
            return Err(invalid());
        }
        match site.kind {
            ControlFlowObligationSiteKind::Ensures
                if entry.seed.kind == ObligationSeedKind::AlgorithmContract
                    && matched_sites.insert(site.ordinal)
                    && expected_sites.get(site.ordinal).is_some_and(|&(exit, block, id, clause, ..)| {
                        entry.seed.goal == Some(clause) && site.statement == Some(id)
                            && site.block == Some(block) && site.exit == Some(exit)
                    }) => {}
            ControlFlowObligationSiteKind::StatementAssertion
                if site.statement.and_then(|id| assertions.get(&id)).copied()
                    == entry.seed.goal
                    && entry.seed.goal.is_some()
                    && entry.seed.kind == ObligationSeedKind::AlgorithmContract
                    && site.block == Some(flow.entry)
                    && site.exit.is_none() => {}
            ControlFlowObligationSiteKind::GhostAssignment
                if entry.seed.kind == ObligationSeedKind::GhostErasure
                    && entry.seed.goal.is_none()
                    && site.exit.is_none()
                    && site.block == Some(flow.entry)
                    && ghost_effects.get(site.ordinal).copied() == site.assignment_effect
                    && site.assignment_effect.and_then(|id| flow.assignment_effects.get(id)).is_some_and(|effect| {
                        let mut provenance = effect.source.provenance.clone();
                        provenance.push(mizar_core::core_ir::CoreProvenance::new(
                            CoreProvenancePhase::Generated,
                            format!("flow-handoff:ghost-assignment:{}", site.ordinal),
                        ));
                        Some(effect.statement) == site.statement
                            && entry.seed.source == effect.source.clone().with_provenance(provenance)
                            && matches!(effect.target, AssignmentEffectTarget::Local(local) if Some(local) == site.local && flow.locals.get(local).is_some_and(|local| local.ghost && local.algorithm == algorithm_id))
                    }) => {}
            ControlFlowObligationSiteKind::LoopInvariant
                if source_loop.is_some_and(|(_, _, invariant, _)| entry.seed.goal == Some(invariant))
                    && entry.seed.kind == ObligationSeedKind::AlgorithmContract
                    && matches!(flow_invariant_site(&entry.seed, site, flow), Some(LoopInvariantPhase::Entry | LoopInvariantPhase::Preservation)) => {}
            ControlFlowObligationSiteKind::PartialTermination
                if entry.seed.kind == ObligationSeedKind::AlgorithmTermination
                    && entry.seed.goal.is_none()
                    && site.statement.is_none()
                    && site.exit.is_none() => {}
            _ => return Err(invalid()),
        }
    }
    if matched_sites.len() != expected_sites.len() {
        return Err(invalid());
    }
    let intake = SeedIntakeTable::try_from_handoff(&handoff).map_err(|error| error.to_string())?;
    let package = core.module_id().package().as_str();
    let path = core.module_id().path().as_str();
    let module = VcModuleRef::new(format!(
        "package={}:{};module={}:{}{source_key}",
        package.len(),
        package,
        path.len(),
        path
    ));
    let candidates = CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
        schema_version: generation_schema,
        module: &module,
        intake: &intake,
        handoff: &handoff,
        flow_output: Some(&flow_output),
    })
    .map_err(|error| error.to_string())?;
    let raw = CoreGenerationCandidateSet::try_normalize(VcNormalizationInput {
        schema_version: vc_schema,
        snapshot,
        source: core.source_id(),
        candidates: &candidates,
    })
    .map_err(|error| error.to_string())?;
    if raw.vcs().len()
        != usize::from(pick.is_some())
            + expected_sites.len()
            + assertions.len()
            + if source_loop.is_some() { 2 } else { 0 }
        || raw.seed_accounting().len() != handoff.entries.len()
        || candidates
            .no_candidates()
            .iter()
            .map(|row| row.handoff)
            .collect::<BTreeSet<_>>()
            != handoff
                .entries
                .iter()
                .filter_map(|(id, entry)| {
                    matches!(
                        entry.seed.kind,
                        ObligationSeedKind::AlgorithmTermination | ObligationSeedKind::GhostErasure
                    )
                    .then_some(id)
                })
                .collect::<BTreeSet<_>>()
    {
        return Err(invalid());
    }
    // Reconstruct the expected return sequent from source occurrences and
    // reaching definitions independently of the producer's substitution map.
    let verify = |set: VcSet| -> Result<VcSet, String> {
        if !generalized {
            return Ok(set);
        }
        if set.vcs().len() != raw.vcs().len() || set.seed_accounting() != raw.seed_accounting() {
            return Err(invalid());
        }
        let mut posts = 0;
        for (vc, original) in set.vcs().iter().zip(raw.vcs()) {
            let entries = vc.local_context.entries();
            if vc.seed != original.seed
                || vc.kind != original.kind
                || vc.status != VcStatus::Open
                || vc.proof_hint.is_some()
                || entries.len() < parameters.len()
                || vc.premises.len() != entries.len() + usize::from(source_loop.is_some())
                || !entries.iter().map(|e| PremiseRef::LocalContext(e.id)).eq(vc
                    .premises
                    .iter()
                    .take(entries.len())
                    .cloned())
                || (source_loop.is_some()
                    && !matches!(
                        vc.premises.last(),
                        Some(PremiseRef::ConservativeUnknown { .. })
                    ))
                || !vc
                    .source
                    .related
                    .split_last()
                    .is_some_and(|(_, prior)| prior.ends_with(&correspondence))
            {
                return Err(invalid());
            }
            for (parameter, entry) in parameters.iter().zip(entries) {
                if entry.kind != ContextEntryKind::CheckerFact
                    || entry.formula != parameter.ty_guard.map(VcFormulaRef::Core)
                    || entry.provenance.is_empty()
                {
                    return Err(invalid());
                }
            }
            let site = handoff
                .entries
                .get(vc.seed.handoff)
                .and_then(|e| e.flow_site.as_ref())
                .ok_or_else(invalid)?;
            let consumer = match (&vc.kind, source_loop) {
                (
                    VcKind::LoopInvariant {
                        phase: LoopInvariantPhase::Entry,
                    },
                    Some((head, ..)),
                ) => head,
                (
                    VcKind::LoopInvariant {
                        phase: LoopInvariantPhase::Preservation,
                    },
                    Some((.., write)),
                ) => write,
                _ => site.statement.ok_or_else(invalid)?,
            };
            let statement = core
                .algorithm_statements()
                .get(consumer)
                .ok_or_else(invalid)?;
            if vc.source.related.last() != Some(&statement.source) {
                return Err(invalid());
            }
            // Read definitions backwards from the consumer. Do not consult
            // the producer's mutable values or projected contexts.
            let reaching = |id, before: usize| -> Result<VcProgramValue, String> {
                let CoreTermKind::Var(var) = core.terms().get(id).ok_or_else(invalid)?.kind else {
                    return Err(invalid());
                };
                let definition = statement_order[..before]
                    .iter()
                    .rev()
                    .find(|id| {
                        core.algorithm_statements()
                            .get(**id)
                            .is_some_and(|stmt| match &stmt.kind {
                                CoreAlgorithmStmtKind::Let { binder, .. } => binder.var == var,
                                CoreAlgorithmStmtKind::AssignLocal { target, .. } => *target == var,
                                CoreAlgorithmStmtKind::While { .. } => !inputs.contains(&var),
                                _ => false,
                            })
                    })
                    .copied();
                Ok(VcProgramValue { var, definition })
            };
            let mut stop = 0;
            if stateful {
                let shape = |formula| {
                    let VcFormulaRef::Generated(id) = formula else {
                        return Err(invalid());
                    };
                    Ok(&set
                        .generated_formulas()
                        .get(id.index())
                        .ok_or_else(invalid)?
                        .shape)
                };
                let negate = |formula| {
                    let VcGeneratedFormulaShape::Not(child) = shape(formula)? else {
                        return Err(invalid());
                    };
                    Ok(*child)
                };
                let check = |id, actual, before| {
                    let (inner, actual) = match core.formulas().get(id).ok_or_else(invalid)?.kind {
                        CoreFormulaKind::Not(child) => (child, negate(actual)?),
                        _ => (id, actual),
                    };
                    let CoreFormulaKind::Equals { left, right } =
                        core.formulas().get(inner).ok_or_else(invalid)?.kind
                    else {
                        return Err(invalid());
                    };
                    if *shape(actual)?
                        != (VcGeneratedFormulaShape::ProgramEquals {
                            left: reaching(left, before)?,
                            right: reaching(right, before)?,
                        })
                    {
                        return Err(invalid());
                    }
                    Ok(())
                };
                let mut facts = entries[parameters.len()..].iter();
                let mut next = |kind| {
                    let fact = facts.next().ok_or_else(invalid)?;
                    if fact.kind != kind || fact.provenance.is_empty() {
                        return Err(invalid());
                    }
                    fact.formula.ok_or_else(invalid)
                };
                let guard = |subject: VcProgramValue| {
                    let id = binders
                        .iter()
                        .find(|b| b.var == subject.var)
                        .and_then(|b| b.ty_guard)
                        .ok_or_else(invalid)?;
                    let CoreFormulaKind::TypePred { ty, .. } =
                        &core.formulas().get(id).ok_or_else(invalid)?.kind
                    else {
                        return Err(invalid());
                    };
                    Ok(VcGeneratedFormulaShape::ProgramTypePredicate {
                        subject,
                        ty: ty.clone(),
                    })
                };
                let mut start = 0;
                if let Some((head, condition, invariant, assignment)) = source_loop {
                    // [initializer, loop head, body write, return]. The exit
                    // observes the head, never the preservation edge's write.
                    stop = match vc.kind {
                        VcKind::LoopInvariant {
                            phase: LoopInvariantPhase::Entry,
                        } => 1,
                        VcKind::LoopInvariant {
                            phase: LoopInvariantPhase::Preservation,
                        } => 3,
                        VcKind::AlgorithmPostcondition => 2,
                        _ => return Err(invalid()),
                    };
                    if stop != 1 {
                        start = 2;
                        let CoreAlgorithmStmtKind::AssignLocal { target, .. } = core
                            .algorithm_statements()
                            .get(assignment)
                            .ok_or_else(invalid)?
                            .kind
                        else {
                            return Err(invalid());
                        };
                        if *shape(next(ContextEntryKind::PostHavocFact)?)?
                            != guard(VcProgramValue {
                                var: target,
                                definition: Some(head),
                            })?
                        {
                            return Err(invalid());
                        }
                        check(
                            invariant,
                            next(ContextEntryKind::LoopInvariantAvailable)?,
                            2,
                        )?;
                        let path = next(ContextEntryKind::AlgorithmPathCondition)?;
                        check(condition, if stop == 2 { negate(path)? } else { path }, 2)?;
                    }
                    if stop != 2 {
                        check(invariant, vc.goal, stop)?;
                    }
                } else {
                    stop = statement_order
                        .iter()
                        .position(|id| Some(*id) == site.statement)
                        .ok_or_else(invalid)?;
                    if vc.kind == VcKind::AlgorithmAssertion {
                        check(
                            *assertions.get(&statement_order[stop]).ok_or_else(invalid)?,
                            vc.goal,
                            stop,
                        )?;
                    } else if vc.kind != VcKind::AlgorithmPostcondition {
                        return Err(invalid());
                    }
                }
                for (index, &id) in statement_order.iter().enumerate().take(stop).skip(start) {
                    let (var, value) = match &core
                        .algorithm_statements()
                        .get(id)
                        .ok_or_else(invalid)?
                        .kind
                    {
                        CoreAlgorithmStmtKind::Let {
                            binder,
                            value: Some(value),
                            ..
                        } => (binder.var, *value),
                        CoreAlgorithmStmtKind::AssignLocal { target, value } => (*target, *value),
                        CoreAlgorithmStmtKind::Snapshot { .. } => continue,
                        CoreAlgorithmStmtKind::Assert { formula } => {
                            let (handoff, _) = handoff
                                .entries
                                .iter()
                                .find(|(_, e)| {
                                    e.flow_site
                                        .as_ref()
                                        .is_some_and(|s| s.statement == Some(id))
                                })
                                .ok_or_else(invalid)?;
                            check(
                                *formula,
                                next(ContextEntryKind::PendingAlgorithmAssertion { handoff })?,
                                index,
                            )?;
                            continue;
                        }
                        _ => return Err(invalid()),
                    };
                    let left = VcProgramValue {
                        var,
                        definition: Some(id),
                    };
                    if *shape(next(ContextEntryKind::GeneratedFact)?)?
                        != (VcGeneratedFormulaShape::ProgramEquals {
                            left,
                            right: reaching(value, index)?,
                        })
                        || *shape(next(ContextEntryKind::GeneratedFact)?)? != guard(left)?
                    {
                        return Err(invalid());
                    }
                }
                if facts.next().is_some() {
                    return Err(invalid());
                }
            } else if entries.len() != parameters.len() + usize::from(branch.is_some()) {
                return Err(invalid());
            }
            if vc.kind != VcKind::AlgorithmPostcondition {
                continue;
            }
            posts += 1;
            let VcFormulaRef::Core(clause) = original.goal else {
                return Err(invalid());
            };
            let CoreFormulaKind::Equals { left, right } =
                core.formulas().get(clause).ok_or_else(invalid)?.kind
            else {
                return Err(invalid());
            };
            let &(_, _, id, expected_clause, returned, arm) =
                expected_sites.get(site.ordinal).ok_or_else(invalid)?;
            if clause != expected_clause || consumer != id {
                return Err(invalid());
            }
            if let Some((condition, _, _)) = branch {
                let path = entries.get(parameters.len()).ok_or_else(invalid)?;
                if entries.len() != parameters.len() + 1
                    || path.kind != ContextEntryKind::AlgorithmPathCondition
                    || match path.formula {
                        Some(VcFormulaRef::Core(f)) => arm != 0 || f != condition,
                        Some(VcFormulaRef::Generated(f)) => {
                            arm != 1
                                || set.generated_formulas().get(f.index()).is_none_or(|row| {
                                    row.shape
                                        != VcGeneratedFormulaShape::Not(VcFormulaRef::Core(
                                            condition,
                                        ))
                                })
                        }
                        _ => true,
                    }
                {
                    return Err(invalid());
                }
            }
            let expected = |id| -> Result<CoreTermId, String> {
                let term = core.terms().get(id).ok_or_else(invalid)?;
                if term.kind == CoreTermKind::Var(result.var) {
                    Ok(returned)
                } else {
                    Ok(id)
                }
            };
            let VcFormulaRef::Generated(goal) = vc.goal else {
                return Err(invalid());
            };
            let formula = set
                .generated_formulas()
                .get(goal.index())
                .ok_or_else(invalid)?;
            let (left, right) = (expected(left)?, expected(right)?);
            let shape = if stateful {
                VcGeneratedFormulaShape::ProgramEquals {
                    left: reaching(left, stop)?,
                    right: reaching(right, stop)?,
                }
            } else {
                VcGeneratedFormulaShape::Equals { left, right }
            };
            if formula.kind != VcGeneratedFormulaKind::AlgorithmPostcondition
                || formula.shape != shape
            {
                return Err(invalid());
            }
        }
        if posts != expected_sites.len() {
            return Err(invalid());
        }
        Ok(set)
    };
    let mut entries = Vec::new();
    for (index, parameter) in parameters.iter().enumerate() {
        let guard = parameter.ty_guard.ok_or_else(invalid)?;
        let provenance = if stateful && !generalized {
            Vec::new()
        } else {
            core.formulas()
                .get(guard)
                .ok_or_else(invalid)?
                .source
                .provenance
                .iter()
                .cloned()
                .map(|core| VcProvenance {
                    phase: VcProvenancePhase::CoreHandoff,
                    key: "algorithm-parameter-type".into(),
                    core: Some(core),
                })
                .collect()
        };
        entries.push(ContextEntry {
            id: ContextEntryId::new(index),
            sort_key: if stateful {
                format!("algorithm-state-{index:08}")
            } else if generalized {
                format!("algorithm-parameter-type-{index:020}")
            } else {
                "algorithm-parameter-type-0000".to_owned()
            }
            .into(),
            kind: ContextEntryKind::CheckerFact,
            formula: Some(VcFormulaRef::Core(guard)),
            provenance,
        });
    }
    if stateful {
        let mut generated = Vec::new();
        let mut values = parameters
            .iter()
            .map(|p| {
                (
                    p.var,
                    VcProgramValue {
                        var: p.var,
                        definition: None,
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let mut projected = BTreeMap::new();
        let mut goals = BTreeMap::new();
        let mut preceding = BTreeSet::new();
        for id in &algorithm.statements {
            let current = core.algorithm_statements().get(*id).ok_or_else(invalid)?;
            let provenance = current
                .source
                .provenance
                .iter()
                .cloned()
                .map(|core| VcProvenance {
                    phase: VcProvenancePhase::CoreHandoff,
                    key: "algorithm-state".into(),
                    core: Some(core),
                })
                .collect::<Vec<_>>();
            let mut new_fact = None;
            match &current.kind {
                CoreAlgorithmStmtKind::Pick { binder, .. } if pick.is_some() => {
                    let subject = VcProgramValue {
                        var: binder.var,
                        definition: Some(*id),
                    };
                    values.insert(binder.var, subject);
                    let guard = binder.ty_guard.ok_or_else(invalid)?;
                    let CoreFormulaKind::TypePred { ty, .. } =
                        &core.formulas().get(guard).ok_or_else(invalid)?.kind
                    else {
                        return Err(invalid());
                    };
                    let formula = VcGeneratedFormulaId::new(generated.len());
                    generated.push(VcGeneratedFormula {
                        id: formula,
                        kind: VcGeneratedFormulaKind::AlgorithmStateFact,
                        shape: VcGeneratedFormulaShape::ProgramTypePredicate {
                            subject,
                            ty: ty.clone(),
                        },
                        provenance: provenance.clone(),
                    });
                    let index = entries.len();
                    entries.push(ContextEntry {
                        id: ContextEntryId::new(index),
                        sort_key: format!("algorithm-state-{index:08}").into(),
                        kind: ContextEntryKind::GeneratedFact,
                        formula: Some(VcFormulaRef::Generated(formula)),
                        provenance: provenance.clone(),
                    });
                }
                CoreAlgorithmStmtKind::Let {
                    binder,
                    value: Some(value),
                    ghost: _,
                } => {
                    let rhs =
                        source_program_value(core, *value, &mut values, Some((binder.var, *id)))?;
                    let lhs = values[&binder.var];
                    new_fact = Some((lhs, rhs, binder.ty_guard.ok_or_else(invalid)?));
                }
                CoreAlgorithmStmtKind::AssignLocal { target, value } => {
                    let rhs =
                        source_program_value(core, *value, &mut values, Some((*target, *id)))?;
                    let lhs = values[target];
                    let guard = binders
                        .iter()
                        .find(|binder| binder.var == *target)
                        .and_then(|binder| binder.ty_guard)
                        .ok_or_else(invalid)?;
                    new_fact = Some((lhs, rhs, guard));
                }
                CoreAlgorithmStmtKind::Snapshot { captures, .. } => {
                    let Some(ControlFlowStatementPlacement::Snapshot {
                        block,
                        context: saved,
                        captures: locals,
                    }) = flow.source_map.statement_placements.get(id)
                    else {
                        return Err(invalid());
                    };
                    let saved = flow.contexts.get(*saved).ok_or_else(invalid)?;
                    let expected_locals = captures
                        .iter()
                        .map(|var| {
                            flow.locals
                                .iter()
                                .find(|(_, local)| {
                                    local.binder.var == *var && local.algorithm == algorithm_id
                                })
                                .map(|(id, _)| id)
                                .ok_or_else(invalid)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let effects = flow
                        .assignment_effects
                        .iter()
                        .filter_map(|(id, effect)| {
                            preceding.contains(&effect.statement).then_some(id)
                        })
                        .collect::<Vec<_>>();
                    let initialized = flow
                        .locals
                        .iter()
                        .filter_map(|(id, local)| {
                            values.contains_key(&local.binder.var).then_some(id)
                        })
                        .collect::<Vec<_>>();
                    let facts = flow
                        .context_facts
                        .iter()
                        .filter_map(|(id, fact)| {
                            preceding
                                .iter()
                                .any(|statement| assertions.get(statement) == Some(&fact.formula))
                                .then_some(id)
                        })
                        .collect::<Vec<_>>();
                    if *block != flow.entry
                        || *locals != expected_locals
                        || captures.iter().any(|var| !values.contains_key(var))
                        || saved.assignment_effects != effects
                        || saved.definitely_initialized != initialized
                        || saved.available_facts != facts
                        || !saved.path_conditions.is_empty()
                        || !saved.maybe_assigned.is_empty()
                        || !saved.call_effects.is_empty()
                        || !saved.active_invariants.is_empty()
                        || !saved.loop_stack.is_empty()
                    {
                        return Err(invalid());
                    }
                }
                CoreAlgorithmStmtKind::While {
                    condition,
                    invariants,
                    body,
                    ..
                } => {
                    let invariant = invariants[0];
                    let assignment = body[0];
                    let CoreAlgorithmStmtKind::AssignLocal { target, value } = core
                        .algorithm_statements()
                        .get(assignment)
                        .ok_or_else(invalid)?
                        .kind
                    else {
                        return Err(invalid());
                    };
                    // The actual body is the complete MayWrite set for this bounded profile.
                    let target_guard = binders
                        .iter()
                        .find(|binder| binder.var == target)
                        .and_then(|binder| binder.ty_guard)
                        .ok_or_else(invalid)?;
                    let CoreFormulaKind::TypePred { ty, .. } =
                        &core.formulas().get(target_guard).ok_or_else(invalid)?.kind
                    else {
                        return Err(invalid());
                    };
                    let invariant_sites = handoff
                        .entries
                        .iter()
                        .filter_map(|(id, entry)| {
                            let site = entry.flow_site.as_ref()?;
                            (site.kind == ControlFlowObligationSiteKind::LoopInvariant)
                                .then(|| {
                                    flow_invariant_site(&entry.seed, site, flow)
                                        .map(|phase| (phase, id))
                                })
                                .flatten()
                        })
                        .collect::<BTreeMap<_, _>>();
                    if invariant_sites.len() != 2 {
                        return Err(invalid());
                    }
                    let entry_handoff = *invariant_sites
                        .get(&LoopInvariantPhase::Entry)
                        .ok_or_else(invalid)?;
                    let preservation_handoff = *invariant_sites
                        .get(&LoopInvariantPhase::Preservation)
                        .ok_or_else(invalid)?;
                    let emit = |generated: &mut Vec<VcGeneratedFormula>, shape, kind| {
                        let id = VcGeneratedFormulaId::new(generated.len());
                        generated.push(VcGeneratedFormula {
                            id,
                            kind,
                            shape,
                            provenance: provenance.clone(),
                        });
                        VcFormulaRef::Generated(id)
                    };
                    let instantiate = |formula,
                                       values: &BTreeMap<_, VcProgramValue>,
                                       generated: &mut Vec<VcGeneratedFormula>|
                     -> Result<VcFormulaRef, String> {
                        let outer = &core.formulas().get(formula).ok_or_else(invalid)?.kind;
                        let inner = if let CoreFormulaKind::Not(child) = outer {
                            &core.formulas().get(*child).ok_or_else(invalid)?.kind
                        } else {
                            outer
                        };
                        let CoreFormulaKind::Equals { left, right } = *inner else {
                            return Err(invalid());
                        };
                        let operand = |id| -> Result<VcProgramValue, String> {
                            let CoreTermKind::Var(var) =
                                core.terms().get(id).ok_or_else(invalid)?.kind
                            else {
                                return Err(invalid());
                            };
                            values.get(&var).copied().ok_or_else(invalid)
                        };
                        let formula = emit(
                            generated,
                            VcGeneratedFormulaShape::ProgramEquals {
                                left: operand(left)?,
                                right: operand(right)?,
                            },
                            VcGeneratedFormulaKind::AlgorithmStateFact,
                        );
                        Ok(if matches!(outer, CoreFormulaKind::Not(_)) {
                            emit(
                                generated,
                                VcGeneratedFormulaShape::Not(formula),
                                VcGeneratedFormulaKind::AlgorithmPathCondition,
                            )
                        } else {
                            formula
                        })
                    };
                    goals.insert(
                        entry_handoff,
                        instantiate(invariant, &values, &mut generated)?,
                    );
                    projected.insert(entry_handoff, entries.clone());
                    // Retain only the immutable parameter context across the cutpoint.
                    // The local's new value has no equality with its entry value.
                    entries.truncate(parameters.len());
                    values.insert(
                        target,
                        VcProgramValue {
                            var: target,
                            definition: Some(*id),
                        },
                    );
                    let head_values = values.clone();
                    let head_type = emit(
                        &mut generated,
                        VcGeneratedFormulaShape::ProgramTypePredicate {
                            subject: values[&target],
                            ty: ty.clone(),
                        },
                        VcGeneratedFormulaKind::AlgorithmStateFact,
                    );
                    let head_invariant = instantiate(invariant, &values, &mut generated)?;
                    let guard = instantiate(*condition, &values, &mut generated)?;
                    let context = |rows: &[(ContextEntryKind, VcFormulaRef)]| {
                        let mut context = entries.clone();
                        for (kind, formula) in rows {
                            let index = context.len();
                            context.push(ContextEntry {
                                id: ContextEntryId::new(index),
                                sort_key: format!("algorithm-state-{index:08}").into(),
                                kind: kind.clone(),
                                formula: Some(*formula),
                                provenance: provenance.clone(),
                            });
                        }
                        context
                    };
                    let rhs =
                        source_program_value(core, value, &mut values, Some((target, assignment)))?;
                    let assignment_fact = emit(
                        &mut generated,
                        VcGeneratedFormulaShape::ProgramEquals {
                            left: values[&target],
                            right: rhs,
                        },
                        VcGeneratedFormulaKind::AlgorithmStateFact,
                    );
                    let assignment_type = emit(
                        &mut generated,
                        VcGeneratedFormulaShape::ProgramTypePredicate {
                            subject: values[&target],
                            ty: ty.clone(),
                        },
                        VcGeneratedFormulaKind::AlgorithmStateFact,
                    );
                    projected.insert(
                        preservation_handoff,
                        context(&[
                            (ContextEntryKind::PostHavocFact, head_type),
                            (ContextEntryKind::LoopInvariantAvailable, head_invariant),
                            (ContextEntryKind::AlgorithmPathCondition, guard),
                            (ContextEntryKind::GeneratedFact, assignment_fact),
                            (ContextEntryKind::GeneratedFact, assignment_type),
                        ]),
                    );
                    goals.insert(
                        preservation_handoff,
                        instantiate(invariant, &values, &mut generated)?,
                    );
                    let exit_guard = emit(
                        &mut generated,
                        VcGeneratedFormulaShape::Not(guard),
                        VcGeneratedFormulaKind::AlgorithmPathCondition,
                    );
                    let exit_context = context(&[
                        (ContextEntryKind::PostHavocFact, head_type),
                        (ContextEntryKind::LoopInvariantAvailable, head_invariant),
                        (ContextEntryKind::AlgorithmPathCondition, exit_guard),
                    ]);
                    entries = exit_context;
                    values = head_values;
                }
                CoreAlgorithmStmtKind::Assert { formula } => {
                    let outer = &core.formulas().get(*formula).ok_or_else(invalid)?.kind;
                    let equality = if let CoreFormulaKind::Not(child) = outer {
                        &core.formulas().get(*child).ok_or_else(invalid)?.kind
                    } else {
                        outer
                    };
                    let CoreFormulaKind::Equals { left, right } = *equality else {
                        return Err(invalid());
                    };
                    let mut goal =
                        VcFormulaRef::Generated(VcGeneratedFormulaId::new(generated.len()));
                    generated.push(VcGeneratedFormula {
                        id: VcGeneratedFormulaId::new(generated.len()),
                        kind: VcGeneratedFormulaKind::AlgorithmAssertion,
                        shape: VcGeneratedFormulaShape::ProgramEquals {
                            left: source_program_value(core, left, &mut values, None)?,
                            right: source_program_value(core, right, &mut values, None)?,
                        },
                        provenance: provenance.clone(),
                    });
                    if matches!(outer, CoreFormulaKind::Not(_)) {
                        let id = VcGeneratedFormulaId::new(generated.len());
                        generated.push(VcGeneratedFormula {
                            id,
                            kind: VcGeneratedFormulaKind::AlgorithmAssertion,
                            shape: VcGeneratedFormulaShape::Not(goal),
                            provenance: provenance.clone(),
                        });
                        goal = VcFormulaRef::Generated(id);
                    }
                    let (handoff_id, _) = handoff
                        .entries
                        .iter()
                        .find(|(_, entry)| {
                            entry.flow_site.as_ref().is_some_and(|site| {
                                site.kind == ControlFlowObligationSiteKind::StatementAssertion
                                    && site.statement == Some(*id)
                            })
                        })
                        .ok_or_else(invalid)?;
                    projected.insert(handoff_id, entries.clone());
                    goals.insert(handoff_id, goal);
                    let index = entries.len();
                    entries.push(ContextEntry {
                        id: ContextEntryId::new(index),
                        sort_key: format!("algorithm-state-{index:08}").into(),
                        kind: ContextEntryKind::PendingAlgorithmAssertion {
                            handoff: handoff_id,
                        },
                        formula: Some(goal),
                        provenance: provenance.clone(),
                    });
                }
                CoreAlgorithmStmtKind::Return(Some(_)) => {
                    if let Some((left, right)) = substituted {
                        let goal =
                            VcFormulaRef::Generated(VcGeneratedFormulaId::new(generated.len()));
                        generated.push(VcGeneratedFormula {
                            id: VcGeneratedFormulaId::new(generated.len()),
                            kind: VcGeneratedFormulaKind::AlgorithmPostcondition,
                            shape: VcGeneratedFormulaShape::ProgramEquals {
                                left: source_program_value(core, left, &mut values, None)?,
                                right: source_program_value(core, right, &mut values, None)?,
                            },
                            provenance: provenance.clone(),
                        });
                        let (handoff_id, _) = handoff
                            .entries
                            .iter()
                            .find(|(_, entry)| {
                                entry.flow_site.as_ref().is_some_and(|site| {
                                    site.kind == ControlFlowObligationSiteKind::Ensures
                                        && site.statement == Some(*id)
                                })
                            })
                            .ok_or_else(invalid)?;
                        projected.insert(handoff_id, entries.clone());
                        goals.insert(handoff_id, goal);
                    }
                }
                _ => return Err(invalid()),
            }
            preceding.insert(*id);
            if let Some((left, right, guard)) = new_fact {
                let CoreFormulaKind::TypePred { ty, .. } =
                    &core.formulas().get(guard).ok_or_else(invalid)?.kind
                else {
                    return Err(invalid());
                };
                for shape in [
                    VcGeneratedFormulaShape::ProgramEquals { left, right },
                    VcGeneratedFormulaShape::ProgramTypePredicate {
                        subject: left,
                        ty: ty.clone(),
                    },
                ] {
                    let formula =
                        VcFormulaRef::Generated(VcGeneratedFormulaId::new(generated.len()));
                    generated.push(VcGeneratedFormula {
                        id: VcGeneratedFormulaId::new(generated.len()),
                        kind: VcGeneratedFormulaKind::AlgorithmStateFact,
                        shape,
                        provenance: provenance.clone(),
                    });
                    let index = entries.len();
                    entries.push(ContextEntry {
                        id: ContextEntryId::new(index),
                        sort_key: format!("algorithm-state-{index:08}").into(),
                        kind: ContextEntryKind::GeneratedFact,
                        formula: Some(formula),
                        provenance: provenance.clone(),
                    });
                }
            }
        }
        if raw.vcs().is_empty() {
            return verify(raw.clone());
        }
        let mut vcs = raw.vcs().to_vec();
        for vc in &mut vcs {
            let candidate = candidates
                .candidate_for_handoff(vc.seed.handoff)
                .ok_or_else(invalid)?;
            let entry = handoff.entries.get(vc.seed.handoff).ok_or_else(invalid)?;
            if let ObligationHandoffOrigin::ExistingCore { seed } = entry.origin {
                if inhabitation.is_none_or(|(id, row)| {
                    id != seed || vc.goal != VcFormulaRef::Core(row.goal.unwrap())
                }) || vc.status != VcStatus::Open
                    || !vc.local_context.entries().is_empty()
                    || !vc.premises.is_empty()
                    || vc.proof_hint.is_some()
                {
                    return Err(invalid());
                }
                continue;
            }
            let site = entry.flow_site.as_ref().ok_or_else(invalid)?;
            let consuming_statement = site
                .statement
                .or_else(|| {
                    let (loop_statement, _, _, assignment) = source_loop?;
                    match flow_invariant_site(&entry.seed, site, flow)? {
                        LoopInvariantPhase::Entry => Some(loop_statement),
                        LoopInvariantPhase::Preservation => Some(assignment),
                        _ => None,
                    }
                })
                .ok_or_else(invalid)?;
            let statement = core
                .algorithm_statements()
                .get(consuming_statement)
                .ok_or_else(invalid)?;
            if vc.status != VcStatus::Open
                || vc.goal != VcFormulaRef::Core(entry.seed.goal.ok_or_else(invalid)?)
            {
                return Err(invalid());
            }
            vc.local_context = LocalContext::try_new(
                projected.remove(&vc.seed.handoff).ok_or_else(invalid)?,
                vc.local_context.policy_inputs().to_vec(),
            )
            .map_err(|error| error.to_string())?;
            vc.premises = vc
                .local_context
                .entries()
                .iter()
                .map(|entry| PremiseRef::LocalContext(entry.id))
                .collect();
            if source_loop.is_some() {
                vc.premises.push(PremiseRef::ConservativeUnknown {
                    reason: "unresolved source loop invariant obligations".into(),
                });
            }
            vc.goal = goals.remove(&vc.seed.handoff).ok_or_else(invalid)?;
            // Preserve the exact consuming program point separately from the contract formula's source.
            vc.source.related.extend(correspondence.iter().cloned());
            vc.source.related.push(statement.source.clone());
            vc.anchor = anchor_for_seed(AnchorForSeedInput {
                schema_version: generation_schema,
                seed: &entry.seed,
                kind: &vc.kind,
                owner: candidate.owner.clone(),
                label: candidate.label.clone(),
                source: &entry.seed.source,
                goal: vc.goal,
                local_context: &vc.local_context,
            });
        }
        if !projected.is_empty() || !goals.is_empty() {
            return Err(invalid());
        }
        return VcSet::try_new(VcSetParts {
            schema_version: vc_schema.clone(),
            snapshot,
            source: core.source_id(),
            module,
            generated_formulas: generated,
            vcs,
            seed_accounting: raw.seed_accounting().to_vec(),
        })
        .map_err(|error| error.to_string())
        .and_then(verify);
    }
    let mut generated = Vec::new();
    let mut vcs = raw.vcs().to_vec();
    for vc in &mut vcs {
        let candidate = candidates
            .candidate_for_handoff(vc.seed.handoff)
            .ok_or_else(invalid)?;
        let entry = handoff.entries.get(vc.seed.handoff).ok_or_else(invalid)?;
        let seed = &entry.seed;
        let ordinal = entry.flow_site.as_ref().ok_or_else(invalid)?.ordinal;
        let &(_, _, id, clause, value, arm) = expected_sites.get(ordinal).ok_or_else(invalid)?;
        if vc.kind != VcKind::AlgorithmPostcondition
            || vc.status != VcStatus::Open
            || vc.goal != VcFormulaRef::Core(clause)
        {
            return Err(invalid());
        }
        let CoreFormulaKind::Equals { left, right } =
            core.formulas().get(clause).ok_or_else(invalid)?.kind
        else {
            return Err(invalid());
        };
        let replace_result = |id| {
            if matches!(core.terms().get(id).map(|t| &t.kind), Some(CoreTermKind::Var(v)) if *v == result.var)
            {
                value
            } else {
                id
            }
        };
        let (left, right) = (replace_result(left), replace_result(right));
        let statement = core.algorithm_statements().get(id).ok_or_else(invalid)?;
        let mut entries = entries.clone();
        if let Some((condition, _, _)) = branch {
            let mut path = VcFormulaRef::Core(condition);
            if arm == 1 {
                let id = VcGeneratedFormulaId::new(generated.len());
                generated.push(VcGeneratedFormula {
                    id,
                    kind: VcGeneratedFormulaKind::AlgorithmPathCondition,
                    shape: VcGeneratedFormulaShape::Not(path),
                    provenance: vc.provenance.clone(),
                });
                path = VcFormulaRef::Generated(id);
            }
            entries.push(ContextEntry {
                id: ContextEntryId::new(entries.len()),
                sort_key: "algorithm-path".into(),
                kind: ContextEntryKind::AlgorithmPathCondition,
                formula: Some(path),
                provenance: vc.provenance.clone(),
            });
        }
        vc.premises = entries
            .iter()
            .map(|e| PremiseRef::LocalContext(e.id))
            .collect();
        vc.local_context =
            LocalContext::try_new(entries, vc.local_context.policy_inputs().to_vec())
                .map_err(|error| error.to_string())?;
        if generalized {
            vc.source.related.extend(correspondence.iter().cloned());
            vc.source.related.push(statement.source.clone());
        }
        vc.goal = VcFormulaRef::Generated(VcGeneratedFormulaId::new(generated.len()));
        vc.provenance.push(VcProvenance {
            phase: VcProvenancePhase::Generator,
            key: format!(
                "source-algorithm-postcondition-v{}:{}",
                if generalized { 2 } else { 1 },
                generation_schema.as_str()
            )
            .into(),
            core: None,
        });
        vc.anchor = anchor_for_seed(AnchorForSeedInput {
            schema_version: generation_schema,
            seed,
            kind: &vc.kind,
            owner: candidate.owner.clone(),
            label: candidate.label.clone(),
            source: &seed.source,
            goal: vc.goal,
            local_context: &vc.local_context,
        });
        generated.push(VcGeneratedFormula {
            id: VcGeneratedFormulaId::new(generated.len()),
            kind: VcGeneratedFormulaKind::AlgorithmPostcondition,
            shape: VcGeneratedFormulaShape::Equals { left, right },
            provenance: vc.provenance.clone(),
        });
    }
    VcSet::try_new(VcSetParts {
        schema_version: vc_schema.clone(),
        snapshot,
        source: core.source_id(),
        module,
        generated_formulas: generated,
        vcs,
        seed_accounting: raw.seed_accounting().to_vec(),
    })
    .map_err(|error| error.to_string())
    .and_then(verify)
}

/// Describes bounded unary input/guard/result associations without checking normal return.
#[expect(
    clippy::type_complexity,
    reason = "retain existing Core IDs rather than add a descriptor representation"
)]
pub fn generate_source_unary_child_call_descriptor(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        (CoreVarId, CoreTermId),
        (CoreFormulaId, CoreFormulaId),
        (CoreVarId, CoreVarId),
    ),
    String,
> {
    use mizar_core::core_ir::{CoreFormulaKind, CoreTermKind};

    let fresh = mizar_checker::type_checker::check_source_unary_child_call(source, symbols, typed)?;
    let (regenerated, original) = mizar_core::elaborator::lower_source_unary_child_call(&fresh)?;
    let invalid = || "algorithms.unary_child.invalid_request".to_owned();
    if regenerated != *core || original != *request {
        return Err(invalid());
    }
    let callee = core.algorithms().get(request.callee).ok_or_else(invalid)?;
    let caller = core.algorithms().get(request.caller).ok_or_else(invalid)?;
    // Existing unary obligation identities describe only contract-free pairs.
    if !caller.contracts.ensures.is_empty() {
        return Err(invalid());
    }
    let [formal] = callee.params.as_slice() else {
        return Err(invalid());
    };
    let [actual] = caller.params.as_slice() else {
        return Err(invalid());
    };
    let callee_result = callee.result.as_ref().ok_or_else(invalid)?;
    let caller_result = caller.result.as_ref().ok_or_else(invalid)?;
    if [formal.var, actual.var, callee_result.var, caller_result.var]
        .into_iter()
        .collect::<BTreeSet<_>>()
        .len()
        != 4
        || core
            .terms()
            .get(request.actual)
            .is_none_or(|term| term.kind != CoreTermKind::Var(actual.var))
    {
        return Err(invalid());
    }
    let formal_guard = formal.ty_guard.ok_or_else(invalid)?;
    let actual_guard = actual.ty_guard.ok_or_else(invalid)?;
    // Atomic object guards have no nested binder: formal -> actual cannot capture.
    for (guard, variable) in [(formal_guard, formal.var), (actual_guard, actual.var)] {
        let CoreFormulaKind::TypePred { subject, ty } =
            &core.formulas().get(guard).ok_or_else(invalid)?.kind
        else {
            return Err(invalid());
        };
        if ty.as_str() != "object"
            || core
                .terms()
                .get(*subject)
                .is_none_or(|term| term.kind != CoreTermKind::Var(variable))
        {
            return Err(invalid());
        }
    }
    Ok((
        (request.formal, request.actual),
        (formal_guard, actual_guard),
        (request.callee_result, request.caller_result),
    ))
}

/// Requests the authenticated caller postcondition without checking or adopting it.
pub fn generate_source_unary_child_call_caller_e2_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), String> {
    use crate::vc_ir::{
        QuantifierKind, VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind,
        VcGeneratedFormulaShape as Shape, VcProgramValue,
    };
    use mizar_core::core_ir::{CoreFormulaKind, CoreTermKind};

    let fresh = mizar_checker::type_checker::check_source_unary_child_call(source, symbols, typed)?;
    let (regenerated, original) = mizar_core::elaborator::lower_source_unary_child_call(&fresh)?;
    let invalid = || "algorithms.unary_child.invalid_caller_e2_request".to_owned();
    if regenerated != *core || original != *request {
        return Err(invalid());
    }
    let caller = core.algorithms().get(request.caller).ok_or_else(invalid)?;
    let [ensures] = caller.contracts.ensures.as_slice() else {
        return Err(invalid());
    };
    let CoreFormulaKind::Equals { left, right } =
        core.formulas().get(*ensures).ok_or_else(invalid)?.kind
    else {
        return Err(invalid());
    };
    let [actual] = caller.params.as_slice() else {
        return Err(invalid());
    };
    if core
        .terms()
        .get(left)
        .is_none_or(|term| term.kind != CoreTermKind::Var(request.caller_result))
        || core
            .terms()
            .get(right)
            .is_none_or(|term| term.kind != CoreTermKind::Var(actual.var))
    {
        return Err(invalid());
    }
    let guard = actual.ty_guard.ok_or_else(invalid)?;
    let maximum = core
        .algorithms()
        .iter()
        .flat_map(|(_, algorithm)| algorithm.params.iter().chain(algorithm.result.iter()))
        .map(|slot| slot.var.index())
        .chain(core.terms().iter().filter_map(|(_, term)| match term.kind {
            CoreTermKind::Var(var) => Some(var.index()),
            _ => None,
        }))
        .max()
        .ok_or_else(invalid)?;
    let result = VcProgramValue {
        var: CoreVarId::new(maximum.checked_add(1).ok_or_else(invalid)?),
        definition: None,
    };
    let input = VcProgramValue {
        var: actual.var,
        definition: None,
    };
    let context = LocalContext::try_new(
        vec![
            ContextEntry {
                id: ContextEntryId::new(0),
                sort_key: "unary-caller-e2-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact,
                formula: Some(VcFormulaRef::Core(guard)),
                provenance: Vec::new(),
            },
            ContextEntry {
                id: ContextEntryId::new(1),
                sort_key: "unary-caller-e2-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration {
                    var: result.var,
                    role: "result".into(),
                },
                formula: None,
                provenance: Vec::new(),
            },
        ],
        Vec::new(),
    )
    .map_err(|_| invalid())?;
    let flow = *mizar_core::control_flow::build_control_flow_ir(core)
        .flow_map
        .get(&request.caller)
        .ok_or_else(invalid)?;
    let reference = |index| VcFormulaRef::Generated(VcGeneratedFormulaId::new(index));
    let shapes = [
        Shape::AlgorithmReturns {
            algorithm: request.caller,
            flow,
            statement: request.statement,
            input,
            result,
        },
        Shape::ProgramEquals {
            left: result,
            right: input,
        },
        Shape::Implies {
            premise: reference(0),
            conclusion: reference(1),
        },
        Shape::Quantified {
            kind: QuantifierKind::Forall,
            binders: vec![ContextEntryId::new(1)],
            body: reference(2),
        },
    ];
    let mut next_id = 0;
    let rows = shapes.map(|shape| {
        let id = VcGeneratedFormulaId::new(next_id);
        next_id += 1;
        VcGeneratedFormula {
            id,
            kind: VcGeneratedFormulaKind::SplitGoal,
            shape,
            provenance: Vec::new(),
        }
    });
    Ok((context, rows))
}

/// Requests clause-bearing caller result typing without checking or adopting it.
pub fn generate_source_unary_child_call_caller_ensures_e1_typing_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), String> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let (context, mut rows) =
        generate_source_unary_child_call_caller_e2_request(source, typed, symbols, core, request)?;
    let Shape::AlgorithmReturns { result, .. } = rows[0].shape else {
        return Err("algorithms.unary_child.invalid_caller_e2_request".to_owned());
    };
    rows[1].shape = Shape::ProgramTypePredicate {
        subject: result,
        ty: "object".into(),
    };
    Ok((context, rows))
}

/// Checks fresh clause-bearing caller result typing and retains the exact request.
pub fn check_source_unary_child_call_caller_ensures_e1_typing_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), String> {
    check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema(
        source, typed, symbols, core, request,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Authenticates clause-bearing caller typing and reports its tuple and same-call schema.
/// This scalar grants no Proof policy eligibility or adoption.
pub fn check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<((LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), u16), String> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let descriptor = generate_source_unary_child_call_caller_ensures_e1_typing_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = descriptor.0.entries()[1].kind
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Shape::ProgramTypePredicate { subject, ty } = &descriptor.1[1].shape else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    let checker_schema = mizar_kernel::checker::check_unary_caller_return_typing_schema(
        core,
        request,
        callee_flow,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        binder,
        ((subject.var, subject.definition), ty.as_str()),
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checker_schema))
}

/// Requests clause-bearing caller normal return without checking or adopting it.
pub fn generate_source_unary_child_call_caller_ensures_e4_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 2]), String> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaId, VcGeneratedFormulaShape as Shape};

    let (context, [returns, _, _, mut existential]) =
        generate_source_unary_child_call_caller_e2_request(source, typed, symbols, core, request)?;
    let Shape::Quantified { kind, body, .. } = &mut existential.shape else {
        return Err("algorithms.unary_child.invalid_caller_e2_request".to_owned());
    };
    *kind = QuantifierKind::Exists;
    *body = VcFormulaRef::Generated(VcGeneratedFormulaId::new(0));
    existential.id = VcGeneratedFormulaId::new(1);
    Ok((context, [returns, existential]))
}

/// Requests clause-bearing caller single-valuedness without checking or adopting it.
pub fn generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 6]), String> {
    use crate::vc_ir::{
        QuantifierKind, VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind,
        VcGeneratedFormulaShape as Shape, VcProgramValue,
    };

    let (context, [returns, mut second]) =
        generate_source_unary_child_call_caller_ensures_e4_request(
            source, typed, symbols, core, request,
        )?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = returns.shape
    else {
        return Err(invalid());
    };
    let Shape::Quantified { mut binders, .. } = second.shape else {
        return Err(invalid());
    };
    let other = VcProgramValue {
        var: CoreVarId::new(result.var.index().checked_add(1).ok_or_else(invalid)?),
        definition: None,
    };
    let mut entries = context.entries().to_vec();
    let id = ContextEntryId::new(entries.len());
    entries.push(ContextEntry {
        id,
        sort_key: "unary-child-result-0002".into(),
        kind: ContextEntryKind::BinderDeclaration {
            var: other.var,
            role: "result".into(),
        },
        formula: None,
        provenance: Vec::new(),
    });
    let context =
        LocalContext::try_new(entries, context.policy_inputs().to_vec()).map_err(|_| invalid())?;
    binders.push(id);
    second.shape = Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result: other,
    };
    let reference = |index| VcFormulaRef::Generated(VcGeneratedFormulaId::new(index));
    let shapes = [
        Shape::And(vec![reference(0), reference(1)]),
        Shape::ProgramEquals {
            left: result,
            right: other,
        },
        Shape::Implies {
            premise: reference(2),
            conclusion: reference(3),
        },
        Shape::Quantified {
            kind: QuantifierKind::Forall,
            binders,
            body: reference(4),
        },
    ];
    let mut next_id = 2;
    let [and, equal, implication, universal] = shapes.map(|shape| {
        let id = VcGeneratedFormulaId::new(next_id);
        next_id += 1;
        VcGeneratedFormula {
            id,
            kind: VcGeneratedFormulaKind::SplitGoal,
            shape,
            provenance: Vec::new(),
        }
    });
    Ok((
        context,
        [returns, second, and, equal, implication, universal],
    ))
}

/// Checks freshly authenticated clause-bearing caller uniqueness and returns its unchanged request.
pub fn check_source_unary_child_call_caller_ensures_e1_single_valuedness_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 6]), String> {
    check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema(
        source, typed, symbols, core, request,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Authenticates clause-bearing caller uniqueness and reports its request and same-call schema.
/// This scalar grants no Proof policy eligibility or adoption.
pub fn check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<((LocalContext, [crate::vc_ir::VcGeneratedFormula; 6]), u16), String> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let descriptor = generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let [guard, first, second] = descriptor.0.entries() else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = guard.formula else {
        return Err(invalid());
    };
    let [
        ContextEntryKind::BinderDeclaration { var: first, .. },
        ContextEntryKind::BinderDeclaration { var: second, .. },
    ] = [&first.kind, &second.kind]
    else {
        return Err(invalid());
    };
    let [Some(left), Some(right)] = [&descriptor.1[0], &descriptor.1[1]].map(|row| {
        let Shape::AlgorithmReturns {
            algorithm,
            flow,
            statement,
            input,
            result,
        } = row.shape
        else {
            return None;
        };
        Some((
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ))
    }) else {
        return Err(invalid());
    };
    let Shape::ProgramEquals {
        left: lhs,
        right: rhs,
    } = descriptor.1[3].shape
    else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    let checker_schema = mizar_kernel::checker::check_unary_caller_return_single_valuedness_schema(
        core,
        request,
        callee_flow,
        [left, right],
        [*first, *second],
        [(lhs.var, lhs.definition), (rhs.var, rhs.definition)],
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checker_schema))
}

/// Requests clause-bearing caller object inhabitation without checking a witness.
pub fn generate_source_unary_child_call_caller_ensures_e1_inhabitation_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        LocalContext,
        [crate::vc_ir::VcGeneratedFormula; 2],
        CoreTermId,
    ),
    String,
> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let (context, mut rows) = generate_source_unary_child_call_caller_ensures_e4_request(
        source, typed, symbols, core, request,
    )?;
    let Shape::AlgorithmReturns { result, .. } = rows[0].shape else {
        return Err("algorithms.unary_child.invalid_caller_e2_request".to_owned());
    };
    rows[0].shape = Shape::ProgramTypePredicate {
        subject: result,
        ty: "object".into(),
    };
    Ok((context, rows, request.actual))
}

/// Checks freshly authenticated clause-bearing caller object inhabitation and retains its exact request.
#[expect(
    clippy::type_complexity,
    reason = "return the existing request and opaque Kernel result"
)]
pub fn check_source_unary_child_call_caller_ensures_e1_inhabitation_result<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        (
            LocalContext,
            [crate::vc_ir::VcGeneratedFormula; 2],
            CoreTermId,
        ),
        mizar_kernel::checker::ObjectInhabitationCheck<'core>,
    ),
    String,
> {
    let descriptor = generate_source_unary_child_call_caller_ensures_e1_inhabitation_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_existential_request".to_owned();
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = descriptor.0.entries()[1].kind
    else {
        return Err(invalid());
    };
    let crate::vc_ir::VcGeneratedFormulaShape::ProgramTypePredicate { subject, ty } =
        &descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let checked = mizar_kernel::checker::check_object_inhabitation_result(
        core,
        (binder, subject.var, ty.as_str()),
        descriptor.2,
        guard,
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checked))
}

/// Authenticates caller ensures E4 before checking child and caller return in the same Core.
pub fn check_source_unary_child_call_caller_ensures_e4_result<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        (LocalContext, [crate::vc_ir::VcGeneratedFormula; 2]),
        mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
    ),
    String,
> {
    let descriptor = generate_source_unary_child_call_caller_ensures_e4_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let crate::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    let callee = core.algorithms().get(request.callee).ok_or_else(invalid)?;
    let [callee_return] = callee.statements.as_slice() else {
        return Err(invalid());
    };
    let child = mizar_kernel::checker::check_unary_child_returns_existential_result(
        core,
        request,
        (
            request.callee,
            callee_flow,
            *callee_return,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        result.var,
        request.actual,
        &[guard],
    )
    .ok_or_else(invalid)?;
    let checked = mizar_kernel::checker::check_unary_caller_returns_existential_result(
        core,
        request,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        &child,
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checked))
}

/// Checks the freshly authenticated caller postcondition and returns its unchanged request.
pub fn check_source_unary_child_call_caller_e2_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), String> {
    check_source_unary_child_call_caller_e2_request_with_schema(
        source, typed, symbols, core, request,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Authenticates caller postcondition and reports the unchanged request and same-call schema.
/// This scalar grants no Proof authority or adoption.
pub fn check_source_unary_child_call_caller_e2_request_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<((LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), u16), String> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let descriptor =
        generate_source_unary_child_call_caller_e2_request(source, typed, symbols, core, request)?;
    let invalid = || "algorithms.unary_child.invalid_caller_e2_request".to_owned();
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = descriptor.0.entries()[1].kind
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Shape::ProgramEquals { left, right } = descriptor.1[1].shape else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    let checker_schema = mizar_kernel::checker::check_unary_caller_return_postcondition_schema(
        core,
        request,
        callee_flow,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        binder,
        [(left.var, left.definition), (right.var, right.definition)],
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checker_schema))
}

/// Emits only a local caller-input child existential after whole-request authentication.
pub fn generate_source_unary_child_call_existential_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        LocalContext,
        [crate::vc_ir::VcGeneratedFormula; 2],
        CoreTermId,
    ),
    String,
> {
    use crate::vc_ir::{
        QuantifierKind, VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind,
        VcGeneratedFormulaShape as Shape, VcProgramValue,
    };
    use mizar_core::core_ir::CoreTermKind;

    let (_, (_, guard), _) =
        generate_source_unary_child_call_descriptor(source, typed, symbols, core, request)?;
    let invalid = || "algorithms.unary_child.invalid_existential_request".to_owned();
    let callee = core.algorithms().get(request.callee).ok_or_else(invalid)?;
    let [statement] = callee.statements.as_slice() else {
        return Err(invalid());
    };
    let CoreTermKind::Var(actual) = core.terms().get(request.actual).ok_or_else(invalid)?.kind
    else {
        return Err(invalid());
    };
    // The authenticated producer has only parameter/result binders and Var terms.
    let maximum = core
        .algorithms()
        .iter()
        .flat_map(|(_, algorithm)| algorithm.params.iter().chain(algorithm.result.iter()))
        .map(|slot| slot.var.index())
        .chain(core.terms().iter().filter_map(|(_, term)| match term.kind {
            CoreTermKind::Var(var) => Some(var.index()),
            _ => None,
        }))
        .max()
        .ok_or_else(invalid)?;
    let binder = CoreVarId::new(maximum.checked_add(1).ok_or_else(invalid)?);
    let context = LocalContext::try_new(
        vec![
            ContextEntry {
                id: ContextEntryId::new(0),
                sort_key: "unary-child-guard-0000".into(),
                kind: ContextEntryKind::CheckerFact,
                formula: Some(VcFormulaRef::Core(guard)),
                provenance: Vec::new(),
            },
            ContextEntry {
                id: ContextEntryId::new(1),
                sort_key: "unary-child-result-0001".into(),
                kind: ContextEntryKind::BinderDeclaration {
                    var: binder,
                    role: "result".into(),
                },
                formula: None,
                provenance: Vec::new(),
            },
        ],
        Vec::new(),
    )
    .map_err(|_| invalid())?;
    let flow = *mizar_core::control_flow::build_control_flow_ir(core)
        .flow_map
        .get(&request.callee)
        .ok_or_else(invalid)?;
    let shapes = [
        Shape::AlgorithmReturns {
            algorithm: request.callee,
            flow,
            statement: *statement,
            input: VcProgramValue {
                var: actual,
                definition: None,
            },
            result: VcProgramValue {
                var: binder,
                definition: None,
            },
        },
        Shape::Quantified {
            kind: QuantifierKind::Exists,
            binders: vec![ContextEntryId::new(1)],
            body: VcFormulaRef::Generated(VcGeneratedFormulaId::new(0)),
        },
    ];
    let mut next_id = 0;
    let rows = shapes.map(|shape| {
        let id = VcGeneratedFormulaId::new(next_id);
        next_id += 1;
        VcGeneratedFormula {
            id,
            kind: VcGeneratedFormulaKind::SplitGoal,
            shape,
            provenance: Vec::new(),
        }
    });
    Ok((context, rows, request.actual))
}

/// Requests caller object inhabitation on all typed inputs without checking a witness.
pub fn generate_source_unary_child_call_caller_e1_inhabitation_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        LocalContext,
        [crate::vc_ir::VcGeneratedFormula; 2],
        CoreTermId,
    ),
    String,
> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let (context, mut rows, witness) = generate_source_unary_child_call_existential_request(
        source, typed, symbols, core, request,
    )?;
    let Shape::AlgorithmReturns { result, .. } = rows[0].shape else {
        return Err("algorithms.unary_child.invalid_existential_request".to_owned());
    };
    rows[0].shape = Shape::ProgramTypePredicate {
        subject: result,
        ty: "object".into(),
    };
    Ok((context, rows, witness))
}

/// Checks freshly authenticated caller object inhabitation and retains its exact request.
#[expect(
    clippy::type_complexity,
    reason = "return the existing request and opaque Kernel result"
)]
pub fn check_source_unary_child_call_caller_e1_inhabitation_result<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        (
            LocalContext,
            [crate::vc_ir::VcGeneratedFormula; 2],
            CoreTermId,
        ),
        mizar_kernel::checker::ObjectInhabitationCheck<'core>,
    ),
    String,
> {
    let descriptor = generate_source_unary_child_call_caller_e1_inhabitation_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_existential_request".to_owned();
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = descriptor.0.entries()[1].kind
    else {
        return Err(invalid());
    };
    let crate::vc_ir::VcGeneratedFormulaShape::ProgramTypePredicate { subject, ty } =
        &descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let checked = mizar_kernel::checker::check_object_inhabitation_result(
        core,
        (binder, subject.var, ty.as_str()),
        descriptor.2,
        guard,
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checked))
}

/// Emits an authenticated caller E4 target without a witness or checked composition.
pub fn generate_source_unary_child_call_caller_e4_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 2]), String> {
    let (context, mut rows, _) = generate_source_unary_child_call_existential_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_existential_request".to_owned();
    let flow = *mizar_core::control_flow::build_control_flow_ir(core)
        .flow_map
        .get(&request.caller)
        .ok_or_else(invalid)?;
    let crate::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns {
        algorithm,
        flow: target_flow,
        statement,
        ..
    } = &mut rows[0].shape
    else {
        return Err(invalid());
    };
    *algorithm = request.caller;
    *target_flow = flow;
    *statement = request.statement;
    Ok((context, rows))
}

/// Requests caller result typing under the original typed-input guard without checking it.
pub fn generate_source_unary_child_call_caller_e1_typing_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), String> {
    use crate::vc_ir::{
        VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind,
        VcGeneratedFormulaShape as Shape,
    };

    let (context, [returns, mut object]) =
        generate_source_unary_child_call_caller_e4_request(source, typed, symbols, core, request)?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let Shape::AlgorithmReturns { result, .. } = returns.shape else {
        return Err(invalid());
    };
    let Shape::Quantified { binders, .. } = object.shape else {
        return Err(invalid());
    };
    object.shape = Shape::ProgramTypePredicate {
        subject: result,
        ty: "object".into(),
    };
    let implication = VcGeneratedFormula {
        id: VcGeneratedFormulaId::new(2),
        kind: VcGeneratedFormulaKind::SplitGoal,
        shape: Shape::Implies {
            premise: VcFormulaRef::Generated(returns.id),
            conclusion: VcFormulaRef::Generated(object.id),
        },
        provenance: Vec::new(),
    };
    let universal = VcGeneratedFormula {
        id: VcGeneratedFormulaId::new(3),
        kind: VcGeneratedFormulaKind::SplitGoal,
        shape: Shape::Quantified {
            kind: crate::vc_ir::QuantifierKind::Forall,
            binders,
            body: VcFormulaRef::Generated(implication.id),
        },
        provenance: Vec::new(),
    };
    Ok((context, [returns, object, implication, universal]))
}

/// Requests caller single-valuedness under the original typed-input guard without checking it.
pub fn generate_source_unary_child_call_caller_e1_single_valuedness_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 6]), String> {
    use crate::vc_ir::{
        QuantifierKind, VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind,
        VcGeneratedFormulaShape as Shape, VcProgramValue,
    };

    let (context, [returns, mut second]) =
        generate_source_unary_child_call_caller_e4_request(source, typed, symbols, core, request)?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = returns.shape
    else {
        return Err(invalid());
    };
    let Shape::Quantified { mut binders, .. } = second.shape else {
        return Err(invalid());
    };
    let other = VcProgramValue {
        var: CoreVarId::new(result.var.index().checked_add(1).ok_or_else(invalid)?),
        definition: None,
    };
    let mut entries = context.entries().to_vec();
    let id = ContextEntryId::new(entries.len());
    entries.push(ContextEntry {
        id,
        sort_key: "unary-child-result-0002".into(),
        kind: ContextEntryKind::BinderDeclaration {
            var: other.var,
            role: "result".into(),
        },
        formula: None,
        provenance: Vec::new(),
    });
    let context =
        LocalContext::try_new(entries, context.policy_inputs().to_vec()).map_err(|_| invalid())?;
    binders.push(id);
    second.shape = Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result: other,
    };
    let reference = |index| VcFormulaRef::Generated(VcGeneratedFormulaId::new(index));
    let shapes = [
        Shape::And(vec![reference(0), reference(1)]),
        Shape::ProgramEquals {
            left: result,
            right: other,
        },
        Shape::Implies {
            premise: reference(2),
            conclusion: reference(3),
        },
        Shape::Quantified {
            kind: QuantifierKind::Forall,
            binders,
            body: reference(4),
        },
    ];
    let mut next_id = 2;
    let [and, equal, implication, universal] = shapes.map(|shape| {
        let id = VcGeneratedFormulaId::new(next_id);
        next_id += 1;
        VcGeneratedFormula {
            id,
            kind: VcGeneratedFormulaKind::SplitGoal,
            shape,
            provenance: Vec::new(),
        }
    });
    Ok((
        context,
        [returns, second, and, equal, implication, universal],
    ))
}

/// Checks freshly authenticated caller single-valuedness and returns its unchanged request.
pub fn check_source_unary_child_call_caller_e1_single_valuedness_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 6]), String> {
    check_source_unary_child_call_caller_e1_single_valuedness_request_with_schema(
        source, typed, symbols, core, request,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Authenticates caller single-valuedness and reports its request and same-call schema.
/// This scalar grants no Proof policy eligibility or adoption.
pub fn check_source_unary_child_call_caller_e1_single_valuedness_request_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<((LocalContext, [crate::vc_ir::VcGeneratedFormula; 6]), u16), String> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let descriptor = generate_source_unary_child_call_caller_e1_single_valuedness_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let [guard, first, second] = descriptor.0.entries() else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = guard.formula else {
        return Err(invalid());
    };
    let [
        ContextEntryKind::BinderDeclaration { var: first, .. },
        ContextEntryKind::BinderDeclaration { var: second, .. },
    ] = [&first.kind, &second.kind]
    else {
        return Err(invalid());
    };
    let [Some(left), Some(right)] = [&descriptor.1[0], &descriptor.1[1]].map(|row| {
        let Shape::AlgorithmReturns {
            algorithm,
            flow,
            statement,
            input,
            result,
        } = row.shape
        else {
            return None;
        };
        Some((
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ))
    }) else {
        return Err(invalid());
    };
    let Shape::ProgramEquals {
        left: lhs,
        right: rhs,
    } = descriptor.1[3].shape
    else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    let checker_schema = mizar_kernel::checker::check_unary_caller_return_single_valuedness_schema(
        core,
        request,
        callee_flow,
        [left, right],
        [*first, *second],
        [(lhs.var, lhs.definition), (rhs.var, rhs.definition)],
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checker_schema))
}

/// Checks freshly authenticated caller result typing and returns its unchanged request.
pub fn check_source_unary_child_call_caller_e1_typing_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<(LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), String> {
    check_source_unary_child_call_caller_e1_typing_request_with_schema(
        source, typed, symbols, core, request,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Authenticates caller typing and reports the unchanged request and same-call schema.
/// This scalar grants no Proof policy eligibility or adoption.
pub fn check_source_unary_child_call_caller_e1_typing_request_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<((LocalContext, [crate::vc_ir::VcGeneratedFormula; 4]), u16), String> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let descriptor = generate_source_unary_child_call_caller_e1_typing_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = descriptor.0.entries()[1].kind
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Shape::ProgramTypePredicate { subject, ty } = &descriptor.1[1].shape else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    let checker_schema = mizar_kernel::checker::check_unary_caller_return_typing_schema(
        core,
        request,
        callee_flow,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        binder,
        ((subject.var, subject.definition), ty.as_str()),
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checker_schema))
}

/// Checks the freshly authenticated child existential and retains its exact request.
#[expect(
    clippy::type_complexity,
    reason = "return the existing request and opaque Kernel result"
)]
pub fn check_source_unary_child_call_existential_result<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
) -> Result<
    (
        (
            LocalContext,
            [crate::vc_ir::VcGeneratedFormula; 2],
            CoreTermId,
        ),
        mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
    ),
    String,
> {
    let descriptor = generate_source_unary_child_call_existential_request(
        source, typed, symbols, core, request,
    )?;
    let invalid = || "algorithms.unary_child.invalid_existential_request".to_owned();
    let crate::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let checked = mizar_kernel::checker::check_unary_child_returns_existential_result(
        core,
        request,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        result.var,
        descriptor.2,
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checked))
}

/// Authenticates the caller target before composing explicit same-Core child evidence.
pub fn check_source_unary_child_call_caller_e4_result<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    child: &mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
) -> Result<
    (
        (LocalContext, [crate::vc_ir::VcGeneratedFormula; 2]),
        mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
    ),
    String,
> {
    let descriptor =
        generate_source_unary_child_call_caller_e4_request(source, typed, symbols, core, request)?;
    let invalid = || "algorithms.unary_child.invalid_caller_e4_request".to_owned();
    let crate::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = descriptor.1[0].shape
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = descriptor.0.entries()[0].formula else {
        return Err(invalid());
    };
    let checked = mizar_kernel::checker::check_unary_caller_returns_existential_result(
        core,
        request,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        child,
        &[guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checked))
}

/// Emits Open E1/E4 requests for the authenticated terminating sole-parameter return profile.
pub fn generate_source_algorithm_direct_return_requests(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
) -> Result<VcSet, String> {
    use crate::vc_ir::{
        ExpandedVcRef, ExpansionSchemaVersion, QuantifierKind, VcGeneratedFormula,
        VcGeneratedFormulaId, VcGeneratedFormulaKind, VcGeneratedFormulaShape as Shape,
        VcProgramValue,
    };
    use mizar_core::core_ir::{CoreAlgorithmStmtKind, CoreFormulaKind, CoreTermKind, CoreVarId};
    let invalid = || "algorithms.direct_return.unsupported_source".to_owned();
    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    if fresh.algorithm() != check.algorithm()
        || !fresh.declared_terminating()
        || mizar_core::elaborator::lower_source_algorithms(&fresh)? != *core
    {
        return Err(invalid());
    }
    // Reuse complete Core, CFG and handoff validation without changing the old producer.
    let original =
        generate_source_algorithm_postconditions(core, snapshot, generation_schema, vc_schema)?;
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let [parameter] = algorithm.params.as_slice() else {
        return Err(invalid());
    };
    let result = algorithm.result.as_ref().ok_or_else(invalid)?;
    let [statement_id] = algorithm.statements.as_slice() else {
        return Err(invalid());
    };
    let statement = core
        .algorithm_statements()
        .get(*statement_id)
        .ok_or_else(invalid)?;
    let CoreAlgorithmStmtKind::Return(Some(returned)) = statement.kind else {
        return Err(invalid());
    };
    let [postcondition] = original.vcs() else {
        return Err(invalid());
    };
    if algorithm.contracts.ensures.len() != 1
        || core
            .terms()
            .get(returned)
            .is_none_or(|term| term.kind != CoreTermKind::Var(parameter.var))
        || original.generated_formulas().len() != 1
    {
        return Err(invalid());
    }
    let CoreFormulaKind::Equals { left, right } = core
        .formulas()
        .get(algorithm.contracts.ensures[0])
        .ok_or_else(invalid)?
        .kind
    else {
        return Err(invalid());
    };
    let operands = [left, right].map(|id| match core.terms().get(id)?.kind {
        CoreTermKind::Var(var) => Some(var),
        _ => None,
    });
    if operands != [Some(parameter.var), Some(result.var)]
        && operands != [Some(result.var), Some(parameter.var)]
    {
        return Err(invalid());
    }
    let flow_output = mizar_core::control_flow::build_control_flow_ir(core);
    let handoff = mizar_core::control_flow::build_obligation_seed_handoff(core, &flow_output);
    let seed = &handoff
        .entries
        .get(postcondition.seed.handoff)
        .ok_or_else(invalid)?
        .seed;
    let flow = *flow_output
        .flow_map
        .get(&algorithm_id)
        .ok_or_else(invalid)?;
    // All variables in this authenticated profile are binder or term variables.
    let maximum = core
        .terms()
        .iter()
        .filter_map(|(_, term)| match term.kind {
            CoreTermKind::Var(var) => Some(var.index()),
            _ => None,
        })
        .chain([parameter.var.index(), result.var.index()])
        .max()
        .ok_or_else(invalid)?;
    let first = maximum.checked_add(1).ok_or_else(invalid)?;
    let second = first.checked_add(1).ok_or_else(invalid)?;
    let value = |index| VcProgramValue {
        var: CoreVarId::new(index),
        definition: None,
    };
    let input = value(parameter.var.index());
    let r = value(first);
    let s = value(second);
    let provenance = vec![VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: format!(
            "source-algorithm-direct-return-v1:{}",
            generation_schema.as_str()
        )
        .into(),
        core: None,
    }];
    let mut generated = original.generated_formulas().to_vec();
    let mut emit = |shape| {
        let id = VcGeneratedFormulaId::new(generated.len());
        generated.push(VcGeneratedFormula {
            id,
            kind: VcGeneratedFormulaKind::SplitGoal,
            shape,
            provenance: provenance.clone(),
        });
        VcFormulaRef::Generated(id)
    };
    let returns_r = emit(Shape::AlgorithmReturns {
        algorithm: algorithm_id,
        flow,
        statement: *statement_id,
        input,
        result: r,
    });
    let returns_s = emit(Shape::AlgorithmReturns {
        algorithm: algorithm_id,
        flow,
        statement: *statement_id,
        input,
        result: s,
    });
    let object_r = emit(Shape::ProgramTypePredicate {
        subject: r,
        ty: "object".into(),
    });
    let typed_return = emit(Shape::Implies {
        premise: returns_r,
        conclusion: object_r,
    });
    let two_returns = emit(Shape::And(vec![returns_r, returns_s]));
    let equal = emit(Shape::ProgramEquals { left: r, right: s });
    let unique_return = emit(Shape::Implies {
        premise: two_returns,
        conclusion: equal,
    });
    let mut vcs = original.vcs().to_vec();
    for (kind, quantifier, body, variables) in [
        (
            VcKind::AlgorithmE1Typing,
            QuantifierKind::Forall,
            typed_return,
            vec![r],
        ),
        (
            VcKind::AlgorithmE1SingleValuedness,
            QuantifierKind::Forall,
            unique_return,
            vec![r, s],
        ),
        (
            VcKind::AlgorithmE1ResultInhabitation,
            QuantifierKind::Exists,
            object_r,
            vec![r],
        ),
        (
            VcKind::AlgorithmE4NormalReturn,
            QuantifierKind::Exists,
            returns_r,
            vec![r],
        ),
    ] {
        let mut entries = postcondition.local_context.entries().to_vec();
        let mut binders = Vec::new();
        for value in variables {
            let id = ContextEntryId::new(entries.len());
            binders.push(id);
            entries.push(ContextEntry {
                id,
                sort_key: format!("direct-return-result-{:08}", id.index()).into(),
                kind: ContextEntryKind::BinderDeclaration {
                    var: value.var,
                    role: "result".into(),
                },
                formula: None,
                provenance: provenance.clone(),
            });
        }
        let mut vc = postcondition.clone();
        vc.id = VcId::new(vcs.len());
        vc.kind = kind;
        vc.goal = emit(Shape::Quantified {
            kind: quantifier,
            binders,
            body,
        });
        vc.local_context = LocalContext::try_new(
            entries,
            postcondition.local_context.policy_inputs().to_vec(),
        )
        .map_err(|error| error.to_string())?;
        vc.provenance.extend(provenance.clone());
        vc.source.related.extend([
            algorithm.source.clone(),
            parameter.source.clone(),
            result.source.clone(),
            statement.source.clone(),
            core.formulas()
                .get(parameter.ty_guard.ok_or_else(invalid)?)
                .ok_or_else(invalid)?
                .source
                .clone(),
            core.formulas()
                .get(result.ty_guard.ok_or_else(invalid)?)
                .ok_or_else(invalid)?
                .source
                .clone(),
        ]);
        vc.anchor = anchor_for_seed(AnchorForSeedInput {
            schema_version: generation_schema,
            seed,
            kind: &vc.kind,
            owner: AnchorOwner::Algorithm(algorithm_id),
            label: postcondition.anchor.label.clone(),
            source: &seed.source,
            goal: vc.goal,
            local_context: &vc.local_context,
        });
        vcs.push(vc);
    }
    let mut seed_accounting = original.seed_accounting().to_vec();
    seed_accounting
        .iter_mut()
        .find(|row| row.handoff == postcondition.seed.handoff)
        .ok_or_else(invalid)?
        .mapping = SeedVcMapping::Expanded {
        vcs: vcs
            .iter()
            .enumerate()
            .map(|(expansion_index, vc)| ExpandedVcRef {
                expansion_index,
                vc: vc.id,
            })
            .collect(),
        expansion_schema: ExpansionSchemaVersion::new("source-algorithm-direct-return-v1"),
    };
    VcSet::try_new(VcSetParts {
        schema_version: vc_schema.clone(),
        snapshot,
        source: core.source_id(),
        module: original.module().clone(),
        generated_formulas: generated,
        vcs,
        seed_accounting,
    })
    .map_err(|error| error.to_string())
}

/// Decomposes the original Open E1 typing request without checking or replacing its formulas.
/// Returns the whole graph, result binder, antecedent, conclusion, input guard and raw slice.
#[expect(
    clippy::too_many_arguments,
    reason = "retain the authentic source producer inputs and existing untrusted descriptor types"
)]
pub fn generate_source_algorithm_e1_typing_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        ContextEntryId,
        VcFormulaRef,
        VcFormulaRef,
        VcFormulaRef,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaShape as Shape, VcProgramValue};

    let vcs = generate_source_algorithm_direct_return_requests(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e1_typing_request".to_owned();
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    if parent.kind != VcKind::AlgorithmE1Typing || parent.status != VcStatus::Open {
        return Err(invalid());
    }
    let VcFormulaRef::Generated(goal) = parent.goal else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind: QuantifierKind::Forall,
        binders,
        body: VcFormulaRef::Generated(body),
    } = &vcs.generated_formula(goal).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let [typed, binder] = parent.local_context.entries() else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var, role } = &binder.kind else {
        return Err(invalid());
    };
    let Shape::Implies {
        premise: VcFormulaRef::Generated(antecedent),
        conclusion: VcFormulaRef::Generated(conclusion),
    } = &vcs.generated_formula(*body).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let parameter = &algorithm.params[0];
    let guard = VcFormulaRef::Core(parameter.ty_guard.ok_or_else(invalid)?);
    let candidate = VcProgramValue {
        var: *var,
        definition: None,
    };
    // The source producer authenticates the whole Core and sole-return CFG before selection.
    let flow = mizar_core::control_flow::build_control_flow_ir(core)
        .flow_map
        .get(&algorithm_id)
        .copied()
        .ok_or_else(invalid)?;
    if typed.kind != ContextEntryKind::CheckerFact
        || typed.formula != Some(guard)
        || parent.premises.as_slice() != [PremiseRef::LocalContext(typed.id)]
        || binder.formula.is_some()
        || role.as_str() != "result"
        || binders.as_slice() != [binder.id]
        || *var == parameter.var
        || vcs
            .generated_formula(*antecedent)
            .ok_or_else(invalid)?
            .shape
            != (Shape::AlgorithmReturns {
                algorithm: algorithm_id,
                flow,
                statement: algorithm.statements[0],
                input: VcProgramValue {
                    var: parameter.var,
                    definition: None,
                },
                result: candidate,
            })
        || vcs
            .generated_formula(*conclusion)
            .ok_or_else(invalid)?
            .shape
            != (Shape::ProgramTypePredicate {
                subject: candidate,
                ty: "object".into(),
            })
    {
        return Err(invalid());
    }
    let binder = binder.id;
    let antecedent = VcFormulaRef::Generated(*antecedent);
    let conclusion = VcFormulaRef::Generated(*conclusion);
    let slices =
        crate::dependency_slice::try_compute_source_algorithm_direct_return_dependency_slices(
            source,
            check,
            symbols,
            core,
            &vcs,
            generation_schema,
        )?;
    let slice = slices.slice_for(vc_id).cloned().ok_or_else(invalid)?;
    Ok((vcs, binder, antecedent, conclusion, guard, slice))
}

/// Decomposes the original Open E1 single-valuedness request without checking it.
/// Returns the whole graph, ordered binders, returns atoms, equality, guard and raw slice.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retain the authentic source producer inputs and existing untrusted descriptor types"
)]
pub fn generate_source_algorithm_e1_single_valuedness_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        [ContextEntryId; 2],
        [VcFormulaRef; 2],
        VcFormulaRef,
        VcFormulaRef,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaShape as Shape, VcProgramValue};

    let vcs = generate_source_algorithm_direct_return_requests(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e1_single_valuedness_request".to_owned();
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    if parent.kind != VcKind::AlgorithmE1SingleValuedness || parent.status != VcStatus::Open {
        return Err(invalid());
    }
    let VcFormulaRef::Generated(goal) = parent.goal else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind: QuantifierKind::Forall,
        binders,
        body: VcFormulaRef::Generated(body),
    } = &vcs.generated_formula(goal).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let [typed, first, second] = parent.local_context.entries() else {
        return Err(invalid());
    };
    let [Some(left), Some(right)] = [first, second].map(|binder| match &binder.kind {
        ContextEntryKind::BinderDeclaration { var, role }
            if role.as_str() == "result" && binder.formula.is_none() =>
        {
            Some(VcProgramValue {
                var: *var,
                definition: None,
            })
        }
        _ => None,
    }) else {
        return Err(invalid());
    };
    let Shape::Implies {
        premise: VcFormulaRef::Generated(antecedent),
        conclusion: VcFormulaRef::Generated(conclusion),
    } = &vcs.generated_formula(*body).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let Shape::And(returns) = &vcs
        .generated_formula(*antecedent)
        .ok_or_else(invalid)?
        .shape
    else {
        return Err(invalid());
    };
    let [
        VcFormulaRef::Generated(returns_left),
        VcFormulaRef::Generated(returns_right),
    ] = returns.as_slice()
    else {
        return Err(invalid());
    };
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let parameter = &algorithm.params[0];
    let guard = VcFormulaRef::Core(parameter.ty_guard.ok_or_else(invalid)?);
    // The unchanged producer authenticates the complete Core and sole-return CFG first.
    let flow = mizar_core::control_flow::build_control_flow_ir(core)
        .flow_map
        .get(&algorithm_id)
        .copied()
        .ok_or_else(invalid)?;
    if typed.kind != ContextEntryKind::CheckerFact
        || typed.formula != Some(guard)
        || parent.premises.as_slice() != [PremiseRef::LocalContext(typed.id)]
        || binders.as_slice() != [first.id, second.id]
        || left.var == right.var
        || [left.var, right.var].contains(&parameter.var)
        || vcs
            .generated_formula(*conclusion)
            .ok_or_else(invalid)?
            .shape
            != (Shape::ProgramEquals { left, right })
    {
        return Err(invalid());
    }
    for (reference, result) in [(*returns_left, left), (*returns_right, right)] {
        if vcs.generated_formula(reference).ok_or_else(invalid)?.shape
            != (Shape::AlgorithmReturns {
                algorithm: algorithm_id,
                flow,
                statement: algorithm.statements[0],
                input: VcProgramValue {
                    var: parameter.var,
                    definition: None,
                },
                result,
            })
        {
            return Err(invalid());
        }
    }
    let binders = [first.id, second.id];
    let returns = [
        VcFormulaRef::Generated(*returns_left),
        VcFormulaRef::Generated(*returns_right),
    ];
    let conclusion = VcFormulaRef::Generated(*conclusion);
    let slices =
        crate::dependency_slice::try_compute_source_algorithm_direct_return_dependency_slices(
            source,
            check,
            symbols,
            core,
            &vcs,
            generation_schema,
        )?;
    let slice = slices.slice_for(vc_id).cloned().ok_or_else(invalid)?;
    Ok((vcs, binders, returns, conclusion, guard, slice))
}

/// Checks the freshly authenticated original E1 typing request through Kernel.
/// Returns its complete unchanged descriptor without evidence or Proof adoption.
#[expect(
    clippy::too_many_arguments,
    reason = "retain the authentic source producer inputs and existing descriptor types"
)]
pub fn check_source_algorithm_e1_typing_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        ContextEntryId,
        VcFormulaRef,
        VcFormulaRef,
        VcFormulaRef,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    check_source_algorithm_e1_typing_request_with_schema(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Authenticates and checks the original typing request before reporting its schema.
/// Returns the unchanged descriptor with the Kernel-owned version, without adoption.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retain the authentic source producer inputs and existing descriptor types"
)]
pub fn check_source_algorithm_e1_typing_request_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        (
            VcSet,
            ContextEntryId,
            VcFormulaRef,
            VcFormulaRef,
            VcFormulaRef,
            crate::dependency_slice::DependencySlice,
        ),
        u16,
    ),
    String,
> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let descriptor = generate_source_algorithm_e1_typing_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e1_typing_check".to_owned();
    let (vcs, binder, antecedent, conclusion, guard, _) = &descriptor;
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    let Some(ContextEntryKind::BinderDeclaration { var, .. }) = parent
        .local_context
        .entries()
        .get(binder.index())
        .map(|entry| &entry.kind)
    else {
        return Err(invalid());
    };
    let (
        VcFormulaRef::Generated(antecedent),
        VcFormulaRef::Generated(conclusion),
        VcFormulaRef::Core(guard),
    ) = (antecedent, conclusion, guard)
    else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = &vcs
        .generated_formula(*antecedent)
        .ok_or_else(invalid)?
        .shape
    else {
        return Err(invalid());
    };
    let Shape::ProgramTypePredicate { subject, ty } = &vcs
        .generated_formula(*conclusion)
        .ok_or_else(invalid)?
        .shape
    else {
        return Err(invalid());
    };
    let checker_schema = mizar_kernel::checker::check_algorithm_return_typing_schema(
        core,
        (
            *algorithm,
            *flow,
            *statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        *var,
        ((subject.var, subject.definition), ty.as_str()),
        &[*guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checker_schema))
}

/// Checks the freshly authenticated original E1 single-valuedness projections.
/// Returns the whole unchanged descriptor without evidence or Proof adoption.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retain authenticated producer inputs and existing descriptor types"
)]
pub fn check_source_algorithm_e1_single_valuedness_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        [ContextEntryId; 2],
        [VcFormulaRef; 2],
        VcFormulaRef,
        VcFormulaRef,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    check_source_algorithm_e1_single_valuedness_request_with_schema(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Authenticates and checks the original single-valuedness request before reporting its schema.
/// Returns the unchanged descriptor with the Kernel-owned version, without adoption.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retain authenticated producer inputs and existing descriptor types"
)]
pub fn check_source_algorithm_e1_single_valuedness_request_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        (
            VcSet,
            [ContextEntryId; 2],
            [VcFormulaRef; 2],
            VcFormulaRef,
            VcFormulaRef,
            crate::dependency_slice::DependencySlice,
        ),
        u16,
    ),
    String,
> {
    use crate::vc_ir::VcGeneratedFormulaShape as Shape;

    let descriptor = generate_source_algorithm_e1_single_valuedness_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e1_single_valuedness_check".to_owned();
    let (vcs, binders, returns, conclusion, guard, _) = &descriptor;
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    let [Some(left), Some(right)] =
        binders.map(
            |id| match &parent.local_context.entries().get(id.index())?.kind {
                ContextEntryKind::BinderDeclaration { var, .. } => Some(*var),
                _ => None,
            },
        )
    else {
        return Err(invalid());
    };
    let [Some(first), Some(second)] = returns.map(|reference| {
        let VcFormulaRef::Generated(id) = reference else {
            return None;
        };
        match &vcs.generated_formula(id)?.shape {
            Shape::AlgorithmReturns {
                algorithm,
                flow,
                statement,
                input,
                result,
            } => Some((
                *algorithm,
                *flow,
                *statement,
                (input.var, input.definition),
                (result.var, result.definition),
            )),
            _ => None,
        }
    }) else {
        return Err(invalid());
    };
    let (VcFormulaRef::Generated(conclusion), VcFormulaRef::Core(guard)) = (conclusion, guard)
    else {
        return Err(invalid());
    };
    let Shape::ProgramEquals {
        left: equality_left,
        right: equality_right,
    } = &vcs
        .generated_formula(*conclusion)
        .ok_or_else(invalid)?
        .shape
    else {
        return Err(invalid());
    };
    let checker_schema = mizar_kernel::checker::check_algorithm_return_single_valuedness_schema(
        core,
        [first, second],
        [left, right],
        [*equality_left, *equality_right].map(|value| (value.var, value.definition)),
        &[*guard],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, checker_schema))
}

/// Describes an untrusted witness reduction while retaining the whole original request graph.
/// The binder-to-term pair and child guard grant no checking or existential-introduction credit.
#[expect(
    clippy::too_many_arguments,
    reason = "retain the authentic source producer inputs and existing untrusted descriptor types"
)]
pub fn generate_source_algorithm_e1_inhabitation_witness_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        mizar_core::core_ir::CoreTermId,
        ContextEntryId,
        VcFormulaRef,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaShape as Shape, VcProgramValue};
    use mizar_core::core_ir::{CoreAlgorithmStmtKind, CoreFormulaKind, CoreTermKind};

    let vcs = generate_source_algorithm_direct_return_requests(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
    )?;
    let invalid = || "algorithms.direct_return.invalid_inhabitation_witness_request".to_owned();
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    if parent.kind != VcKind::AlgorithmE1ResultInhabitation || parent.status != VcStatus::Open {
        return Err(invalid());
    }
    let VcFormulaRef::Generated(goal) = parent.goal else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind: QuantifierKind::Exists,
        binders,
        body: VcFormulaRef::Generated(body),
    } = &vcs.generated_formula(goal).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let [binder] = binders.as_slice() else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var, .. } = parent
        .local_context
        .entries()
        .get(binder.index())
        .ok_or_else(invalid)?
        .kind
    else {
        return Err(invalid());
    };
    let (_, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let parameter = &algorithm.params[0];
    let statement = core
        .algorithm_statements()
        .get(algorithm.statements[0])
        .ok_or_else(invalid)?;
    let CoreAlgorithmStmtKind::Return(Some(witness)) = statement.kind else {
        return Err(invalid());
    };
    let guard = parameter.ty_guard.ok_or_else(invalid)?;
    let CoreFormulaKind::TypePred { subject, ref ty } =
        core.formulas().get(guard).ok_or_else(invalid)?.kind
    else {
        return Err(invalid());
    };
    // Only an atomic object body is substituted. There are no inner binders to capture a.
    if var == parameter.var
        || vcs.generated_formula(*body).ok_or_else(invalid)?.shape
            != (Shape::ProgramTypePredicate {
                subject: VcProgramValue {
                    var,
                    definition: None,
                },
                ty: "object".into(),
            })
        || ty.as_str() != "object"
        || [witness, subject].into_iter().any(|term| {
            core.terms()
                .get(term)
                .is_none_or(|term| term.kind != CoreTermKind::Var(parameter.var))
        })
    {
        return Err(invalid());
    }
    let binder = *binder;
    let slices =
        crate::dependency_slice::try_compute_source_algorithm_direct_return_dependency_slices(
            source,
            check,
            symbols,
            core,
            &vcs,
            generation_schema,
        )?;
    let slice = slices.slice_for(vc_id).cloned().ok_or_else(invalid)?;
    Ok((vcs, witness, binder, VcFormulaRef::Core(guard), slice))
}

/// Checks the original E1 object existential using its complete typed-input context.
/// Returns the unchanged request descriptor without evidence or proof adoption.
#[expect(
    clippy::too_many_arguments,
    reason = "retain the authentic source producer inputs and existing descriptor types"
)]
pub fn check_source_algorithm_e1_inhabitation_witness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        mizar_core::core_ir::CoreTermId,
        ContextEntryId,
        VcFormulaRef,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    check_source_algorithm_e1_inhabitation_result(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Produces a native Kernel result for the freshly authenticated original E1 request.
/// The unchanged descriptor retains original selection, context and witness association.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retain authentic inputs and the unchanged descriptor without a parallel wrapper type"
)]
pub fn check_source_algorithm_e1_inhabitation_result<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        (
            VcSet,
            mizar_core::core_ir::CoreTermId,
            ContextEntryId,
            VcFormulaRef,
            crate::dependency_slice::DependencySlice,
        ),
        mizar_kernel::checker::ObjectInhabitationCheck<'core>,
    ),
    String,
> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaShape as Shape, VcProgramValue};

    let descriptor = generate_source_algorithm_e1_inhabitation_witness_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e1_inhabitation_witness_check".to_owned();
    let (vcs, witness, descriptor_binder, child, _) = &descriptor;
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    let VcFormulaRef::Generated(goal) = parent.goal else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind: QuantifierKind::Exists,
        binders,
        body: VcFormulaRef::Generated(body),
    } = &vcs.generated_formula(goal).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let [typed, binder] = parent.local_context.entries() else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var, role } = &binder.kind else {
        return Err(invalid());
    };
    let Shape::ProgramTypePredicate {
        subject:
            VcProgramValue {
                var: body_variable,
                definition: None,
            },
        ty,
    } = &vcs.generated_formula(*body).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(assumption)) = typed.formula else {
        return Err(invalid());
    };
    let VcFormulaRef::Core(child) = child else {
        return Err(invalid());
    };
    if typed.kind != ContextEntryKind::CheckerFact
        || binder.formula.is_some()
        || role.as_str() != "result"
        || binder.id != *descriptor_binder
        || binders.as_slice() != [binder.id]
        || parent.premises.as_slice() != [PremiseRef::LocalContext(typed.id)]
    {
        return Err(invalid());
    }
    let result = mizar_kernel::checker::check_object_inhabitation_result(
        core,
        (*var, *body_variable, ty.as_str()),
        *witness,
        *child,
        &[assumption],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, result))
}

/// Proposes the sole-return operational reduction for an authentic Open E4 request.
/// Detached relation/True shapes grant no execution, checking or existential-introduction credit.
#[expect(
    clippy::too_many_arguments,
    reason = "retain authentic source inputs and existing untrusted operational descriptor types"
)]
pub fn generate_source_algorithm_e4_operational_reduction_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        mizar_core::core_ir::CoreTermId,
        ContextEntryId,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaShape as Shape, VcProgramValue};
    use mizar_core::core_ir::{CoreAlgorithmStmtKind, CoreTermKind};

    let vcs = generate_source_algorithm_direct_return_requests(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e4_operational_reduction_request".to_owned();
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    if parent.kind != VcKind::AlgorithmE4NormalReturn || parent.status != VcStatus::Open {
        return Err(invalid());
    }
    let VcFormulaRef::Generated(goal) = parent.goal else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind: QuantifierKind::Exists,
        binders,
        body: VcFormulaRef::Generated(body),
    } = &vcs.generated_formula(goal).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let [binder] = binders.as_slice() else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var, .. } = parent
        .local_context
        .entries()
        .get(binder.index())
        .ok_or_else(invalid)?
        .kind
    else {
        return Err(invalid());
    };
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let parameter = &algorithm.params[0];
    let CoreAlgorithmStmtKind::Return(Some(witness)) = core
        .algorithm_statements()
        .get(algorithm.statements[0])
        .ok_or_else(invalid)?
        .kind
    else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm: relation_algorithm,
        flow,
        statement,
        input,
        result,
    } = &vcs.generated_formula(*body).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    if *relation_algorithm != algorithm_id
        || *statement != algorithm.statements[0]
        || *input
            != (VcProgramValue {
                var: parameter.var,
                definition: None,
            })
        || *result
            != (VcProgramValue {
                var,
                definition: None,
            })
        || var == parameter.var
        || core
            .terms()
            .get(witness)
            .is_none_or(|term| term.kind != CoreTermKind::Var(input.var))
    {
        return Err(invalid());
    }
    // Substitution is atomic: request evaluation of Var(a) and normal exit of Return(a).
    // This detached pair is not installed as a relation interpretation or checked fact.
    let instantiated = Shape::AlgorithmReturns {
        algorithm: *relation_algorithm,
        flow: *flow,
        statement: *statement,
        input: *input,
        result: *input,
    };
    let binder = *binder;
    let slices =
        crate::dependency_slice::try_compute_source_algorithm_direct_return_dependency_slices(
            source,
            check,
            symbols,
            core,
            &vcs,
            generation_schema,
        )?;
    let slice = slices.slice_for(vc_id).cloned().ok_or_else(invalid)?;
    Ok((vcs, witness, binder, instantiated, Shape::True, slice))
}

/// Checks only the instantiated child of an authentic E4 request under its typed-input context.
/// Returns the unchanged descriptor without original E4 existential introduction or adoption.
#[expect(
    clippy::too_many_arguments,
    reason = "retain authentic source inputs and the unchanged operational descriptor types"
)]
pub fn check_source_algorithm_e4_instantiated_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        mizar_core::core_ir::CoreTermId,
        ContextEntryId,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaShape as Shape, VcProgramValue};

    let descriptor = generate_source_algorithm_e4_operational_reduction_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e4_instantiated_request".to_owned();
    let (vcs, witness, descriptor_binder, child, _, _) = &descriptor;
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    let VcFormulaRef::Generated(goal) = parent.goal else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind: QuantifierKind::Exists,
        binders,
        body: VcFormulaRef::Generated(body),
    } = &vcs.generated_formula(goal).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let [typed, binder] = parent.local_context.entries() else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var, role } = &binder.kind else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(assumption)) = typed.formula else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = child
    else {
        return Err(invalid());
    };
    if typed.kind != ContextEntryKind::CheckerFact
        || binder.formula.is_some()
        || role.as_str() != "result"
        || binder.id != *descriptor_binder
        || binders.as_slice() != [binder.id]
        || parent.premises.as_slice() != [PremiseRef::LocalContext(typed.id)]
        || vcs.generated_formula(*body).ok_or_else(invalid)?.shape
            != (Shape::AlgorithmReturns {
                algorithm: *algorithm,
                flow: *flow,
                statement: *statement,
                input: *input,
                result: VcProgramValue {
                    var: *var,
                    definition: None,
                },
            })
    {
        return Err(invalid());
    }
    let target = (
        *algorithm,
        *flow,
        *statement,
        (input.var, input.definition),
        (result.var, result.definition),
    );
    if !mizar_kernel::checker::check_instantiated_algorithm_returns(
        core,
        target,
        *witness,
        &[assumption],
    ) {
        return Err(invalid());
    }
    Ok(descriptor)
}

/// Checks the original E4 existential by deriving its exact child in Kernel.
/// Returns only the unchanged authentic operational descriptor, without Proof adoption.
#[expect(
    clippy::too_many_arguments,
    reason = "retain authentic source inputs and the unchanged operational descriptor types"
)]
pub fn check_source_algorithm_e4_existential_request(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        VcSet,
        mizar_core::core_ir::CoreTermId,
        ContextEntryId,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    check_source_algorithm_e4_existential_result(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )
    .map(|(descriptor, _)| descriptor)
}

/// Produces a Kernel result for the freshly authenticated original E4 existential.
/// The unchanged descriptor retains its original selection and raw dependency slice.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retain authentic inputs and the unchanged descriptor without a parallel wrapper type"
)]
pub fn check_source_algorithm_e4_existential_result<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
) -> Result<
    (
        (
            VcSet,
            mizar_core::core_ir::CoreTermId,
            ContextEntryId,
            crate::vc_ir::VcGeneratedFormulaShape,
            crate::vc_ir::VcGeneratedFormulaShape,
            crate::dependency_slice::DependencySlice,
        ),
        mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
    ),
    String,
> {
    use crate::vc_ir::{QuantifierKind, VcGeneratedFormulaShape as Shape};

    let descriptor = generate_source_algorithm_e4_operational_reduction_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e4_existential_request".to_owned();
    let (vcs, witness, descriptor_binder, _, _, _) = &descriptor;
    let parent = vcs.vc(vc_id).ok_or_else(invalid)?;
    let VcFormulaRef::Generated(goal) = parent.goal else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind: QuantifierKind::Exists,
        binders,
        body: VcFormulaRef::Generated(body),
    } = &vcs.generated_formula(goal).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    let [typed, binder] = parent.local_context.entries() else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var, role } = &binder.kind else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(assumption)) = typed.formula else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = &vcs.generated_formula(*body).ok_or_else(invalid)?.shape
    else {
        return Err(invalid());
    };
    if typed.kind != ContextEntryKind::CheckerFact
        || binder.formula.is_some()
        || role.as_str() != "result"
        || binder.id != *descriptor_binder
        || binders.as_slice() != [binder.id]
        || parent.premises.as_slice() != [PremiseRef::LocalContext(typed.id)]
    {
        return Err(invalid());
    }
    let result = mizar_kernel::checker::check_algorithm_returns_existential_result(
        core,
        (
            *algorithm,
            *flow,
            *statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        *var,
        *witness,
        &[assumption],
    )
    .ok_or_else(invalid)?;
    Ok((descriptor, result))
}

/// Associates an authentic E4 request with exact conditional Kernel inputs/expected output.
///
/// This does not invoke Kernel or check opaque value typing/initialization: those
/// remain caller premises. The expected output grants no evidence or adoption.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retain authentic inputs and existing descriptor/environment tuples without a single-use type"
)]
pub fn generate_source_algorithm_e4_validator_handoff_request<'c, 'a, T>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'c mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
    environment: &'a [(mizar_core::core_ir::CoreVarId, CoreFormulaId, T)],
) -> Result<
    (
        (
            VcSet,
            mizar_core::core_ir::CoreTermId,
            ContextEntryId,
            crate::vc_ir::VcGeneratedFormulaShape,
            crate::vc_ir::VcGeneratedFormulaShape,
            crate::dependency_slice::DependencySlice,
        ),
        (
            &'c mizar_core::core_ir::CoreIr,
            CoreAlgorithmId,
            &'a [(mizar_core::core_ir::CoreVarId, CoreFormulaId, T)],
        ),
        (
            mizar_core::core_ir::CoreAlgorithmStmtId,
            mizar_core::core_ir::CoreTermId,
            &'a T,
        ),
    ),
    String,
> {
    let descriptor = generate_source_algorithm_e4_operational_reduction_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e4_validator_handoff_request".to_owned();
    let crate::vc_ir::VcGeneratedFormulaShape::AlgorithmReturns {
        algorithm,
        statement,
        ..
    } = &descriptor.3
    else {
        return Err(invalid());
    };
    let [parameter] = core
        .algorithms()
        .get(*algorithm)
        .ok_or_else(invalid)?
        .params
        .as_slice()
    else {
        return Err(invalid());
    };
    let [(variable, guard, value)] = environment else {
        return Err(invalid());
    };
    if *variable != parameter.var || Some(*guard) != parameter.ty_guard {
        return Err(invalid());
    }
    let inputs = (core, *algorithm, environment);
    let expected_output = (*statement, descriptor.1, value);
    Ok((descriptor, inputs, expected_output))
}

/// Checks the authentic conditional E4 local request and returns its original descriptor.
///
/// Initialization and semantic parameter-guard satisfaction remain caller premises.
/// Success supplies no original E4 proof, existential introduction or adoption.
#[expect(
    clippy::too_many_arguments,
    reason = "retain the authentic request inputs without a single-use type"
)]
pub fn check_source_algorithm_e4_local_request<T>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: BuildSnapshotId,
    generation_schema: &GenerationSchemaVersion,
    vc_schema: &VcSchemaVersion,
    vc_id: VcId,
    environment: &[(mizar_core::core_ir::CoreVarId, CoreFormulaId, T)],
) -> Result<
    (
        VcSet,
        mizar_core::core_ir::CoreTermId,
        ContextEntryId,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::vc_ir::VcGeneratedFormulaShape,
        crate::dependency_slice::DependencySlice,
    ),
    String,
> {
    let (descriptor, input, expected) = generate_source_algorithm_e4_validator_handoff_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        generation_schema,
        vc_schema,
        vc_id,
        environment,
    )?;
    let invalid = || "algorithms.direct_return.invalid_e4_local_request".to_owned();
    let actual = mizar_kernel::checker::check_sole_return_var(input.0, input.1, input.2)
        .ok_or_else(invalid)?;
    if actual.0 != expected.0 || actual.1 != expected.1 || !std::ptr::eq(actual.2, expected.2) {
        return Err(invalid());
    }
    Ok(descriptor)
}

fn source_program_value(
    core: &mizar_core::core_ir::CoreIr,
    term: mizar_core::core_ir::CoreTermId,
    values: &mut BTreeMap<mizar_core::core_ir::CoreVarId, crate::vc_ir::VcProgramValue>,
    write: Option<(
        mizar_core::core_ir::CoreVarId,
        mizar_core::core_ir::CoreAlgorithmStmtId,
    )>,
) -> Result<crate::vc_ir::VcProgramValue, String> {
    let invalid = || "algorithms.postcondition.unsupported_core".to_owned();
    let mizar_core::core_ir::CoreTermKind::Var(var) =
        core.terms().get(term).ok_or_else(invalid)?.kind
    else {
        return Err(invalid());
    };
    let value = values.get(&var).copied().ok_or_else(invalid)?;
    if let Some((target, definition)) = write {
        values.insert(
            target,
            crate::vc_ir::VcProgramValue {
                var: target,
                definition: Some(definition),
            },
        );
    }
    Ok(value)
}

#[derive(Debug, Clone, Copy)]
pub struct CoreGenerationInput<'a> {
    pub schema_version: &'a GenerationSchemaVersion,
    pub module: &'a VcModuleRef,
    pub intake: &'a SeedIntakeTable,
    pub handoff: &'a ObligationSeedHandoff,
    pub flow_output: Option<&'a ControlFlowOutput>,
}

#[derive(Debug, Clone, Copy)]
pub struct VcNormalizationInput<'a> {
    pub schema_version: &'a VcSchemaVersion,
    pub snapshot: BuildSnapshotId,
    pub source: SourceId,
    pub candidates: &'a CoreGenerationCandidateSet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreGenerationCandidateSet {
    schema_version: GenerationSchemaVersion,
    module: VcModuleRef,
    candidates: Vec<CoreGenerationCandidate>,
    no_candidates: Vec<CoreGenerationNoCandidate>,
}

impl CoreGenerationCandidateSet {
    pub fn try_from_seed_intake(input: CoreGenerationInput<'_>) -> Result<Self, GeneratorError> {
        let mut candidates = Vec::new();
        let mut no_candidates = Vec::new();
        let mut sort_keys = BTreeSet::new();
        let fresh_intake =
            SeedIntakeTable::try_from_handoff(input.handoff).map_err(GeneratorError::SeedIntake)?;

        if fresh_intake.rows() != input.intake.rows() {
            return Err(GeneratorError::IntakeHandoffMismatch {
                handoff: first_mismatched_handoff(input.intake.rows(), fresh_intake.rows()),
            });
        }

        for row in input.intake.rows() {
            let entry = input.handoff.entries.get(row.handoff).ok_or(
                GeneratorError::MissingHandoffEntry {
                    handoff: row.handoff,
                },
            )?;
            let seed = &entry.seed;
            let flow_id = flow_id_from_origin(&entry.origin);
            let flow_algorithm = flow_algorithm_from_origin(&entry.origin);
            let flow = flow_from_origin(input.flow_output, &entry.origin);

            match &row.mapping {
                SeedIntakeMapping::EligibleOneVc { goal } => {
                    if let Some(kind) = generation_kind(seed, entry.flow_site.as_ref(), flow) {
                        let candidate = build_candidate(BuildCandidateInput {
                            schema_version: input.schema_version,
                            module: input.module,
                            handoff: row.handoff,
                            origin: row.origin.clone(),
                            seed_status: row.seed_status,
                            seed,
                            flow_id,
                            flow_algorithm,
                            flow_site: entry.flow_site.as_ref(),
                            source: row.source.clone(),
                            goal: *goal,
                            kind,
                        })?;
                        if !sort_keys.insert(candidate.sort_key.clone()) {
                            return Err(GeneratorError::DuplicateCandidateSortKey {
                                sort_key: candidate.sort_key,
                            });
                        }
                        candidates.push(candidate);
                    } else {
                        no_candidates.push(no_candidate(
                            row.handoff,
                            row.origin.clone(),
                            row.seed_status,
                            no_candidate_reason_for_seed(
                                seed,
                                &entry.origin,
                                entry.flow_site.as_ref(),
                                input.flow_output,
                                None,
                            ),
                        ));
                    }
                }
                SeedIntakeMapping::NoConcreteVc { reason } => {
                    no_candidates.push(no_candidate(
                        row.handoff,
                        row.origin.clone(),
                        row.seed_status,
                        no_candidate_reason_for_seed(
                            seed,
                            &entry.origin,
                            entry.flow_site.as_ref(),
                            input.flow_output,
                            Some(reason),
                        ),
                    ));
                }
            }
        }

        Ok(Self {
            schema_version: input.schema_version.clone(),
            module: input.module.clone(),
            candidates,
            no_candidates,
        })
    }

    pub const fn schema_version(&self) -> &GenerationSchemaVersion {
        &self.schema_version
    }

    pub const fn module(&self) -> &VcModuleRef {
        &self.module
    }

    pub fn candidates(&self) -> &[CoreGenerationCandidate] {
        &self.candidates
    }

    pub fn no_candidates(&self) -> &[CoreGenerationNoCandidate] {
        &self.no_candidates
    }

    pub fn candidate_for_handoff(
        &self,
        handoff: ObligationHandoffId,
    ) -> Option<&CoreGenerationCandidate> {
        self.candidates
            .iter()
            .find(|candidate| candidate.handoff == handoff)
    }

    pub fn try_normalize(input: VcNormalizationInput<'_>) -> Result<VcSet, GeneratorError> {
        let mut candidates = input.candidates.candidates.iter().collect::<Vec<_>>();
        let mut seen_sort_keys = BTreeSet::new();

        for candidate in &candidates {
            if !seen_sort_keys.insert(candidate.sort_key.clone()) {
                return Err(GeneratorError::DuplicateCandidateSortKey {
                    sort_key: candidate.sort_key.clone(),
                });
            }
        }

        candidates.sort_by_key(|candidate| {
            (
                kind_classification_rank(&candidate.kind),
                candidate.sort_key.clone(),
                candidate.handoff,
            )
        });

        let mut seed_accounting = BTreeMap::new();
        let mut vcs = Vec::with_capacity(candidates.len());

        for (index, candidate) in candidates.into_iter().enumerate() {
            let id = VcId::new(index);
            insert_seed_accounting(
                &mut seed_accounting,
                SeedAccounting {
                    handoff: candidate.handoff,
                    origin: candidate.origin.clone(),
                    seed_status: candidate.seed_status,
                    mapping: SeedVcMapping::One { vc: id },
                },
            )?;
            vcs.push(VcIr {
                id,
                kind: candidate.kind.clone(),
                source: candidate.source.clone(),
                seed: SeedVcRef {
                    handoff: candidate.handoff,
                },
                anchor: candidate.anchor.clone(),
                local_context: candidate.local_context.clone(),
                premises: candidate.premises.clone(),
                goal: candidate.goal,
                proof_hint: candidate.proof_hint.clone(),
                status: candidate.status.clone(),
                provenance: normalized_provenance(candidate.provenance.clone()),
            });
        }

        let mut no_candidates = input.candidates.no_candidates.iter().collect::<Vec<_>>();
        no_candidates.sort_by_key(|no_candidate| no_candidate.handoff);
        for no_candidate in no_candidates {
            insert_seed_accounting(
                &mut seed_accounting,
                SeedAccounting {
                    handoff: no_candidate.handoff,
                    origin: no_candidate.origin.clone(),
                    seed_status: no_candidate.seed_status,
                    mapping: SeedVcMapping::NoConcreteVc {
                        reason: no_candidate.reason.clone(),
                    },
                },
            )?;
        }

        VcSet::try_new(VcSetParts {
            schema_version: input.schema_version.clone(),
            snapshot: input.snapshot,
            source: input.source,
            module: input.candidates.module.clone(),
            generated_formulas: Vec::new(),
            vcs,
            seed_accounting: seed_accounting.into_values().collect(),
        })
        .map_err(GeneratorError::VcSet)
    }

    pub fn debug_text(&self) -> String {
        let mut output = String::from("core-generation-candidates-debug-v1\n");
        writeln!(&mut output, "schema-version: {:?}", self.schema_version).expect("write string");
        writeln!(&mut output, "module: {:?}", self.module).expect("write string");
        for candidate in &self.candidates {
            writeln!(
                &mut output,
                "candidate {:?}: sort-key={:?}; kind={:?}; goal={:?}; status={:?}; source={:?}",
                candidate.handoff,
                candidate.sort_key,
                candidate.kind,
                candidate.goal,
                candidate.status,
                candidate.source,
            )
            .expect("write string");
        }
        for no_candidate in &self.no_candidates {
            writeln!(
                &mut output,
                "no-candidate {:?}: origin={:?}; status={:?}; reason={:?}",
                no_candidate.handoff,
                no_candidate.origin,
                no_candidate.seed_status,
                no_candidate.reason,
            )
            .expect("write string");
        }
        output
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreGenerationCandidate {
    pub handoff: ObligationHandoffId,
    pub origin: SeedOriginRef,
    pub seed_status: ObligationSeedStatus,
    pub sort_key: CanonicalSortKey,
    pub kind: VcKind,
    pub source: VcSourceRef,
    pub owner: AnchorOwner,
    pub local_path: LocalProofOrProgramPath,
    pub label: Option<AnchorLabel>,
    pub semantic_origin: NormalizedSemanticOrigin,
    pub local_context: LocalContext,
    pub premises: Vec<PremiseRef>,
    pub goal: VcFormulaRef,
    pub proof_hint: Option<ProofHint>,
    pub status: VcStatus,
    pub provenance: Vec<VcProvenance>,
    pub anchor: crate::vc_ir::ObligationAnchor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreGenerationNoCandidate {
    pub handoff: ObligationHandoffId,
    pub origin: SeedOriginRef,
    pub seed_status: ObligationSeedStatus,
    pub reason: SeedNoVcReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GeneratorError {
    MissingHandoffEntry { handoff: ObligationHandoffId },
    IntakeHandoffMismatch { handoff: ObligationHandoffId },
    DuplicateCandidateSortKey { sort_key: CanonicalSortKey },
    DuplicateSeedOutput { handoff: ObligationHandoffId },
    LocalContext(VcIrError),
    SeedIntake(VcIrError),
    VcSet(VcIrError),
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHandoffEntry { handoff } => {
                write!(formatter, "seed intake references missing {handoff:?}")
            }
            Self::IntakeHandoffMismatch { handoff } => write!(
                formatter,
                "seed intake table no longer matches handoff entry {handoff:?}"
            ),
            Self::DuplicateCandidateSortKey { sort_key } => {
                write!(
                    formatter,
                    "duplicate generation candidate sort key {sort_key:?}"
                )
            }
            Self::DuplicateSeedOutput { handoff } => {
                write!(formatter, "duplicate generation output for {handoff:?}")
            }
            Self::LocalContext(error) => write!(formatter, "invalid generated context: {error}"),
            Self::SeedIntake(error) => write!(formatter, "invalid seed intake: {error}"),
            Self::VcSet(error) => write!(formatter, "invalid normalized VC set: {error}"),
        }
    }
}

impl Error for GeneratorError {}

fn first_mismatched_handoff(
    expected: &[crate::vc_ir::SeedIntakeRow],
    actual: &[crate::vc_ir::SeedIntakeRow],
) -> ObligationHandoffId {
    expected
        .iter()
        .zip(actual)
        .find_map(|(left, right)| (left != right).then_some(left.handoff))
        .or_else(|| expected.get(actual.len()).map(|row| row.handoff))
        .or_else(|| actual.get(expected.len()).map(|row| row.handoff))
        .unwrap_or_else(|| ObligationHandoffId::new(0))
}

struct BuildCandidateInput<'a> {
    schema_version: &'a GenerationSchemaVersion,
    module: &'a VcModuleRef,
    handoff: ObligationHandoffId,
    origin: SeedOriginRef,
    seed_status: ObligationSeedStatus,
    seed: &'a ObligationSeed,
    flow_id: Option<ControlFlowId>,
    flow_algorithm: Option<CoreAlgorithmId>,
    flow_site: Option<&'a ControlFlowObligationSite>,
    source: CoreSourceRef,
    goal: CoreFormulaId,
    kind: VcKind,
}

fn build_candidate(
    input: BuildCandidateInput<'_>,
) -> Result<CoreGenerationCandidate, GeneratorError> {
    let BuildCandidateInput {
        schema_version,
        module,
        handoff,
        origin,
        seed_status,
        seed,
        flow_id,
        flow_algorithm,
        flow_site,
        source,
        goal,
        kind,
    } = input;
    let local_context = local_context_from_seed(seed, flow_id, flow_site)?;
    let mut premises = local_context
        .entries()
        .iter()
        .map(|entry| PremiseRef::LocalContext(entry.id))
        .collect::<Vec<_>>();
    if let Some(label) = &seed.label {
        premises.push(PremiseRef::LocalLabel {
            label: label.clone(),
        });
    }
    let proof_hint = proof_hint_from_seed(seed);
    let provenance = generator_provenance(seed, generator_stage_key(&kind));
    let owner = owner_for_kind(&kind, seed, flow_algorithm);
    let label = seed.label.as_ref().map(|label| AnchorLabel {
        role: AnchorLabelRole::UserLabel,
        hint: Some(label.clone()),
    });
    let source_ref = VcSourceRef {
        primary: source.clone(),
        related: related_sources(&source, &seed.source),
    };
    let goal = VcFormulaRef::Core(goal);
    let anchor = anchor_for_seed(AnchorForSeedInput {
        schema_version,
        seed,
        kind: &kind,
        owner: owner.clone(),
        label: label.clone(),
        source: &source,
        goal,
        local_context: &local_context,
    });

    Ok(CoreGenerationCandidate {
        handoff,
        origin,
        seed_status,
        sort_key: candidate_sort_key(schema_version, module, handoff, seed, &kind),
        kind,
        source: source_ref,
        owner,
        local_path: seed.local_path.clone(),
        label,
        semantic_origin: seed.semantic_origin.clone(),
        local_context,
        premises,
        goal,
        proof_hint,
        status: VcStatus::Open,
        provenance,
        anchor,
    })
}

fn no_candidate(
    handoff: ObligationHandoffId,
    origin: SeedOriginRef,
    seed_status: ObligationSeedStatus,
    reason: SeedNoVcReason,
) -> CoreGenerationNoCandidate {
    CoreGenerationNoCandidate {
        handoff,
        origin,
        seed_status,
        reason,
    }
}

fn insert_seed_accounting(
    rows: &mut BTreeMap<ObligationHandoffId, SeedAccounting>,
    row: SeedAccounting,
) -> Result<(), GeneratorError> {
    let handoff = row.handoff;
    if rows.insert(handoff, row).is_some() {
        return Err(GeneratorError::DuplicateSeedOutput { handoff });
    }
    Ok(())
}

fn normalized_provenance(mut provenance: Vec<VcProvenance>) -> Vec<VcProvenance> {
    provenance.push(VcProvenance {
        phase: VcProvenancePhase::Normalization,
        key: VcText::new("task-8-normalized-vc"),
        core: None,
    });
    provenance
}

fn kind_classification_rank(kind: &VcKind) -> (u8, u8) {
    match kind {
        VcKind::TheoremProofStep => (0, 0),
        VcKind::TerminalProofGoal => (1, 0),
        VcKind::DefinitionCorrectness => (2, 0),
        VcKind::RegistrationStyleCorrectness { style } => {
            (3, registration_correctness_rank(*style))
        }
        VcKind::CheckerInitial => (4, 0),
        VcKind::GeneratedNonEmptiness => (5, 0),
        VcKind::GeneratedSethood => (6, 0),
        VcKind::FraenkelMembershipAxiom => (7, 0),
        VcKind::AlgorithmPrecondition => (8, 0),
        VcKind::AlgorithmPostcondition => (9, 0),
        VcKind::AlgorithmE1Typing => (19, 0),
        VcKind::AlgorithmE1SingleValuedness => (20, 0),
        VcKind::AlgorithmE1ResultInhabitation => (21, 0),
        VcKind::AlgorithmE4NormalReturn => (22, 0),
        VcKind::CallPrecondition => (10, 0),
        VcKind::AlgorithmAssertion => (11, 0),
        VcKind::LoopInvariant { phase } => (12, loop_invariant_rank(*phase)),
        VcKind::RangeLoop { obligation } => (13, range_loop_rank(*obligation)),
        VcKind::CollectionLoop { obligation } => (14, collection_loop_rank(*obligation)),
        VcKind::Termination => (15, 0),
        VcKind::PartialTermination => (16, 0),
        VcKind::GhostErasureSafety => (17, 0),
        VcKind::PolicyDeferredTraceability => (18, 0),
    }
}

fn registration_correctness_rank(style: RegistrationCorrectnessKind) -> u8 {
    match style {
        RegistrationCorrectnessKind::Registration => 0,
        RegistrationCorrectnessKind::Redefinition => 1,
        RegistrationCorrectnessKind::Reduction => 2,
        RegistrationCorrectnessKind::ExplicitCoreSeed => 3,
    }
}

fn loop_invariant_rank(phase: LoopInvariantPhase) -> u8 {
    match phase {
        LoopInvariantPhase::Entry => 0,
        LoopInvariantPhase::Preservation => 1,
        LoopInvariantPhase::Break => 2,
        LoopInvariantPhase::Continue => 3,
        LoopInvariantPhase::Exit => 4,
    }
}

fn range_loop_rank(obligation: RangeLoopObligation) -> u8 {
    match obligation {
        RangeLoopObligation::PositiveStep => 0,
        RangeLoopObligation::RangeBound => 1,
        RangeLoopObligation::HiddenIndex => 2,
    }
}

fn collection_loop_rank(obligation: CollectionLoopObligation) -> u8 {
    match obligation {
        CollectionLoopObligation::Finiteness => 0,
        CollectionLoopObligation::OrderIndependence => 1,
    }
}

fn generation_kind(
    seed: &ObligationSeed,
    flow_site: Option<&ControlFlowObligationSite>,
    flow: Option<&ControlFlowIr>,
) -> Option<VcKind> {
    task_six_kind(seed).or_else(|| task_seven_algorithm_kind(seed, flow_site?, flow?))
}

fn task_six_kind(seed: &ObligationSeed) -> Option<VcKind> {
    match seed.kind {
        ObligationSeedKind::TheoremProof => Some(
            if explicit_marker_values(seed, "vc-proof-goal").any(|value| value == "terminal") {
                VcKind::TerminalProofGoal
            } else {
                VcKind::TheoremProofStep
            },
        ),
        ObligationSeedKind::DefinitionCorrectness => registration_style_kind(seed)
            .map_or(Some(VcKind::DefinitionCorrectness), |style| {
                Some(VcKind::RegistrationStyleCorrectness { style })
            }),
        ObligationSeedKind::CheckerInitial => registration_style_kind(seed)
            .map_or(Some(VcKind::CheckerInitial), |style| {
                Some(VcKind::RegistrationStyleCorrectness { style })
            }),
        ObligationSeedKind::GeneratedNonEmptiness => Some(VcKind::GeneratedNonEmptiness),
        ObligationSeedKind::GeneratedSethood => Some(VcKind::GeneratedSethood),
        ObligationSeedKind::FraenkelMembershipAxiom => Some(VcKind::FraenkelMembershipAxiom),
        ObligationSeedKind::AlgorithmContract
        | ObligationSeedKind::AlgorithmTermination
        | ObligationSeedKind::GhostErasure => None,
        _ => None,
    }
}

fn task_seven_algorithm_kind(
    seed: &ObligationSeed,
    site: &ControlFlowObligationSite,
    flow: &ControlFlowIr,
) -> Option<VcKind> {
    if !matches!(seed.kind, ObligationSeedKind::AlgorithmContract) {
        return None;
    }

    match site.kind {
        ControlFlowObligationSiteKind::Requires => {
            flow_requires_site(seed, site, flow).then_some(VcKind::AlgorithmPrecondition)
        }
        ControlFlowObligationSiteKind::Ensures => {
            flow_ensures_site(seed, site, flow).then_some(VcKind::AlgorithmPostcondition)
        }
        ControlFlowObligationSiteKind::AlgorithmAssertion
        | ControlFlowObligationSiteKind::StatementAssertion => {
            flow_assertion_site(seed, site, flow).then_some(VcKind::AlgorithmAssertion)
        }
        ControlFlowObligationSiteKind::AlgorithmInvariant => flow_invariant_site(seed, site, flow)
            .is_some_and(|phase| phase == LoopInvariantPhase::Entry)
            .then_some(VcKind::LoopInvariant {
                phase: LoopInvariantPhase::Entry,
            }),
        ControlFlowObligationSiteKind::LoopInvariant => Some(VcKind::LoopInvariant {
            phase: flow_invariant_site(seed, site, flow)?,
        }),
        ControlFlowObligationSiteKind::TerminationMeasure
        | ControlFlowObligationSiteKind::PartialTermination
        | ControlFlowObligationSiteKind::GhostPick
        | ControlFlowObligationSiteKind::GhostAssignment => None,
        _ => None,
    }
}

fn flow_requires_site(
    seed: &ObligationSeed,
    site: &ControlFlowObligationSite,
    flow: &ControlFlowIr,
) -> bool {
    let Some(contract) = flow.contracts.requires.get(site.ordinal) else {
        return false;
    };
    if contract.kind != ContractSiteKind::Requires || Some(contract.formula) != seed.goal {
        return false;
    }
    match contract.placement {
        ContractSitePlacement::Entry { block, .. } => {
            site.block.is_none_or(|site_block| site_block == block)
                && site.exit.is_none()
                && site.statement.is_none()
        }
        ContractSitePlacement::Return { block, exit } => {
            site.block.is_none_or(|site_block| site_block == block)
                && site.exit.is_none_or(|site_exit| site_exit == exit)
        }
        _ => false,
    }
}

fn flow_ensures_site(
    seed: &ObligationSeed,
    site: &ControlFlowObligationSite,
    flow: &ControlFlowIr,
) -> bool {
    let Some(contract) = flow.contracts.ensures.get(site.ordinal) else {
        return false;
    };
    if contract.kind != ContractSiteKind::Ensures || Some(contract.formula) != seed.goal {
        return false;
    }
    match contract.placement {
        ContractSitePlacement::Entry { block, .. } => {
            site.block.is_none_or(|site_block| site_block == block)
                && site.exit.is_none()
                && site.statement.is_none()
        }
        ContractSitePlacement::Return { block, exit } => {
            site.block.is_none_or(|site_block| site_block == block)
                && site.exit.is_none_or(|site_exit| site_exit == exit)
        }
        _ => false,
    }
}

fn flow_assertion_site(
    seed: &ObligationSeed,
    site: &ControlFlowObligationSite,
    flow: &ControlFlowIr,
) -> bool {
    let Some(assertion) = flow.contracts.assertions.get(site.ordinal) else {
        return false;
    };
    if Some(assertion.formula) != seed.goal {
        return false;
    }
    match assertion.placement {
        AssertionPlacement::AlgorithmContract { block, .. } => {
            site.kind == ControlFlowObligationSiteKind::AlgorithmAssertion
                && site.block.is_none_or(|site_block| site_block == block)
                && site.statement.is_none()
        }
        AssertionPlacement::Statement {
            statement, block, ..
        } => {
            site.kind == ControlFlowObligationSiteKind::StatementAssertion
                && site
                    .statement
                    .is_none_or(|site_statement| site_statement == statement)
                && site.block.is_none_or(|site_block| site_block == block)
        }
        _ => false,
    }
}

fn flow_invariant_site(
    seed: &ObligationSeed,
    site: &ControlFlowObligationSite,
    flow: &ControlFlowIr,
) -> Option<LoopInvariantPhase> {
    let invariant = flow.contracts.loop_invariants.get(site.ordinal)?;
    if Some(invariant.formula) != seed.goal {
        return None;
    }
    match invariant.placement {
        LoopInvariantPlacement::AlgorithmContract { block, .. } => (site.kind
            == ControlFlowObligationSiteKind::AlgorithmInvariant
            && site.block.is_none_or(|site_block| site_block == block)
            && site.loop_id.is_none()
            && site.exit.is_none())
        .then_some(LoopInvariantPhase::Entry),
        LoopInvariantPlacement::Header { loop_id, block } => (site.kind
            == ControlFlowObligationSiteKind::LoopInvariant
            && site.loop_id == Some(loop_id)
            && site.block == Some(block)
            && site.exit.is_none())
        .then_some(LoopInvariantPhase::Entry),
        LoopInvariantPlacement::NormalBackedge { loop_id, from, .. } => (site.kind
            == ControlFlowObligationSiteKind::LoopInvariant
            && site.loop_id == Some(loop_id)
            && site.block == Some(from)
            && site.exit.is_none())
        .then_some(LoopInvariantPhase::Preservation),
        LoopInvariantPlacement::BreakExit { loop_id, exit } => {
            let flow_exit = flow.exits.get(exit)?;
            (site.kind == ControlFlowObligationSiteKind::LoopInvariant
                && site.loop_id == Some(loop_id)
                && site.exit == Some(exit)
                && matches!(
                    &flow_exit.kind,
                    ControlFlowExitKind::Break { loop_id: exit_loop } if *exit_loop == loop_id
                ))
            .then_some(LoopInvariantPhase::Break)
        }
        LoopInvariantPlacement::ContinueExit { loop_id, exit } => {
            let flow_exit = flow.exits.get(exit)?;
            (site.kind == ControlFlowObligationSiteKind::LoopInvariant
                && site.loop_id == Some(loop_id)
                && site.exit == Some(exit)
                && matches!(
                    &flow_exit.kind,
                    ControlFlowExitKind::Continue { loop_id: exit_loop } if *exit_loop == loop_id
                ))
            .then_some(LoopInvariantPhase::Continue)
        }
        _ => None,
    }
}

fn registration_style_kind(seed: &ObligationSeed) -> Option<RegistrationCorrectnessKind> {
    explicit_marker_values(seed, "vc-registration-style").find_map(|value| match value {
        "registration" => Some(RegistrationCorrectnessKind::Registration),
        "redefinition" => Some(RegistrationCorrectnessKind::Redefinition),
        "reduction" | "reducibility" => Some(RegistrationCorrectnessKind::Reduction),
        "explicit-core-seed" | "explicit" => Some(RegistrationCorrectnessKind::ExplicitCoreSeed),
        _ => None,
    })
}

fn explicit_marker_values<'a>(
    seed: &'a ObligationSeed,
    marker: &'static str,
) -> impl Iterator<Item = &'a str> {
    seed.provenance.iter().filter_map(move |provenance| {
        provenance
            .key
            .as_str()
            .strip_prefix(marker)?
            .strip_prefix(':')
    })
}

fn deferred_task_six_kind(seed: &ObligationSeed) -> SeedNoVcReason {
    SeedNoVcReason::DeferredExternal(VcText::new(format!(
        "task 6 does not generate {:?} seeds",
        seed.kind
    )))
}

fn flow_id_from_origin(origin: &ObligationHandoffOrigin) -> Option<ControlFlowId> {
    match origin {
        ObligationHandoffOrigin::FlowDerived { flow, .. } => Some(*flow),
        _ => None,
    }
}

fn flow_algorithm_from_origin(origin: &ObligationHandoffOrigin) -> Option<CoreAlgorithmId> {
    match origin {
        ObligationHandoffOrigin::FlowDerived { algorithm, .. } => Some(*algorithm),
        _ => None,
    }
}

fn flow_from_origin<'a>(
    flow_output: Option<&'a ControlFlowOutput>,
    origin: &ObligationHandoffOrigin,
) -> Option<&'a ControlFlowIr> {
    let flow = flow_id_from_origin(origin)?;
    let algorithm = flow_algorithm_from_origin(origin)?;
    flow_output?
        .flows
        .get(flow)
        .filter(|flow_ir| flow_ir.algorithm == algorithm)
}

fn no_candidate_reason_for_seed(
    seed: &ObligationSeed,
    origin: &ObligationHandoffOrigin,
    flow_site: Option<&ControlFlowObligationSite>,
    flow_output: Option<&ControlFlowOutput>,
    intake_reason: Option<&SeedNoVcReason>,
) -> SeedNoVcReason {
    if matches!(
        seed.status,
        ObligationSeedStatus::Skipped | ObligationSeedStatus::Error
    ) {
        return intake_reason
            .cloned()
            .unwrap_or_else(|| deferred_task_six_kind(seed));
    }

    if matches!(
        seed.kind,
        ObligationSeedKind::AlgorithmContract
            | ObligationSeedKind::AlgorithmTermination
            | ObligationSeedKind::GhostErasure
    ) {
        return task_seven_no_candidate_reason(seed, origin, flow_site, flow_output);
    }

    intake_reason
        .cloned()
        .unwrap_or_else(|| deferred_task_six_kind(seed))
}

fn task_seven_no_candidate_reason(
    seed: &ObligationSeed,
    origin: &ObligationHandoffOrigin,
    flow_site: Option<&ControlFlowObligationSite>,
    flow_output: Option<&ControlFlowOutput>,
) -> SeedNoVcReason {
    let Some(flow) = flow_id_from_origin(origin) else {
        return SeedNoVcReason::DeferredExternal(VcText::new(format!(
            "task 7 requires FlowDerived origin for {:?} seed",
            seed.kind
        )));
    };
    let Some(site) = flow_site else {
        return SeedNoVcReason::DeferredExternal(VcText::new(format!(
            "task 7 requires explicit ControlFlowObligationSite for {:?} seed",
            seed.kind
        )));
    };
    if flow_from_origin(flow_output, origin).is_none() {
        return SeedNoVcReason::DeferredExternal(VcText::new(format!(
            "task 7 requires matching ControlFlowOutput for flow {}",
            flow.index()
        )));
    }
    if seed.goal.is_none() {
        return SeedNoVcReason::DeferredExternal(VcText::new(format!(
            "task 7 requires explicit goal formula for {:?} site {:?}",
            seed.kind, site.kind
        )));
    }
    SeedNoVcReason::DeferredExternal(VcText::new(format!(
        "task 7 does not generate {:?} site {:?}",
        seed.kind, site.kind
    )))
}

fn local_context_from_seed(
    seed: &ObligationSeed,
    flow_id: Option<ControlFlowId>,
    flow_site: Option<&ControlFlowObligationSite>,
) -> Result<LocalContext, GeneratorError> {
    let mut formulas = seed.context.iter().copied().enumerate().collect::<Vec<_>>();
    formulas.sort_by_key(|(source_index, formula)| (formula.index(), *source_index));

    let entries = formulas
        .into_iter()
        .enumerate()
        .map(|(entry_index, (source_index, formula))| ContextEntry {
            id: ContextEntryId::new(entry_index),
            sort_key: CanonicalSortKey::new(format!(
                "core-context-formula-{:08}-source-ordinal-{:08}",
                formula.index(),
                source_index
            )),
            kind: context_kind_for_seed(seed),
            formula: Some(VcFormulaRef::Core(formula)),
            provenance: context_provenance(seed, formula),
        })
        .collect();

    LocalContext::try_new(entries, policy_inputs_from_seed(seed, flow_id, flow_site))
        .map_err(GeneratorError::LocalContext)
}

fn policy_inputs_from_seed(
    seed: &ObligationSeed,
    flow_id: Option<ControlFlowId>,
    flow_site: Option<&ControlFlowObligationSite>,
) -> Vec<VerifierPolicyInput> {
    let mut inputs = theorem_status_policy_inputs(seed);
    inputs.extend(algorithm_site_policy_inputs(flow_id, flow_site));
    inputs.sort_by(|left, right| left.sort_key.cmp(&right.sort_key));
    inputs
}

fn context_kind_for_seed(seed: &ObligationSeed) -> ContextEntryKind {
    match seed.kind {
        ObligationSeedKind::TheoremProof => ContextEntryKind::ProofAssumption,
        ObligationSeedKind::DefinitionCorrectness | ObligationSeedKind::CheckerInitial => {
            ContextEntryKind::CheckerFact
        }
        ObligationSeedKind::GeneratedNonEmptiness
        | ObligationSeedKind::GeneratedSethood
        | ObligationSeedKind::FraenkelMembershipAxiom => ContextEntryKind::GeneratedFact,
        _ => ContextEntryKind::CheckerFact,
    }
}

fn proof_hint_from_seed(seed: &ObligationSeed) -> Option<ProofHint> {
    let citations = seed
        .label
        .iter()
        .cloned()
        .map(|label| PremiseRef::LocalLabel { label })
        .collect::<Vec<_>>();
    let unfold_requests = if explicit_marker_values(seed, "vc-unfold")
        .any(|value| matches!(value, "transparent" | "local" | "request" | "permitted"))
    {
        seed.core_refs
            .iter()
            .filter_map(|reference| match reference {
                CoreNodeRef::Definition(definition) => Some(DefinitionUnfoldRequest {
                    definition: *definition,
                    opacity_override: Some(DefinitionOpacityOverride::Transparent),
                }),
                _ => None,
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    if citations.is_empty() && unfold_requests.is_empty() {
        return None;
    }

    Some(ProofHint {
        citations,
        unfold_requests,
        premise_restrictions: Vec::new(),
        solver: None,
        max_axioms: None,
        timeout: None,
        computation: None,
        provenance: generator_provenance(seed, "task-6-core-candidate"),
    })
}

fn theorem_status_policy_inputs(seed: &ObligationSeed) -> Vec<VerifierPolicyInput> {
    if !matches!(seed.kind, ObligationSeedKind::TheoremProof) {
        return Vec::new();
    }

    let explicit = explicit_marker_values(seed, "vc-theorem-status").collect::<Vec<_>>();
    let statuses = ["non-clean", "clean", "open", "assumed", "conditional"]
        .into_iter()
        .filter(|status| explicit.contains(status))
        .collect::<Vec<_>>();

    statuses
        .into_iter()
        .enumerate()
        .map(|(index, status)| VerifierPolicyInput {
            sort_key: CanonicalSortKey::new(format!("{index:04}-theorem-status-{status}")),
            key: PolicyKey::new("theorem-status-dependency"),
            value: PolicyValue::new(status),
        })
        .collect()
}

fn algorithm_site_policy_inputs(
    flow_id: Option<ControlFlowId>,
    flow_site: Option<&ControlFlowObligationSite>,
) -> Vec<VerifierPolicyInput> {
    let Some(site) = flow_site else {
        return Vec::new();
    };
    let mut values = Vec::new();
    if let Some(flow) = flow_id {
        values.push(("flow", flow.index().to_string()));
    }
    values.push(("site-kind", format!("{:?}", site.kind)));
    values.push(("ordinal", site.ordinal.to_string()));
    if let Some(statement) = site.statement {
        values.push(("statement", statement.index().to_string()));
    }
    if let Some(block) = site.block {
        values.push(("block", block.index().to_string()));
    }
    if let Some(loop_id) = site.loop_id {
        values.push(("loop", loop_id.index().to_string()));
    }
    if let Some(exit) = site.exit {
        values.push(("exit", exit.index().to_string()));
    }
    if let Some(local) = site.local {
        values.push(("local", local.index().to_string()));
    }
    if let Some(effect) = site.assignment_effect {
        values.push(("assignment-effect", effect.index().to_string()));
    }

    values
        .into_iter()
        .enumerate()
        .map(|(index, (key, value))| VerifierPolicyInput {
            sort_key: CanonicalSortKey::new(format!("{index:04}-algorithm-site-{key}")),
            key: PolicyKey::new(format!("algorithm-site-{key}")),
            value: PolicyValue::new(value),
        })
        .collect()
}

fn context_provenance(seed: &ObligationSeed, formula: CoreFormulaId) -> Vec<VcProvenance> {
    seed.provenance
        .iter()
        .cloned()
        .map(|core| VcProvenance {
            phase: VcProvenancePhase::CoreHandoff,
            key: VcText::new(format!("context-formula-{}", formula.index())),
            core: Some(core),
        })
        .collect()
}

fn generator_provenance(seed: &ObligationSeed, stage_key: &'static str) -> Vec<VcProvenance> {
    let mut provenance = seed
        .provenance
        .iter()
        .cloned()
        .map(|core| VcProvenance {
            phase: VcProvenancePhase::CoreHandoff,
            key: VcText::new(format!("{:?}", seed.kind)),
            core: Some(core),
        })
        .collect::<Vec<_>>();
    provenance.push(VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: VcText::new(stage_key),
        core: None,
    });
    provenance
}

fn generator_stage_key(kind: &VcKind) -> &'static str {
    if matches!(
        kind,
        VcKind::AlgorithmPrecondition
            | VcKind::AlgorithmPostcondition
            | VcKind::CallPrecondition
            | VcKind::AlgorithmAssertion
            | VcKind::LoopInvariant { .. }
            | VcKind::RangeLoop { .. }
            | VcKind::CollectionLoop { .. }
            | VcKind::Termination
            | VcKind::PartialTermination
            | VcKind::GhostErasureSafety
    ) {
        "task-7-algorithm-candidate"
    } else {
        "task-6-core-candidate"
    }
}

struct AnchorForSeedInput<'a> {
    schema_version: &'a GenerationSchemaVersion,
    seed: &'a ObligationSeed,
    kind: &'a VcKind,
    owner: AnchorOwner,
    label: Option<AnchorLabel>,
    source: &'a CoreSourceRef,
    goal: VcFormulaRef,
    local_context: &'a LocalContext,
}

fn anchor_for_seed(input: AnchorForSeedInput<'_>) -> crate::vc_ir::ObligationAnchor {
    let AnchorForSeedInput {
        schema_version,
        seed,
        kind,
        owner,
        label,
        source,
        goal,
        local_context,
    } = input;
    let anchor_provenance = source_provenance(seed, source);
    let source_shape_hash =
        source_shape_hash_marker(&owner, kind, seed, label.as_ref(), &anchor_provenance);
    let canonical_goal_hash = canonical_goal_hash_marker(goal);
    let canonical_context_hash = local_context_hash_marker(local_context);
    let mut missing = Vec::new();
    if anchor_provenance.is_empty() {
        missing.push(AnchorIngredient::SourceProvenance);
    }
    for (ingredient, marker) in [
        (AnchorIngredient::SourceShapeHash, &source_shape_hash),
        (AnchorIngredient::CanonicalGoalHash, &canonical_goal_hash),
        (
            AnchorIngredient::CanonicalContextHash,
            &canonical_context_hash,
        ),
    ] {
        if !marker.is_available() {
            missing.push(ingredient);
        }
    }
    missing.sort();

    let completeness = if missing.is_empty() {
        AnchorCompleteness::Complete
    } else {
        AnchorCompleteness::Incomplete { missing }
    };

    crate::vc_ir::ObligationAnchor {
        owner,
        kind: kind.clone(),
        local_path: seed.local_path.clone(),
        label,
        semantic_origin: seed.semantic_origin.clone(),
        source_range: source_range(source),
        provenance: anchor_provenance,
        source_shape_hash,
        canonical_goal_hash,
        canonical_context_hash,
        generation_schema_version: schema_version.clone(),
        completeness,
    }
}

fn source_provenance(seed: &ObligationSeed, source: &CoreSourceRef) -> Vec<VcProvenance> {
    seed.provenance
        .iter()
        .chain(source.provenance.iter())
        .cloned()
        .map(|core| VcProvenance {
            phase: VcProvenancePhase::CoreHandoff,
            key: VcText::new("source-provenance"),
            core: Some(core),
        })
        .collect()
}

fn source_shape_hash_marker(
    owner: &AnchorOwner,
    kind: &VcKind,
    seed: &ObligationSeed,
    label: Option<&AnchorLabel>,
    provenance: &[VcProvenance],
) -> crate::vc_ir::HashMarker {
    let mut payload = String::from("source-shape-hash-v1\n");
    writeln!(
        &mut payload,
        "owner: {}",
        stable_anchor_owner_payload(owner)
    )
    .expect("write string");
    writeln!(&mut payload, "kind: {kind:?}").expect("write string");
    writeln!(&mut payload, "local-path: {:?}", seed.local_path).expect("write string");
    writeln!(&mut payload, "label: {label:?}").expect("write string");
    writeln!(&mut payload, "semantic-origin: {:?}", seed.semantic_origin).expect("write string");
    writeln!(&mut payload, "provenance: {provenance:?}").expect("write string");
    hash_marker_for_payload("mizar-vc-source-shape", &payload)
}

fn stable_anchor_owner_payload(owner: &AnchorOwner) -> String {
    match owner {
        AnchorOwner::Theorem(_) => "theorem".to_owned(),
        AnchorOwner::Definition(_) => "definition".to_owned(),
        AnchorOwner::Registration(_) => "registration".to_owned(),
        AnchorOwner::GeneratedSymbol(_) => "generated-symbol".to_owned(),
        AnchorOwner::Algorithm(_) => "algorithm".to_owned(),
        AnchorOwner::ProofBlock(_) => "proof-block".to_owned(),
        AnchorOwner::CheckerOrigin(origin) => format!("checker-origin:{}", origin.as_str()),
    }
}

fn source_range(source: &CoreSourceRef) -> Option<SourceRange> {
    match &source.anchor {
        CoreSourceAnchor::SourceRange(range) => Some(*range),
        CoreSourceAnchor::GeneratedFrom(_) => None,
        _ => None,
    }
}

fn related_sources(row_source: &CoreSourceRef, seed_source: &CoreSourceRef) -> Vec<CoreSourceRef> {
    if row_source == seed_source {
        Vec::new()
    } else {
        vec![seed_source.clone()]
    }
}

fn owner_for_kind(
    kind: &VcKind,
    seed: &ObligationSeed,
    flow_algorithm: Option<CoreAlgorithmId>,
) -> AnchorOwner {
    match kind {
        VcKind::TheoremProofStep | VcKind::TerminalProofGoal => AnchorOwner::Theorem(seed.owner),
        VcKind::DefinitionCorrectness => AnchorOwner::Definition(seed.owner),
        VcKind::RegistrationStyleCorrectness { .. } => AnchorOwner::Registration(seed.owner),
        VcKind::AlgorithmPrecondition
        | VcKind::AlgorithmPostcondition
        | VcKind::CallPrecondition
        | VcKind::AlgorithmAssertion
        | VcKind::LoopInvariant { .. }
        | VcKind::RangeLoop { .. }
        | VcKind::CollectionLoop { .. }
        | VcKind::Termination
        | VcKind::PartialTermination
        | VcKind::GhostErasureSafety => flow_algorithm.map_or_else(
            || AnchorOwner::CheckerOrigin(VcText::new(format!("{:?}", seed.kind))),
            AnchorOwner::Algorithm,
        ),
        VcKind::CheckerInitial => AnchorOwner::CheckerOrigin(VcText::new(format!(
            "{}:{:?}",
            seed.semantic_origin.as_str(),
            seed.kind
        ))),
        VcKind::GeneratedNonEmptiness
        | VcKind::GeneratedSethood
        | VcKind::FraenkelMembershipAxiom => AnchorOwner::GeneratedSymbol(seed.owner),
        _ => AnchorOwner::CheckerOrigin(VcText::new(format!("{:?}", seed.kind))),
    }
}

fn candidate_sort_key(
    schema_version: &GenerationSchemaVersion,
    module: &VcModuleRef,
    handoff: ObligationHandoffId,
    seed: &ObligationSeed,
    kind: &VcKind,
) -> CanonicalSortKey {
    CanonicalSortKey::new(format!(
        "module={};schema={};owner={};seed-key={:?};source={:?};core-provenance={:?};expansion=000000;handoff={:08};kind={:?}",
        module.as_str(),
        schema_version.as_str(),
        seed.owner.index(),
        seed.canonical_key(),
        seed.source,
        seed.provenance,
        handoff.index(),
        kind
    ))
}

fn boolean_source_package(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
) -> Result<
    (
        mizar_build::planner::CargoPackageKey,
        mizar_build::planner::CargoPackage,
    ),
    String,
> {
    let invalid = || "boolean.invalid_cargo_selection".to_owned();
    let context = source.source_context().ok_or_else(invalid)?;
    let workspace = context
        .file_path
        .ancestors()
        .find(|path| path.join("Cargo.toml").is_file() && path.join("Cargo.lock").is_file())
        .ok_or_else(invalid)?;
    let packages = mizar_build::planner::read_cargo_workspace(
        &mizar_session::WorkspaceRoot::new(workspace.to_str().ok_or_else(invalid)?),
        &env!("CARGO_PKG_VERSION").parse().map_err(|_| invalid())?,
    )
    .map_err(|_| invalid())?;
    let (key, package) = packages
        .into_iter()
        .find(|(_, package)| package.package_id == context.package_id)
        .ok_or_else(invalid)?;
    if source.module().package() != &context.package_id
        || source.module().path() != &context.module_path
        || package.edition != context.edition
        || !package.files.iter().any(|file| {
            file.normalized_path == context.normalized_path.as_str()
                && package.root.join(&file.normalized_path) == context.file_path
                && file
                    .source_relative_path
                    .strip_suffix(".miz")
                    .is_some_and(|stem| stem.replace('/', ".") == context.module_path.as_str())
        })
    {
        return Err(invalid());
    }
    Ok((key, package))
}

/// Admitted original Boolean declarations, retaining their selected source identity.
#[derive(Debug)]
pub struct BooleanFoundation {
    package: mizar_build::planner::CargoPackageKey,
    source: mizar_resolve::resolved_ast::SurfaceResolvedArena,
    symbols: mizar_resolve::env::SymbolEnv,
    mode: mizar_resolve::resolved_ast::SymbolId,
    ordinals: mizar_kernel::checker::TgFiniteOrdinals,
}

impl BooleanFoundation {
    pub fn mode(&self) -> &mizar_resolve::resolved_ast::SymbolId {
        &self.mode
    }
    pub fn symbols(&self) -> &mizar_resolve::env::SymbolEnv {
        &self.symbols
    }
}

/// Checks the selected original definition, existence citation and mode in order.
pub fn check_source_boolean_foundation(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    selected_module: &mizar_resolve::resolved_ast::ModuleId,
    member: mizar_resolve::resolved_ast::TgDeclarationIdentity,
) -> Result<BooleanFoundation, String> {
    use mizar_checker::typed_ast::{TypedNode, TypedNodeId};
    let invalid = || "boolean.invalid_foundation_source".to_owned();
    let context = source.source_context().ok_or_else(invalid)?;
    let (package, _) = boolean_source_package(source)?;
    // This is the unchanged Base-owned graph: exact bytes authenticate body,
    // binder freshness, ordinary guards, citation, declaration order and exports.
    let original = "definition\n  let x be object;\n  attr TruthValueDef: x is truth_value means x = 0 or x = 1;\nend;\n\nregistration\n  cluster TruthValueExists: truth_value object;\n  existence by TruthValueDef;\nend;\n\ndefinition\n  mode BooleanDef: Boolean is truth_value object;\nend;\n";
    if package.name != "base"
        || source.module() != selected_module
        || source.module().path().as_str() != "boolean"
        || &context.package_id != selected_module.package()
        || context.module_path.as_str() != "boolean"
        || context.edition.as_str() != "2026"
        || context.source_text.as_ref() != original
        || std::fs::read(&context.file_path).ok().as_deref() != Some(original.as_bytes())
        || typed.len() != source.arena().len()
        || typed.root() != Some(TypedNodeId::new(source.arena().root().index()))
    {
        return Err(invalid());
    }
    mizar_resolve::symbols::validate_source_symbol_env(source, symbols).map_err(|_| invalid())?;
    for (id, node) in source.arena().iter() {
        let expected = TypedNode::new(format!("{:?}", node.kind()), node.origin().anchor().clone())
            .with_resolved_node(id)
            .with_children(
                node.children()
                    .iter()
                    .map(|id| TypedNodeId::new(id.index()))
                    .collect(),
            );
        if typed.node(TypedNodeId::new(id.index())) != Some(&expected) {
            return Err(invalid());
        }
    }
    // Numerals precede the fresh attribute; its body mentions neither itself nor
    // the later registration/mode. Existence uses the already derived 0 witness.
    let (_, interface) = mizar_resolve::resolved_ast::builtin_tg_interface().ok_or_else(invalid)?;
    if Some(member)
        != mizar_resolve::resolved_ast::TgDeclarationIdentity::from_builtin(
            "2026", interface, "core", "in",
        )
    {
        return Err(invalid());
    }
    let ordinals =
        mizar_kernel::checker::check_tg_finite_ordinals(interface).ok_or_else(invalid)?;
    if ordinals.numeral("0") != Some(0)
        || ordinals.numeral("1") != Some(1)
        || ordinals.equals(0, 1) != Some(false)
        || ordinals.equals(0, 0) != Some(true)
    {
        return Err(invalid());
    }
    let mut modes = symbols
        .symbols()
        .iter()
        .filter(|s| s.kind() == mizar_resolve::env::SymbolKind::Mode);
    let mode = modes.next().ok_or_else(invalid)?;
    if modes.next().is_some()
        || mode.primary_spelling() != "Boolean"
        || mode.symbol().module() != selected_module
        || mode.visibility() != mizar_resolve::env::Visibility::Public
    {
        return Err(invalid());
    }
    Ok(BooleanFoundation {
        package,
        source: source.clone(),
        symbols: symbols.clone(),
        mode: mode.symbol().clone(),
        ordinals,
    })
}

/// Checked E2/E4 for both foundation values, tied to the original source/Core/CFG.
#[derive(Debug)]
pub struct BooleanAlgorithmValidation<'a> {
    source: &'a mizar_resolve::resolved_ast::SurfaceResolvedArena,
    core: &'a mizar_core::core_ir::CoreIr,
    flow: &'a ControlFlowOutput,
    foundation: &'a BooleanFoundation,
    snapshot: BuildSnapshotId,
    paths: [mizar_kernel::computation::BooleanPath; 2],
    dependencies: Vec<&'a BooleanAlgorithmValidation<'a>>,
    imports: Option<&'a mizar_resolve::imports::ModuleResolver>,
    assumptions: Vec<SourceRange>,
    theorems: Vec<mizar_checker::type_checker::BooleanTheorem>,
    vcs: VcSet,
    spelling: String,
    packages: [mizar_build::planner::CargoPackage; 2],
    inputs: [Option<mizar_session::Hash>; 2],
}

impl BooleanAlgorithmValidation<'_> {
    /// The authenticated body and public spelling. A termination label is not a name.
    pub fn program(&self) -> (&mizar_core::core_ir::CoreIr, &ControlFlowOutput, &str) {
        (self.core, self.flow, &self.spelling)
    }

    /// Validated dependencies including ghost calls, children first.
    pub fn dependencies(&self) -> &[&Self] {
        &self.dependencies
    }

    /// Recheck both original files and locked inputs without invoking the client's Cargo.
    /// The identity binds the exact declaration, contracts and foundation in this snapshot.
    pub fn runtime_context(
        &self,
    ) -> Option<(&mizar_build::planner::CargoPackage, mizar_session::Hash)> {
        let (package, root) = self.local_context()?;
        if self.dependencies.is_empty() {
            return Some((package, root));
        }
        let mut hash = mizar_session::domain_hasher("mizar-vc/boolean-program/v1");
        hash.update(root.as_bytes());
        for dep in &self.dependencies {
            hash.update(dep.local_context()?.1.as_bytes());
        }
        Some((
            package,
            mizar_session::Hash::from_bytes(*hash.finalize().as_bytes()),
        ))
    }

    fn local_context(&self) -> Option<(&mizar_build::planner::CargoPackage, mizar_session::Hash)> {
        let mut hash = mizar_session::domain_hasher("mizar-vc/boolean-runtime/v1");
        hash.update(self.snapshot.fingerprint().as_bytes());
        if let Some(imports) = self.imports {
            hash.update(imports.current_interface(self.snapshot)?.as_bytes());
        }
        for (i, source) in [self.source, &self.foundation.source]
            .into_iter()
            .enumerate()
        {
            let unit = source.source_context()?;
            let package = &self.packages[i];
            let manifest = self.inputs[i]?;
            if mizar_build::planner::default_runtime_hash(&package.root, Some(package))? != manifest
                || !unit.file_path.symlink_metadata().ok()?.is_file()
                || unit.file_path.canonicalize().ok()? != unit.file_path
                || std::fs::read(&unit.file_path).ok()? != unit.source_text.as_bytes()
            {
                return None;
            }
            hash.update(manifest.as_bytes());
            for value in [
                unit.package_id.as_str(),
                unit.module_path.as_str(),
                unit.edition.as_str(),
                &unit.source_text,
            ] {
                hash.update(mizar_session::hash_text(value).as_bytes());
            }
        }
        Some((
            &self.packages[0],
            mizar_session::Hash::from_bytes(*hash.finalize().as_bytes()),
        ))
    }

    /// The quantified guarded contract of §20.13.2 in this original Core.
    /// The universal binder and all requires restrict the domain. One
    /// existential binder carries its complete guard and every conjunct.
    #[allow(clippy::type_complexity)]
    // reason: Keep the original binders and formula IDs together without a parallel theorem type.
    pub fn bind_terminating_label(
        &self,
        importer: &mizar_resolve::imports::ModuleResolver,
        site: mizar_resolve::resolved_ast::ResolvedNodeId,
    ) -> Result<
        [(
            crate::vc_ir::QuantifierKind,
            &mizar_core::core_ir::CoreBinder,
            &[CoreFormulaId],
        ); 2],
        String,
    > {
        use crate::vc_ir::QuantifierKind::{Exists, Forall};
        let target = importer.imported_algorithm_label(site)?;
        let (_, row) = self
            .core
            .algorithms()
            .iter()
            .next()
            .ok_or("boolean.label_target")?;
        if target.symbol() != &row.symbol
            || !row.declared_terminating
            || !self.assumptions.is_empty()
        {
            return Err("boolean.label_target".into());
        }
        if importer.current_interface(self.snapshot).is_none() || self.runtime_context().is_none() {
            return Err("boolean.stale_import".into());
        }
        let (source, _) = importer
            .source(row.symbol.module())
            .ok_or("boolean.label_target")?;
        if source
            .source_context()
            .map(|u| (&u.file_path, &u.source_text))
            != self
                .source
                .source_context()
                .map(|u| (&u.file_path, &u.source_text))
        {
            return Err("boolean.label_target".into());
        }
        Ok([
            (Forall, &row.params[0], &row.contracts.requires),
            (
                Exists,
                row.result.as_ref().ok_or("boolean.guard")?,
                &row.contracts.ensures,
            ),
        ])
    }

    /// Only normal exits have a result. An excluded input has no initial path.
    pub fn admits(&self, input: bool) -> bool {
        !self.paths[usize::from(input)].1.is_empty()
    }

    /// Original unsafe clauses, never used to discharge ordinary obligations.
    pub fn assumptions(&self) -> &[SourceRange] {
        &self.assumptions
    }

    pub const fn results(&self) -> [Option<u8>; 2] {
        [self.paths[0].0, self.paths[1].0]
    }

    /// Only projections from this validation's original source can supply proof targets.
    pub fn boolean_theorems(&self) -> &[mizar_checker::type_checker::BooleanTheorem] {
        &self.theorems
    }

    pub fn source(&self) -> &mizar_resolve::resolved_ast::SurfaceResolvedArena {
        self.source
    }

    /// Conservative definition and TG basis used by both literal guards.
    pub fn boolean_basis(&self) -> (&mizar_resolve::resolved_ast::SymbolId, mizar_session::Hash) {
        (
            &self.foundation.mode,
            self.foundation.ordinals.interface_digest(),
        )
    }

    /// Evaluate a closed primitive goal only at an explicit primitive reference.
    pub fn check_boolean_primitive(&self, theorem: usize) -> Result<(), String> {
        let claim = self.theorems.get(theorem).ok_or("computation.targets")?;
        let [left, right] = claim.goal.map(u8::from);
        if claim.primitives.is_empty() || self.foundation.ordinals.equals(left, right) != Some(true)
        {
            return Err("computation.primitive_equality".into());
        }
        Ok(())
    }

    /// Attach a reported result to candidate steps. No evidence authority.
    pub fn derivation(
        &self,
        call: &mizar_checker::type_checker::BooleanApplication,
        result: bool,
    ) -> Result<mizar_kernel::computation::BooleanDerivation, String> {
        Ok(mizar_kernel::computation::BooleanDerivation {
            rule: 1,
            context: self.runtime_context().ok_or("e5.stale_source")?.1,
            site: call.site,
            input: call.input,
            path: self.paths[usize::from(call.input)].1.clone(),
            calls: self.paths[usize::from(call.input)].2.clone(),
            result,
        })
    }

    /// Reconstruct an exact return against the authenticated source application.
    pub fn import_boolean_clause(
        &self,
        theorem: usize,
        application: usize,
        record: &mizar_kernel::computation::BooleanDerivation,
    ) -> Result<mizar_kernel::computation::BooleanClause, String> {
        if !self.assumptions.is_empty() {
            return Err("e5.assumption".into());
        }
        let call = self
            .theorems
            .get(theorem)
            .and_then(|t| t.calls.get(application))
            .ok_or("e5.occurrence")?;
        let context = self.runtime_context().ok_or("e5.stale_source")?.1;
        mizar_kernel::computation::check_boolean_return(
            self.core,
            self.flow,
            &format!("mode:{:?}", self.foundation.mode),
            &self.foundation.ordinals,
            (context, call.site, call.input),
            &self
                .dependencies
                .iter()
                .map(|d| (d.core, d.flow))
                .collect::<Vec<_>>(),
            record,
        )
        .map_err(str::to_owned)
    }
    pub const fn vcs(&self) -> &VcSet {
        &self.vcs
    }
    pub fn matches(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        core: &mizar_core::core_ir::CoreIr,
        flow: &ControlFlowOutput,
        snapshot: BuildSnapshotId,
        vcs: &VcSet,
    ) -> bool {
        source == self.source
            && core == self.core
            && flow == self.flow
            && snapshot == self.snapshot
            && vcs == &self.vcs
            && self.foundation.source.source_context().is_some()
    }
}

/// Authenticates the real lowering and shared flow before bounded Kernel checking.
pub fn check_source_boolean_algorithm<'a>(
    source: &'a mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    foundation: &'a BooleanFoundation,
    core: &'a mizar_core::core_ir::CoreIr,
    flow: &'a ControlFlowOutput,
    snapshot: BuildSnapshotId,
) -> Result<BooleanAlgorithmValidation<'a>, String> {
    check_boolean_program(
        (source, typed, symbols),
        foundation,
        core,
        flow,
        snapshot,
        None,
        &[],
    )
}

/// Join the importing source and actual checked bodies by original SymbolId.
pub fn check_importing_boolean_algorithm<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    typed: &mizar_checker::typed_ast::TypedArena,
    foundation: &'a BooleanFoundation,
    core: &'a mizar_core::core_ir::CoreIr,
    flow: &'a ControlFlowOutput,
    snapshot: BuildSnapshotId,
    available: &[&'a BooleanAlgorithmValidation<'a>],
) -> Result<BooleanAlgorithmValidation<'a>, String> {
    let (source, symbols) = resolver
        .source(resolver.entry())
        .ok_or("boolean.missing_entry")?;
    check_boolean_program(
        (source, typed, symbols),
        foundation,
        core,
        flow,
        snapshot,
        Some(resolver),
        available,
    )
}

fn check_boolean_program<'a>(
    (source, typed, symbols): (
        &'a mizar_resolve::resolved_ast::SurfaceResolvedArena,
        &mizar_checker::typed_ast::TypedArena,
        &mizar_resolve::env::SymbolEnv,
    ),
    foundation: &'a BooleanFoundation,
    core: &'a mizar_core::core_ir::CoreIr,
    flow: &'a ControlFlowOutput,
    snapshot: BuildSnapshotId,
    imports: Option<&'a mizar_resolve::imports::ModuleResolver>,
    available: &[&'a BooleanAlgorithmValidation<'a>],
) -> Result<BooleanAlgorithmValidation<'a>, String> {
    let invalid = || "boolean.invalid_algorithm_association".to_owned();
    let context = source.source_context().ok_or_else(invalid)?;
    let library = foundation.source.source_context().ok_or_else(invalid)?;
    // Bracket both Cargo queries. Neither query nor the later Kernel work may
    // replace the inputs against which the runtime rechecks the selected policy.
    let inputs = [context, library].map(|unit| {
        let depth = std::path::Path::new(unit.normalized_path.as_str())
            .components()
            .count();
        let root = unit.file_path.ancestors().nth(depth)?;
        mizar_build::planner::default_runtime_hash(root, None)
    });
    let (_, client_package) = boolean_source_package(source)?;
    let (library_package, base_package) = boolean_source_package(&foundation.source)?;
    if client_package.dependencies.get("base") != Some(&foundation.package)
        || library_package != foundation.package
        || std::fs::read(&library.file_path).ok().as_deref() != Some(library.source_text.as_bytes())
        || context.edition.as_str() != "2026"
        || std::fs::read(&context.file_path).ok().as_deref() != Some(context.source_text.as_bytes())
    {
        return Err(invalid());
    }
    let check = if let Some(resolver) = imports {
        if resolver.current_interface(snapshot).is_none() {
            return Err("boolean.stale_import".into());
        }
        mizar_checker::type_checker::check_importing_boolean_algorithm_types(
            resolver,
            typed,
            &foundation.symbols,
            &foundation.mode,
        )?
    } else {
        mizar_checker::type_checker::check_source_boolean_algorithm_types(
            source,
            typed,
            symbols,
            &foundation.symbols,
            &foundation.mode,
        )?
    };
    let replay = mizar_core::elaborator::lower_source_algorithms(&check)?;
    if replay != *core {
        return Err(invalid());
    }
    let mut dependencies = Vec::new();
    let mut seen = BTreeSet::new();
    for (_, term) in core.terms().iter() {
        let mizar_core::core_ir::CoreTermKind::Apply { functor, .. } = &term.kind else {
            continue;
        };
        let mut matches = available.iter().copied().filter(|child| {
            child
                .core
                .algorithms()
                .iter()
                .any(|(_, a)| &a.symbol == functor)
        });
        let child = matches.next().ok_or("boolean.missing_child")?;
        if matches.next().is_some() {
            return Err("boolean.ambiguous_child".into());
        }
        for dep in child.dependencies.iter().copied().chain([child]) {
            let (original, _) = imports
                .and_then(|r| r.source(dep.source.module()))
                .ok_or("boolean.foreign_child")?;
            let loaded = original.source_context().ok_or_else(invalid)?;
            let actual = dep.source.source_context().ok_or_else(invalid)?;
            if loaded.file_path != actual.file_path
                || loaded.source_text != actual.source_text
                || dep.snapshot != snapshot
                || dep.foundation.mode != foundation.mode
                || dep.local_context().is_none()
            {
                return Err("boolean.foreign_child".into());
            }
            if !dep.assumptions.is_empty() {
                return Err("boolean.child_assumption".into());
            }
            if seen.insert(dep.source.module()) {
                dependencies.push(dep);
            }
        }
    }
    // The Kernel independently rebuilds and compares the entire CFG, including
    // assignment effects and joined contexts, before we consume any flow site.
    let checked = mizar_kernel::computation::boolean_program_paths(
        core,
        flow,
        &format!("mode:{:?}", foundation.mode),
        &foundation.ordinals,
        &dependencies
            .iter()
            .map(|d| (d.core, d.flow))
            .collect::<Vec<_>>(),
    )?;
    let mut assumptions = Vec::new();
    for (_, node) in typed.iter() {
        if (node.kind.as_str() == "AlgorithmEnsuresClause"
            && node
                .children
                .get(1)
                .and_then(|id| typed.node(*id))
                .is_some_and(|n| n.kind.as_str() != "FormulaExpression"))
            || (node.kind.as_str() == "AlgorithmTerminationClause" && node.children.len() == 2)
        {
            let mizar_session::SourceAnchor::Range(range) = node.anchor else {
                return Err(invalid());
            };
            assumptions.push(range);
        }
    }
    let generation = GenerationSchemaVersion::new("boolean-source-v1");
    let schema = VcSchemaVersion::new("boolean-vc-v1");
    let vcs = boolean_algorithm_requests(core, flow, snapshot, &generation, &schema)?;
    let packages = [client_package, base_package];
    Ok(BooleanAlgorithmValidation {
        spelling: symbols
            .symbols()
            .get(&check.algorithm().1)
            .ok_or_else(invalid)?
            .primary_spelling()
            .to_owned(),
        inputs,
        packages,
        source,
        core,
        flow,
        foundation,
        snapshot,
        paths: checked,
        dependencies,
        imports,
        assumptions,
        theorems: check.boolean_theorems().to_vec(),
        vcs,
    })
}

fn boolean_algorithm_requests(
    core: &mizar_core::core_ir::CoreIr,
    flow: &ControlFlowOutput,
    snapshot: BuildSnapshotId,
    generation: &GenerationSchemaVersion,
    schema: &VcSchemaVersion,
) -> Result<VcSet, String> {
    use crate::vc_ir::{
        QuantifierKind, VcGeneratedFormula, VcGeneratedFormulaId, VcGeneratedFormulaKind,
        VcGeneratedFormulaShape as Shape, VcProgramValue,
    };
    let invalid = || "boolean.invalid_vc_request".to_owned();
    let raw = generate_source_theorem_vcs(core, snapshot, generation, schema)?;
    let (algorithm, row) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let parameter = row.params.first().ok_or_else(invalid)?;
    let result = row.result.as_ref().ok_or_else(invalid)?;
    let input_guard = parameter.ty_guard.ok_or_else(invalid)?;
    let result_guard = result.ty_guard.ok_or_else(invalid)?;
    let flow_id = *flow.flow_map.get(&algorithm).ok_or_else(invalid)?;
    let handoff = mizar_core::control_flow::build_obligation_seed_handoff(core, flow);
    let mut vcs = raw.vcs().to_vec();
    if vcs.iter().any(|vc| {
        !matches!(
            vc.kind,
            VcKind::AlgorithmPrecondition | VcKind::AlgorithmPostcondition
        )
    }) {
        return Err(invalid());
    }
    let provenance = vec![VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: "boolean-source-e2-e4-v1".into(),
        core: None,
    }];
    let mut formulas = raw.generated_formulas().to_vec();
    let mut emit = |shape| {
        let id = VcGeneratedFormulaId::new(formulas.len());
        formulas.push(VcGeneratedFormula {
            id,
            kind: VcGeneratedFormulaKind::SplitGoal,
            shape,
            provenance: provenance.clone(),
        });
        VcFormulaRef::Generated(id)
    };
    let input = VcProgramValue {
        var: parameter.var,
        definition: None,
    };
    let output = VcProgramValue {
        var: result.var,
        definition: None,
    };
    let domain = if row.contracts.requires.is_empty() {
        VcFormulaRef::Core(input_guard)
    } else {
        emit(Shape::And(
            std::iter::once(input_guard)
                .chain(row.contracts.requires.iter().copied())
                .map(VcFormulaRef::Core)
                .collect(),
        ))
    };
    for vc in &mut vcs {
        // The open call-site obligations are not claims of unconditional truth.
        if vc.kind == VcKind::AlgorithmPrecondition {
            continue;
        }
        let entry = handoff.entries.get(vc.seed.handoff).ok_or_else(invalid)?;
        let statement = entry
            .flow_site
            .as_ref()
            .and_then(|site| site.statement)
            .ok_or_else(invalid)?;
        let returns = emit(Shape::AlgorithmReturns {
            algorithm,
            flow: flow_id,
            statement,
            input,
            result: output,
        });
        let processed = emit(Shape::And(vec![VcFormulaRef::Core(result_guard), vc.goal]));
        let implication = emit(Shape::Implies {
            premise: returns,
            conclusion: processed,
        });
        vc.local_context = LocalContext::try_new(
            vec![
                ContextEntry {
                    id: ContextEntryId::new(0),
                    sort_key: "boolean-input-guard".into(),
                    kind: ContextEntryKind::CheckerFact,
                    formula: Some(domain),
                    provenance: provenance.clone(),
                },
                ContextEntry {
                    id: ContextEntryId::new(1),
                    sort_key: "boolean-result-binder".into(),
                    kind: ContextEntryKind::BinderDeclaration {
                        var: result.var,
                        role: "result".into(),
                    },
                    formula: None,
                    provenance: provenance.clone(),
                },
            ],
            vc.local_context.policy_inputs().to_vec(),
        )
        .map_err(|error| error.to_string())?;
        vc.premises = vec![PremiseRef::LocalContext(ContextEntryId::new(0))];
        vc.goal = emit(Shape::Quantified {
            kind: QuantifierKind::Forall,
            binders: vec![ContextEntryId::new(1)],
            body: implication,
        });
        vc.anchor = anchor_for_seed(AnchorForSeedInput {
            schema_version: generation,
            seed: &entry.seed,
            kind: &vc.kind,
            owner: AnchorOwner::Algorithm(algorithm),
            label: vc.anchor.label.clone(),
            source: &entry.seed.source,
            goal: vc.goal,
            local_context: &vc.local_context,
        });
    }
    let mut accounting = raw.seed_accounting().to_vec();
    if row.declared_terminating {
        let mut total = vcs
            .iter()
            .find(|vc| vc.kind == VcKind::AlgorithmPostcondition)
            .ok_or_else(invalid)?
            .clone();
        total.id = VcId::new(vcs.len());
        total.kind = VcKind::AlgorithmE4NormalReturn;
        total.goal = emit(Shape::BooleanTotalReturn {
            algorithm,
            flow: flow_id,
            input,
            input_guard,
            result_guard,
        });
        total.local_context = LocalContext::try_new(
            vec![total.local_context.entries()[0].clone()],
            total.local_context.policy_inputs().to_vec(),
        )
        .map_err(|error| error.to_string())?;
        let mut termination = handoff
            .entries
            .iter()
            .filter(|(_, entry)| entry.seed.kind == ObligationSeedKind::AlgorithmTermination);
        let (termination_id, entry) = termination.next().ok_or_else(invalid)?;
        if termination.next().is_some() {
            return Err(invalid());
        }
        total.seed = SeedVcRef {
            handoff: termination_id,
        };
        total.source.primary = entry.seed.source.clone();
        total
            .source
            .related
            .extend([parameter.source.clone(), result.source.clone()]);
        total.anchor = anchor_for_seed(AnchorForSeedInput {
            schema_version: generation,
            seed: &entry.seed,
            kind: &total.kind,
            owner: AnchorOwner::Algorithm(algorithm),
            label: total.anchor.label.clone(),
            source: &entry.seed.source,
            goal: total.goal,
            local_context: &total.local_context,
        });
        let total_id = total.id;
        vcs.push(total);
        accounting
            .iter_mut()
            .find(|row| row.handoff == termination_id)
            .ok_or_else(invalid)?
            .mapping = SeedVcMapping::One { vc: total_id };
    }
    VcSet::try_new(VcSetParts {
        schema_version: schema.clone(),
        snapshot,
        source: core.source_id(),
        module: raw.module().clone(),
        generated_formulas: formulas,
        vcs,
        seed_accounting: accounting,
    })
    .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vc_ir::{ExpandedVcRef, ExpansionSchemaVersion};
    use mizar_core::control_flow::{
        AssertionPlacement, AssertionSite, BasicBlockId, CallSiteTable, ContextFactTable,
        ContractSite, ContractSiteKind, ContractSitePlacement, ControlFlowBlockTable,
        ControlFlowContractSet, ControlFlowDiagnosticTable, ControlFlowExit, ControlFlowExitId,
        ControlFlowExitKind, ControlFlowExitTable, ControlFlowGhostTable, ControlFlowId,
        ControlFlowIr, ControlFlowLocalTable, ControlFlowLoop, ControlFlowLoopTable,
        ControlFlowObligationSite, ControlFlowObligationSiteKind, ControlFlowOutput,
        ControlFlowSourceMap, ControlFlowTable, LocalId, LoopId, LoopInvariantPlacement,
        LoopInvariantSite, ObligationHandoffEntry, ObligationHandoffOrigin, ObligationHandoffTable,
        ProgramContextId, ProgramContextTable,
    };
    use mizar_core::core_ir::{
        CoreAlgorithmId, CoreDefinitionId, CoreDiagnosticId, CoreItemId, CoreLabelRef,
        CoreProvenance, CoreProvenanceKey, CoreProvenancePhase, GeneratedFrom, GeneratedOriginKey,
        GeneratedOriginKind, ObligationSeedId,
    };
    use mizar_resolve::resolved_ast::{FullyQualifiedName, LocalSymbolId, ModuleId, SymbolId};
    use mizar_session::snapshot::{ModulePath, PackageId};
    use mizar_session::{BuildSnapshotId, InMemorySessionIdAllocator, SessionIdAllocator};

    #[test]
    fn state_value_projection_preserves_copies_old_values_and_self_assignment() {
        use crate::vc_ir::VcProgramValue;
        use mizar_core::control_flow::{ControlFlowStatementPlacement, build_control_flow_ir};
        use mizar_core::core_ir::*;
        let source_id = sample_source_id();
        let module = ModuleId::new(PackageId::new("state"), ModulePath::new("values"));
        let symbol = SymbolId::new(
            module.clone(),
            LocalSymbolId::new("f"),
            FullyQualifiedName::new("state::values::f"),
        );
        let source = CoreSourceRef::direct(SourceRange {
            source_id,
            start: 0,
            end: 100,
        });
        let binder = |var, role: &str| CoreBinder {
            var: CoreVarId::new(var),
            role: role.into(),
            ty_guard: None,
            source_name: None,
            source: source.clone(),
        };
        let mut items = CoreItemTable::new();
        let item = items.insert(CoreItem::new(
            symbol.clone(),
            CoreItemKind::Algorithm,
            "public",
            source.clone(),
        ));
        let mut terms = CoreTermTable::new();
        let [a, b, x, saved, y] = std::array::from_fn(|var| {
            terms.insert(CoreTerm::new(
                CoreTermKind::Var(CoreVarId::new(var)),
                source.clone(),
            ))
        });
        let mut formulas = CoreFormulaTable::new();
        let first = formulas.insert(CoreFormula::new(
            CoreFormulaKind::Equals { left: x, right: b },
            source.clone(),
        ));
        let second = formulas.insert(CoreFormula::new(
            CoreFormulaKind::Equals {
                left: saved,
                right: a,
            },
            source.clone(),
        ));
        let mut statements = CoreAlgorithmStmtTable::new();
        for kind in [
            CoreAlgorithmStmtKind::Let {
                binder: binder(2, "local:var"),
                value: Some(a),
                ghost: false,
            },
            CoreAlgorithmStmtKind::Let {
                binder: binder(3, "local:const"),
                value: Some(x),
                ghost: false,
            },
            CoreAlgorithmStmtKind::Assert { formula: first },
            CoreAlgorithmStmtKind::AssignLocal {
                target: CoreVarId::new(2),
                value: b,
            },
            CoreAlgorithmStmtKind::Snapshot {
                name: "after_b".into(),
                captures: (0..4).map(CoreVarId::new).collect(),
            },
            CoreAlgorithmStmtKind::Let {
                binder: binder(4, "local:var"),
                value: Some(x),
                ghost: false,
            },
            CoreAlgorithmStmtKind::AssignLocal {
                target: CoreVarId::new(2),
                value: x,
            },
            CoreAlgorithmStmtKind::Assert { formula: second },
            CoreAlgorithmStmtKind::AssignLocal {
                target: CoreVarId::new(2),
                value: saved,
            },
            CoreAlgorithmStmtKind::Snapshot {
                name: "after_saved".into(),
                captures: (0..5).map(CoreVarId::new).collect(),
            },
            CoreAlgorithmStmtKind::Return(Some(x)),
        ] {
            statements.insert(CoreAlgorithmStmt {
                owner: CoreAlgorithmId::new(0),
                kind,
                source: source.clone(),
                diagnostics: vec![],
            });
        }
        let mut algorithms = CoreAlgorithmTable::new();
        algorithms.insert(CoreAlgorithm {
            declared_terminating: false,
            item,
            symbol,
            params: vec![binder(0, "parameter"), binder(1, "parameter")],
            result: Some(binder(5, "result")),
            contracts: CoreContractSet::default(),
            statements: statements.iter().map(|(id, _)| id).collect(),
            ghost_effects: vec![],
            source: source.clone(),
            diagnostics: vec![],
        });
        let mut source_map = CoreSourceMap::new();
        source_map.item_sources.insert(item, source.clone());
        for (id, term) in terms.iter() {
            source_map.term_sources.insert(id, term.source.clone());
        }
        for (id, formula) in formulas.iter() {
            source_map
                .formula_sources
                .insert(id, formula.source.clone());
        }
        for (id, statement) in statements.iter() {
            source_map
                .algorithm_sources
                .insert(id, statement.source.clone());
        }
        let core = CoreIr::try_new(CoreIrParts {
            source_id,
            module_id: module,
            items,
            terms,
            formulas,
            algorithms,
            algorithm_statements: statements,
            source_map,
            definitions: Default::default(),
            proofs: Default::default(),
            proof_nodes: Default::default(),
            generated: Default::default(),
            obligation_seeds: Default::default(),
            diagnostics: Default::default(),
        })
        .unwrap();
        let v = |var: usize, definition: Option<usize>| VcProgramValue {
            var: CoreVarId::new(var),
            definition: definition.map(CoreAlgorithmStmtId::new),
        };
        let mut values = BTreeMap::from([
            (CoreVarId::new(0), v(0, None)),
            (CoreVarId::new(1), v(1, None)),
        ]);
        let output = build_control_flow_ir(&core);
        let (_, flow) = output.flows.iter().next().unwrap();
        assert!(flow.diagnostics.is_empty());
        let mut snapshots = Vec::new();
        let mut writes = Vec::new();
        let mut assertions = Vec::new();
        for (id, statement) in core.algorithm_statements().iter() {
            match &statement.kind {
                CoreAlgorithmStmtKind::Let {
                    binder,
                    value: Some(value),
                    ..
                } => {
                    let rhs =
                        source_program_value(&core, *value, &mut values, Some((binder.var, id)))
                            .unwrap();
                    writes.push((values[&binder.var], rhs));
                }
                CoreAlgorithmStmtKind::AssignLocal { target, value } => {
                    let rhs = source_program_value(&core, *value, &mut values, Some((*target, id)))
                        .unwrap();
                    writes.push((values[target], rhs));
                }
                CoreAlgorithmStmtKind::Assert { formula } => {
                    let CoreFormulaKind::Equals { left, right } =
                        core.formulas().get(*formula).unwrap().kind
                    else {
                        panic!()
                    };
                    assertions.push((
                        source_program_value(&core, left, &mut values, None).unwrap(),
                        source_program_value(&core, right, &mut values, None).unwrap(),
                    ));
                }
                CoreAlgorithmStmtKind::Snapshot { captures, .. } => {
                    let ControlFlowStatementPlacement::Snapshot {
                        context,
                        captures: locals,
                        ..
                    } = &flow.source_map.statement_placements[&id]
                    else {
                        panic!()
                    };
                    let context = flow.contexts.get(*context).unwrap();
                    assert_eq!(
                        *captures,
                        locals
                            .iter()
                            .map(|local| flow.locals.get(*local).unwrap().binder.var)
                            .collect::<Vec<_>>()
                    );
                    assert!(
                        locals
                            .iter()
                            .all(|local| context.definitely_initialized.contains(local))
                    );
                    assert_eq!(
                        context
                            .assignment_effects
                            .iter()
                            .map(|effect| flow.assignment_effects.get(*effect).unwrap().statement)
                            .collect::<Vec<_>>(),
                        writes
                            .iter()
                            .map(|(lhs, _)| lhs.definition.unwrap())
                            .collect::<Vec<_>>()
                    );
                    snapshots.push(captures.iter().map(|var| values[var]).collect::<Vec<_>>());
                }
                CoreAlgorithmStmtKind::Return(Some(term)) => assert_eq!(
                    source_program_value(&core, *term, &mut values, None).unwrap(),
                    v(2, Some(8))
                ),
                _ => panic!(),
            }
        }
        assert_eq!(
            writes,
            vec![
                (v(2, Some(0)), v(0, None)),
                (v(3, Some(1)), v(2, Some(0))),
                (v(2, Some(3)), v(1, None)),
                (v(4, Some(5)), v(2, Some(3))),
                (v(2, Some(6)), v(2, Some(3))),
                (v(2, Some(8)), v(3, Some(1)))
            ]
        );
        assert_eq!(
            assertions,
            vec![(v(2, Some(0)), v(1, None)), (v(3, Some(1)), v(0, None))]
        );
        assert_eq!(
            source_program_value(&core, y, &mut values, None).unwrap(),
            v(4, Some(5))
        );
        assert_eq!(
            snapshots,
            vec![
                vec![v(0, None), v(1, None), v(2, Some(3)), v(3, Some(1))],
                vec![
                    v(0, None),
                    v(1, None),
                    v(2, Some(8)),
                    v(3, Some(1)),
                    v(4, Some(5))
                ],
            ]
        );
        assert_ne!(snapshots[0][2], values[&CoreVarId::new(2)]);
        values.remove(&CoreVarId::new(4));
        assert!(source_program_value(&core, y, &mut values, None).is_err());
    }

    #[test]
    fn generates_task_six_candidates_for_core_seed_families() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(10)),
                    "proof/step/0",
                    "theorem:sample:proof-step:0",
                )
                .with_context(vec![CoreFormulaId::new(1)])
                .with_label("A1")
                .with_core_ref(CoreNodeRef::Definition(CoreDefinitionId::new(0)))
                .with_provenance_key("vc-unfold:transparent")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(15)),
                    "proof/terminal/0",
                    "theorem:sample:terminal",
                )
                .with_provenance_key("vc-proof-goal:terminal")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(5),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::DefinitionCorrectness,
                    Some(CoreFormulaId::new(11)),
                    "definition/existence",
                    "definition:sample:existence",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GeneratedNonEmptiness,
                    Some(CoreFormulaId::new(12)),
                    "generated/non-emptiness/0",
                    "generated:non-emptiness:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(2),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GeneratedSethood,
                    Some(CoreFormulaId::new(13)),
                    "generated/sethood/0",
                    "generated:sethood:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(3),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::FraenkelMembershipAxiom,
                    Some(CoreFormulaId::new(14)),
                    "generated/fraenkel/0",
                    "generated:fraenkel-membership:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(4),
                },
            ),
        ]);

        let set = generate(&handoff);

        assert_eq!(set.no_candidates(), []);
        assert_eq!(
            set.candidates()
                .iter()
                .map(|candidate| &candidate.kind)
                .collect::<Vec<_>>(),
            vec![
                &VcKind::TheoremProofStep,
                &VcKind::TerminalProofGoal,
                &VcKind::DefinitionCorrectness,
                &VcKind::GeneratedNonEmptiness,
                &VcKind::GeneratedSethood,
                &VcKind::FraenkelMembershipAxiom,
            ]
        );
        for candidate in set.candidates() {
            assert!(candidate.anchor.source_shape_hash.is_available());
            assert!(!candidate.anchor.canonical_goal_hash.is_available());
            let AnchorCompleteness::Incomplete { missing } = &candidate.anchor.completeness else {
                panic!("core goal candidates must fail closed until canonical payloads exist");
            };
            assert!(missing.contains(&AnchorIngredient::CanonicalGoalHash));
        }
        let theorem = &set.candidates()[0];
        assert_eq!(
            theorem.local_context.entries()[0].formula,
            Some(VcFormulaRef::Core(CoreFormulaId::new(1)))
        );
        assert!(
            theorem
                .premises
                .contains(&PremiseRef::LocalContext(ContextEntryId::new(0)))
        );
        assert!(theorem.premises.contains(&PremiseRef::LocalLabel {
            label: CoreLabelRef::new("A1")
        }));
        let hint = theorem.proof_hint.as_ref().expect("symbolic proof hint");
        assert_eq!(hint.unfold_requests[0].definition, CoreDefinitionId::new(0));
        assert!(matches!(
            theorem.anchor.completeness,
            AnchorCompleteness::Incomplete { .. }
        ));
        assert!(theorem.anchor.source_shape_hash.is_available());
        assert!(!theorem.anchor.canonical_goal_hash.is_available());
        assert!(!theorem.anchor.canonical_context_hash.is_available());
    }

    #[test]
    fn classifies_explicit_registration_style_payloads() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::DefinitionCorrectness,
                    Some(CoreFormulaId::new(0)),
                    "definition/existence/0",
                    "definition:existence",
                )
                .with_provenance_key("vc-registration-style:registration")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::DefinitionCorrectness,
                    Some(CoreFormulaId::new(1)),
                    "definition/compatibility",
                    "definition:compatibility",
                )
                .with_provenance_key("vc-registration-style:redefinition")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::CheckerInitial,
                    Some(CoreFormulaId::new(2)),
                    "checker/reducibility",
                    "checker:reducibility",
                )
                .with_provenance_key("vc-registration-style:reduction")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(2),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::CheckerInitial,
                    Some(CoreFormulaId::new(3)),
                    "checker/carried/0",
                    "checker:carried",
                )
                .with_provenance_key("vc-registration-style:explicit-core-seed")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(3),
                },
            ),
        ]);

        let set = generate(&handoff);

        assert!(matches!(
            set.candidates()[0].kind,
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::Registration
            }
        ));
        assert!(matches!(
            set.candidates()[1].kind,
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::Redefinition
            }
        ));
        assert!(matches!(
            set.candidates()[2].kind,
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::Reduction
            }
        ));
        assert!(matches!(
            set.candidates()[3].kind,
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::ExplicitCoreSeed
            }
        ));
    }

    #[test]
    fn definition_correctness_families_stay_ordinary_definition_candidates() {
        let source = sample_source_id();
        let families = [
            "existence",
            "uniqueness",
            "coherence",
            "compatibility",
            "consistency",
            "reducibility",
            "sethood",
            "non-emptiness",
        ];
        let handoff = seed_handoff(
            families
                .iter()
                .enumerate()
                .map(|(index, family)| {
                    (
                        obligation_seed(
                            source,
                            ObligationSeedKind::DefinitionCorrectness,
                            Some(CoreFormulaId::new(index)),
                            &format!("definition/{family}"),
                            &format!("definition:sample:{family}"),
                        )
                        .into(),
                        ObligationHandoffOrigin::ExistingCore {
                            seed: ObligationSeedId::new(index),
                        },
                    )
                })
                .collect(),
        );

        let set = generate(&handoff);

        assert_eq!(set.candidates().len(), families.len());
        assert_eq!(set.no_candidates(), []);
        for (candidate, family) in set.candidates().iter().zip(families) {
            assert_eq!(candidate.kind, VcKind::DefinitionCorrectness);
            assert!(candidate.local_path.as_str().contains(family));
            assert!(candidate.semantic_origin.as_str().contains(family));
        }
    }

    #[test]
    fn preserves_explicit_theorem_status_dependency_markers_without_invention() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(0)),
                    "proof/non-clean/open/conditional",
                    "theorem:non-clean:open:conditional",
                )
                .with_provenance_key("vc-theorem-status:non-clean")
                .with_provenance_key("vc-theorem-status:open")
                .with_provenance_key("vc-theorem-status:conditional")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(1)),
                    "proof/clean/assumed",
                    "theorem:clean:assumed",
                )
                .with_provenance_key("vc-theorem-status:clean")
                .with_provenance_key("vc-theorem-status:assumed")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(2)),
                    "proof/plain",
                    "theorem:plain",
                )
                .with_label("registration")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(2),
                },
            ),
        ]);

        let set = generate(&handoff);
        let policy_inputs = set.candidates()[0].local_context.policy_inputs();

        assert_eq!(policy_inputs.len(), 3);
        assert_eq!(policy_inputs[0].value, PolicyValue::new("non-clean"));
        assert_eq!(policy_inputs[1].value, PolicyValue::new("open"));
        assert_eq!(policy_inputs[2].value, PolicyValue::new("conditional"));
        let clean_assumed = set.candidates()[1].local_context.policy_inputs();
        assert_eq!(clean_assumed.len(), 2);
        assert_eq!(clean_assumed[0].value, PolicyValue::new("clean"));
        assert_eq!(clean_assumed[1].value, PolicyValue::new("assumed"));
        assert_eq!(set.candidates()[2].local_context.policy_inputs(), []);
        assert_eq!(set.candidates()[2].kind, VcKind::TheoremProofStep);
    }

    #[test]
    fn local_context_entries_are_canonicalized_before_dense_ids() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(9)),
                "proof/context-order",
                "theorem:context-order",
            )
            .with_context(vec![CoreFormulaId::new(2), CoreFormulaId::new(1)])
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);

        let set = generate(&handoff);
        let entries = set.candidates()[0].local_context.entries();

        assert_eq!(entries[0].id, ContextEntryId::new(0));
        assert_eq!(
            entries[0].formula,
            Some(VcFormulaRef::Core(CoreFormulaId::new(1)))
        );
        assert_eq!(entries[1].id, ContextEntryId::new(1));
        assert_eq!(
            entries[1].formula,
            Some(VcFormulaRef::Core(CoreFormulaId::new(2)))
        );
        assert!(entries[0].sort_key < entries[1].sort_key);
    }

    #[test]
    fn registration_style_labels_alone_do_not_classify_and_deferred_payloads_stay_visible() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::DefinitionCorrectness,
                    Some(CoreFormulaId::new(0)),
                    "definition/coherence",
                    "definition:coherence",
                )
                .with_label("registration")
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::DefinitionCorrectness,
                    Some(CoreFormulaId::new(1)),
                    "registration/coherence/deferred",
                    "registration:coherence:deferred",
                )
                .with_provenance_key("vc-registration-style:registration")
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
        ]);

        let set = generate(&handoff);

        assert_eq!(set.candidates().len(), 1);
        assert_eq!(set.candidates()[0].kind, VcKind::DefinitionCorrectness);
        assert_eq!(set.no_candidates().len(), 1);
        assert!(matches!(
            &set.no_candidates()[0].reason,
            SeedNoVcReason::DeferredExternal(reason)
                if reason.as_str().contains("seed status is deferred")
        ));
    }

    #[test]
    fn records_deferred_rows_for_no_vc_and_later_task_seed_kinds() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmContract,
                    Some(CoreFormulaId::new(0)),
                    "algorithm/requires/0",
                    "algorithm:requires:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmTermination,
                    Some(CoreFormulaId::new(1)),
                    "algorithm/termination/0",
                    "algorithm:termination:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GhostErasure,
                    Some(CoreFormulaId::new(2)),
                    "algorithm/ghost-erasure/0",
                    "algorithm:ghost-erasure:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(2),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    None,
                    "proof/missing-goal",
                    "theorem:missing-goal",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(3),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(3)),
                    "proof/deferred",
                    "theorem:deferred",
                )
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(4),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(4)),
                    "proof/skipped",
                    "theorem:skipped",
                )
                .with_status(ObligationSeedStatus::Skipped)
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(5),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(5)),
                    "proof/error",
                    "theorem:error",
                )
                .with_status(ObligationSeedStatus::Error)
                .with_diagnostics(vec![CoreDiagnosticId::new(7)])
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(6),
                },
            ),
        ]);

        let set = generate(&handoff);

        assert_eq!(set.candidates(), []);
        assert_eq!(set.no_candidates().len(), 7);
        assert!(matches!(
            &set.no_candidates()[0].reason,
            SeedNoVcReason::DeferredExternal(reason)
                if reason.as_str().contains("AlgorithmContract")
        ));
        assert!(matches!(
            &set.no_candidates()[1].reason,
            SeedNoVcReason::DeferredExternal(reason)
                if reason.as_str().contains("AlgorithmTermination")
        ));
        assert!(matches!(
            &set.no_candidates()[2].reason,
            SeedNoVcReason::DeferredExternal(reason)
                if reason.as_str().contains("GhostErasure")
        ));
        assert!(matches!(
            &set.no_candidates()[3].reason,
            SeedNoVcReason::MissingGoal(reason)
                if reason.as_str().contains("active seed has no goal")
        ));
        assert!(matches!(
            &set.no_candidates()[4].reason,
            SeedNoVcReason::DeferredExternal(reason)
                if reason.as_str().contains("seed status is deferred")
        ));
        assert!(matches!(
            set.no_candidates()[5].reason,
            SeedNoVcReason::SkippedInvalidInput
        ));
        assert!(matches!(
            set.no_candidates()[6].reason,
            SeedNoVcReason::Error(diagnostic)
                if diagnostic == CoreDiagnosticId::new(7)
        ));
    }

    #[test]
    fn generates_goal_bearing_algorithm_candidates_from_flow_sites() {
        let source = sample_source_id();
        let flow_output = sample_flow_output(source);
        let handoff = seed_handoff_with_sites(vec![
            flow_seed(
                source,
                CoreFormulaId::new(10),
                "program/0/contract/requires/0",
                "flow:0:requires:0",
                flow_site(ControlFlowObligationSiteKind::Requires, 0),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(11),
                "program/0/contract/ensures/0",
                "flow:0:ensures:0",
                flow_site(ControlFlowObligationSiteKind::Ensures, 0),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(12),
                "program/0/assertion/algorithm/0",
                "flow:0:assertion:algorithm:0",
                flow_site(ControlFlowObligationSiteKind::AlgorithmAssertion, 0).with_block(0),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(13),
                "program/0/assertion/0",
                "flow:0:assertion:0",
                flow_site(ControlFlowObligationSiteKind::StatementAssertion, 1)
                    .with_statement(0)
                    .with_block(1),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(14),
                "program/0/invariant/algorithm/0",
                "flow:0:invariant:algorithm:0",
                flow_site(ControlFlowObligationSiteKind::AlgorithmInvariant, 0).with_block(0),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(15),
                "program/0/invariant/header/0",
                "flow:0:invariant:header:0",
                flow_site(ControlFlowObligationSiteKind::LoopInvariant, 1)
                    .with_loop(0)
                    .with_block(0),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(16),
                "program/0/invariant/backedge/0",
                "flow:0:invariant:backedge:0",
                flow_site(ControlFlowObligationSiteKind::LoopInvariant, 2)
                    .with_loop(0)
                    .with_block(1),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(17),
                "program/0/invariant/break/0",
                "flow:0:invariant:break:0",
                flow_site(ControlFlowObligationSiteKind::LoopInvariant, 3)
                    .with_loop(0)
                    .with_exit(0),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(18),
                "program/0/invariant/continue/0",
                "flow:0:invariant:continue:0",
                flow_site(ControlFlowObligationSiteKind::LoopInvariant, 4)
                    .with_loop(0)
                    .with_exit(1),
            ),
        ]);

        let set = generate_with_flows(&handoff, &flow_output);

        assert_eq!(set.no_candidates(), []);
        assert_eq!(
            set.candidates()
                .iter()
                .map(|candidate| &candidate.kind)
                .collect::<Vec<_>>(),
            vec![
                &VcKind::AlgorithmPrecondition,
                &VcKind::AlgorithmPostcondition,
                &VcKind::AlgorithmAssertion,
                &VcKind::AlgorithmAssertion,
                &VcKind::LoopInvariant {
                    phase: LoopInvariantPhase::Entry
                },
                &VcKind::LoopInvariant {
                    phase: LoopInvariantPhase::Entry
                },
                &VcKind::LoopInvariant {
                    phase: LoopInvariantPhase::Preservation
                },
                &VcKind::LoopInvariant {
                    phase: LoopInvariantPhase::Break
                },
                &VcKind::LoopInvariant {
                    phase: LoopInvariantPhase::Continue
                },
            ]
        );
        for candidate in set.candidates() {
            assert!(candidate.anchor.source_shape_hash.is_available());
            assert!(!candidate.anchor.canonical_goal_hash.is_available());
            let AnchorCompleteness::Incomplete { missing } = &candidate.anchor.completeness else {
                panic!(
                    "algorithm core-goal candidates must fail closed until canonical payloads exist"
                );
            };
            assert!(missing.contains(&AnchorIngredient::CanonicalGoalHash));
        }
        let requires = &set.candidates()[0];
        assert_eq!(requires.seed_status, ObligationSeedStatus::Deferred);
        assert_eq!(requires.status, VcStatus::Open);
        assert_eq!(
            requires.owner,
            AnchorOwner::Algorithm(CoreAlgorithmId::new(0))
        );
        assert!(requires.local_context.policy_inputs().iter().any(|input| {
            input.key == PolicyKey::new("algorithm-site-site-kind")
                && input.value == PolicyValue::new("Requires")
        }));
        let statement_assertion = &set.candidates()[3];
        assert_policy_input(statement_assertion, "algorithm-site-statement", "0");
        assert_policy_input(statement_assertion, "algorithm-site-block", "1");
        let break_invariant = &set.candidates()[7];
        assert_policy_input(break_invariant, "algorithm-site-loop", "0");
        assert_policy_input(break_invariant, "algorithm-site-exit", "0");
        assert!(requires.provenance.iter().any(|provenance| {
            provenance.phase == VcProvenancePhase::Generator
                && provenance.key == VcText::new("task-7-algorithm-candidate")
        }));
    }

    #[test]
    fn algorithm_candidate_debug_rendering_is_deterministic() {
        let source = sample_source_id();
        let flow_output = sample_flow_output(source);
        let handoff = seed_handoff_with_sites(vec![
            flow_seed(
                source,
                CoreFormulaId::new(13),
                "program/0/assertion/0",
                "flow:0:assertion:0",
                flow_site(ControlFlowObligationSiteKind::StatementAssertion, 1)
                    .with_statement(0)
                    .with_block(1),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(10),
                "program/0/contract/requires/0",
                "flow:0:requires:0",
                flow_site(ControlFlowObligationSiteKind::Requires, 0),
            ),
        ]);

        let first = generate_with_flows(&handoff, &flow_output);
        let second = generate_with_flows(&handoff, &flow_output);

        assert_eq!(first.debug_text(), second.debug_text());
        assert!(first.debug_text().contains("AlgorithmPrecondition"));
        assert!(first.debug_text().contains("AlgorithmAssertion"));
    }

    #[test]
    fn records_no_candidates_for_unavailable_algorithm_payloads() {
        let source = sample_source_id();
        let flow_output = sample_flow_output(source);
        let handoff = seed_handoff_with_sites(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmContract,
                    Some(CoreFormulaId::new(0)),
                    "program/0/contract/requires/missing-site",
                    "flow:0:requires:missing-site",
                )
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                flow_origin(),
                None,
            ),
            flow_seed(
                source,
                CoreFormulaId::new(10),
                "program/0/contract/requires/valid",
                "flow:0:requires:valid",
                flow_site(ControlFlowObligationSiteKind::Requires, 0),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(1),
                "program/0/contract/requires/missing-flow",
                "flow:0:requires:missing-flow",
                flow_site(ControlFlowObligationSiteKind::Requires, 1),
            ),
            flow_seed(
                source,
                CoreFormulaId::new(3),
                "program/0/invariant/incomplete-phase",
                "flow:0:invariant:incomplete-phase",
                flow_site(ControlFlowObligationSiteKind::LoopInvariant, 5).with_loop(0),
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmTermination,
                    None,
                    "program/0/termination/measure/0",
                    "flow:0:termination:measure:0",
                )
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                flow_origin(),
                Some(flow_site(ControlFlowObligationSiteKind::TerminationMeasure, 2).into()),
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GhostErasure,
                    None,
                    "program/0/ghost/pick/0",
                    "flow:0:ghost:pick:0",
                )
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                flow_origin(),
                Some(
                    flow_site(ControlFlowObligationSiteKind::GhostPick, 3)
                        .with_local(0)
                        .into(),
                ),
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmTermination,
                    None,
                    "program/0/termination/partial/0",
                    "flow:0:termination:partial:0",
                )
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                flow_origin(),
                Some(flow_site(ControlFlowObligationSiteKind::PartialTermination, 4).into()),
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GhostErasure,
                    None,
                    "program/0/ghost/assignment/0",
                    "flow:0:ghost:assignment:0",
                )
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                flow_origin(),
                Some(
                    flow_site(ControlFlowObligationSiteKind::GhostAssignment, 5)
                        .with_assignment_effect(0)
                        .into(),
                ),
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmContract,
                    Some(CoreFormulaId::new(2)),
                    "program/0/contract/requires/existing-core",
                    "flow:0:requires:existing-core",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(9),
                },
                Some(flow_site(ControlFlowObligationSiteKind::Requires, 4).into()),
            ),
        ]);
        let empty_flow_output = ControlFlowOutput {
            flows: ControlFlowTable::new(),
            flow_map: std::collections::BTreeMap::new(),
        };

        let missing_flow_set = generate_with_flows(&handoff, &empty_flow_output);
        assert_eq!(missing_flow_set.candidates(), []);
        assert!(missing_flow_set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("matching ControlFlowOutput")
            )
        }));

        let set = generate_with_flows(&handoff, &flow_output);
        assert_eq!(set.candidates().len(), 1);
        assert_eq!(set.candidates()[0].kind, VcKind::AlgorithmPrecondition);
        assert!(set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("ControlFlowObligationSite")
            )
        }));
        assert!(set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("explicit goal formula")
                        && reason.as_str().contains("TerminationMeasure")
            )
        }));
        assert!(set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("explicit goal formula")
                        && reason.as_str().contains("GhostPick")
            )
        }));
        assert!(set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("explicit goal formula")
                        && reason.as_str().contains("PartialTermination")
            )
        }));
        assert!(set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("explicit goal formula")
                        && reason.as_str().contains("GhostAssignment")
            )
        }));
        assert!(set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("LoopInvariant")
            )
        }));
        assert!(set.no_candidates().iter().any(|no_candidate| {
            matches!(
                &no_candidate.reason,
                SeedNoVcReason::DeferredExternal(reason)
                    if reason.as_str().contains("FlowDerived origin")
            )
        }));
    }

    #[test]
    fn seed_intake_marks_goal_bearing_deferred_flow_rows_eligible() {
        let source = sample_source_id();
        let handoff = seed_handoff_with_sites(vec![
            flow_seed(
                source,
                CoreFormulaId::new(0),
                "program/0/contract/requires/0",
                "flow:0:requires:0",
                flow_site(ControlFlowObligationSiteKind::Requires, 0),
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmTermination,
                    None,
                    "program/0/termination/measure/0",
                    "flow:0:termination:measure:0",
                )
                .with_status(ObligationSeedStatus::Deferred)
                .into(),
                flow_origin(),
                Some(flow_site(ControlFlowObligationSiteKind::TerminationMeasure, 1).into()),
            ),
        ]);

        let intake = SeedIntakeTable::try_from_handoff(&handoff).expect("intake");

        assert!(matches!(
            intake.rows()[0].mapping,
            SeedIntakeMapping::EligibleOneVc { goal }
                if goal == CoreFormulaId::new(0)
        ));
        assert!(matches!(
            intake.rows()[1].mapping,
            SeedIntakeMapping::NoConcreteVc { .. }
        ));
    }

    #[test]
    fn rejects_flow_output_algorithm_mismatch() {
        let source = sample_source_id();
        let mismatched_flow_output =
            sample_flow_output_for_algorithm(source, CoreAlgorithmId::new(1));
        let handoff = seed_handoff_with_sites(vec![flow_seed(
            source,
            CoreFormulaId::new(10),
            "program/0/contract/requires/0",
            "flow:0:requires:0",
            flow_site(ControlFlowObligationSiteKind::Requires, 0),
        )]);

        let set = generate_with_flows(&handoff, &mismatched_flow_output);

        assert_eq!(set.candidates(), []);
        assert!(matches!(
            &set.no_candidates()[0].reason,
            SeedNoVcReason::DeferredExternal(reason)
                if reason.as_str().contains("matching ControlFlowOutput")
        ));
    }

    #[test]
    fn unavailable_algorithm_families_remain_documented_deferred() {
        let generator_doc = include_str!("../../../doc/design/mizar-vc/en/generator.md");
        let todo_doc = include_str!("../../../doc/design/mizar-vc/en/todo.md");

        for family in [
            "call-precondition",
            "branch",
            "match",
            "range-loop",
            "collection-loop",
            "Pick non-emptiness",
            "ghost-erasure",
        ] {
            assert!(
                generator_doc.contains(family),
                "generator.md must classify unavailable {family} payloads"
            );
            assert!(
                todo_doc.contains(family),
                "todo.md must keep unavailable {family} payloads deferred"
            );
        }
        assert!(generator_doc.contains("visible no-candidate/deferred"));
        assert!(todo_doc.contains("deferred/no-candidate"));
    }

    #[test]
    fn rejects_stale_intake_handoff_mismatch() {
        let source = sample_source_id();
        let original = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(0)),
                "proof/original",
                "theorem:original",
            )
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);
        let changed = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(0)),
                "proof/original",
                "theorem:original",
            )
            .with_status(ObligationSeedStatus::Deferred)
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);
        let intake = SeedIntakeTable::try_from_handoff(&original).expect("intake");

        assert!(matches!(
            CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
                schema_version: &GenerationSchemaVersion::new("generator-task-6-test"),
                module: &VcModuleRef::new("sample"),
                intake: &intake,
                handoff: &changed,
                flow_output: None,
            }),
            Err(GeneratorError::IntakeHandoffMismatch { handoff })
                if handoff == ObligationHandoffId::new(0)
        ));
    }

    #[test]
    fn rejects_partial_intake_when_handoff_adds_obligations() {
        let source = sample_source_id();
        let original = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(0)),
                "proof/original",
                "theorem:original",
            )
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);
        let expanded = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(0)),
                    "proof/original",
                    "theorem:original",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GeneratedNonEmptiness,
                    Some(CoreFormulaId::new(1)),
                    "generated/non-emptiness/0",
                    "generated:non-emptiness:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
        ]);
        let stale_intake = SeedIntakeTable::try_from_handoff(&original).expect("stale intake");

        assert!(matches!(
            CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
                schema_version: &GenerationSchemaVersion::new("generator-task-6-test"),
                module: &VcModuleRef::new("sample"),
                intake: &stale_intake,
                handoff: &expanded,
                flow_output: None,
            }),
            Err(GeneratorError::IntakeHandoffMismatch { handoff })
                if handoff == ObligationHandoffId::new(1)
        ));
    }

    #[test]
    fn debug_rendering_is_deterministic() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GeneratedSethood,
                    Some(CoreFormulaId::new(0)),
                    "generated/sethood/0",
                    "generated:sethood:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::AlgorithmContract,
                    Some(CoreFormulaId::new(1)),
                    "algorithm/requires/0",
                    "algorithm:requires:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::DefinitionCorrectness,
                    Some(CoreFormulaId::new(2)),
                    "definition/existence",
                    "definition:existence",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(2),
                },
            ),
        ]);

        let first = generate(&handoff);
        let second = generate(&handoff);

        assert_eq!(first.debug_text(), second.debug_text());
        assert!(
            first
                .debug_text()
                .contains("core-generation-candidates-debug-v1")
        );
        assert!(first.debug_text().contains("GeneratedSethood"));
        assert!(
            first
                .debug_text()
                .contains("no-candidate ObligationHandoffId(1)")
        );
    }

    #[test]
    fn normalizes_candidates_to_dense_vc_set_and_seed_accounting() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(10)),
                    "proof/step/0",
                    "theorem:sample:proof-step:0",
                )
                .with_context(vec![CoreFormulaId::new(1)])
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GeneratedSethood,
                    Some(CoreFormulaId::new(11)),
                    "generated/sethood/0",
                    "generated:sethood:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::DefinitionCorrectness,
                    None,
                    "definition/missing-goal",
                    "definition:missing-goal",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(2),
                },
            ),
        ]);
        let candidates = generate(&handoff);

        let vc_set = normalize(&candidates);

        assert_eq!(vc_set.generated_formulas(), []);
        assert_eq!(
            vc_set.vcs().iter().map(|vc| vc.id).collect::<Vec<_>>(),
            vec![VcId::new(0), VcId::new(1)]
        );
        assert_eq!(
            vc_set.vcs().iter().map(|vc| &vc.kind).collect::<Vec<_>>(),
            vec![&VcKind::TheoremProofStep, &VcKind::GeneratedSethood]
        );
        assert!(
            vc_set.vcs()[0]
                .provenance
                .iter()
                .any(|provenance| provenance.phase == VcProvenancePhase::Normalization)
        );
        assert_eq!(
            vc_set
                .seed_accounting()
                .iter()
                .map(|row| row.handoff)
                .collect::<Vec<_>>(),
            vec![
                ObligationHandoffId::new(0),
                ObligationHandoffId::new(1),
                ObligationHandoffId::new(2),
            ]
        );
        assert!(matches!(
            vc_set.seed_accounting_for(ObligationHandoffId::new(0)),
            Some(SeedAccounting {
                mapping: SeedVcMapping::One { vc },
                ..
            }) if *vc == VcId::new(0)
        ));
        assert!(matches!(
            vc_set.seed_accounting_for(ObligationHandoffId::new(1)),
            Some(SeedAccounting {
                mapping: SeedVcMapping::One { vc },
                ..
            }) if *vc == VcId::new(1)
        ));
        assert!(matches!(
            vc_set.seed_accounting_for(ObligationHandoffId::new(2)),
            Some(SeedAccounting {
                mapping: SeedVcMapping::NoConcreteVc {
                    reason: SeedNoVcReason::MissingGoal(reason),
                },
                ..
            }) if reason.as_str().contains("active seed has no goal")
        ));
    }

    #[test]
    fn normalization_uses_documented_kind_rank_before_candidate_sort_key() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GeneratedSethood,
                    Some(CoreFormulaId::new(0)),
                    "generated/sethood/0",
                    "generated:sethood:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(1)),
                    "proof/step/0",
                    "theorem:sample:proof-step:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
        ]);
        let mut candidates = generate(&handoff);
        candidates
            .candidates
            .iter_mut()
            .find(|candidate| candidate.kind == VcKind::TheoremProofStep)
            .expect("theorem candidate")
            .sort_key = CanonicalSortKey::new("zzz-theorem-tiebreak");
        candidates
            .candidates
            .iter_mut()
            .find(|candidate| candidate.kind == VcKind::GeneratedSethood)
            .expect("sethood candidate")
            .sort_key = CanonicalSortKey::new("aaa-sethood-tiebreak");

        let vc_set = normalize(&candidates);

        assert_eq!(vc_set.vcs()[0].kind, VcKind::TheoremProofStep);
        assert_eq!(vc_set.vcs()[1].kind, VcKind::GeneratedSethood);
    }

    #[test]
    fn documented_kind_rank_covers_all_task_eight_variants() {
        let kinds = vec![
            VcKind::TheoremProofStep,
            VcKind::TerminalProofGoal,
            VcKind::DefinitionCorrectness,
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::Registration,
            },
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::Redefinition,
            },
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::Reduction,
            },
            VcKind::RegistrationStyleCorrectness {
                style: RegistrationCorrectnessKind::ExplicitCoreSeed,
            },
            VcKind::CheckerInitial,
            VcKind::GeneratedNonEmptiness,
            VcKind::GeneratedSethood,
            VcKind::FraenkelMembershipAxiom,
            VcKind::AlgorithmPrecondition,
            VcKind::AlgorithmPostcondition,
            VcKind::CallPrecondition,
            VcKind::AlgorithmAssertion,
            VcKind::LoopInvariant {
                phase: LoopInvariantPhase::Entry,
            },
            VcKind::LoopInvariant {
                phase: LoopInvariantPhase::Preservation,
            },
            VcKind::LoopInvariant {
                phase: LoopInvariantPhase::Break,
            },
            VcKind::LoopInvariant {
                phase: LoopInvariantPhase::Continue,
            },
            VcKind::LoopInvariant {
                phase: LoopInvariantPhase::Exit,
            },
            VcKind::RangeLoop {
                obligation: RangeLoopObligation::PositiveStep,
            },
            VcKind::RangeLoop {
                obligation: RangeLoopObligation::RangeBound,
            },
            VcKind::RangeLoop {
                obligation: RangeLoopObligation::HiddenIndex,
            },
            VcKind::CollectionLoop {
                obligation: CollectionLoopObligation::Finiteness,
            },
            VcKind::CollectionLoop {
                obligation: CollectionLoopObligation::OrderIndependence,
            },
            VcKind::Termination,
            VcKind::PartialTermination,
            VcKind::GhostErasureSafety,
            VcKind::PolicyDeferredTraceability,
        ];

        for pair in kinds.windows(2) {
            assert!(
                kind_classification_rank(&pair[0]) < kind_classification_rank(&pair[1]),
                "{:?} must rank before {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn normalization_preserves_deferred_flow_status_accounting() {
        let source = sample_source_id();
        let flow_output = sample_flow_output(source);
        let handoff = seed_handoff_with_sites(vec![flow_seed(
            source,
            CoreFormulaId::new(10),
            "program/0/contract/requires/0",
            "flow:0:requires:0",
            flow_site(ControlFlowObligationSiteKind::Requires, 0),
        )]);
        let candidates = generate_with_flows(&handoff, &flow_output);

        let vc_set = normalize(&candidates);

        assert_eq!(vc_set.vcs().len(), 1);
        assert_eq!(vc_set.vcs()[0].kind, VcKind::AlgorithmPrecondition);
        assert_eq!(vc_set.vcs()[0].status, VcStatus::Open);
        assert!(matches!(
            vc_set.seed_accounting_for(ObligationHandoffId::new(0)),
            Some(SeedAccounting {
                seed_status: ObligationSeedStatus::Deferred,
                mapping: SeedVcMapping::One { vc },
                ..
            }) if *vc == VcId::new(0)
        ));
    }

    #[test]
    fn normalization_preserves_non_open_status_without_later_phase_outputs() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(0)),
                "proof/step/0",
                "theorem:sample:proof-step:0",
            )
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);
        let mut candidates = generate(&handoff);
        candidates.candidates[0].status = VcStatus::PolicyOpen {
            policy: PolicyKey::new("task-8-preserve-status"),
        };

        let vc_set = normalize(&candidates);
        let vc = &vc_set.vcs()[0];

        assert_eq!(
            vc.status,
            VcStatus::PolicyOpen {
                policy: PolicyKey::new("task-8-preserve-status")
            }
        );
        assert!(
            vc.provenance
                .iter()
                .any(|provenance| provenance.phase == VcProvenancePhase::Normalization)
        );
        assert!(!vc.provenance.iter().any(|provenance| matches!(
            provenance.phase,
            VcProvenancePhase::StatusPolicy
                | VcProvenancePhase::Discharge
                | VcProvenancePhase::DependencySlice
        )));
        assert_eq!(vc_set.generated_formulas(), []);
    }

    #[test]
    fn normalization_debug_rendering_is_deterministic_and_fails_closed_for_core_goal_anchors() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(0)),
                "proof/step/0",
                "theorem:sample:proof-step:0",
            )
            .with_context(vec![CoreFormulaId::new(1)])
            .with_label("A1")
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);

        let first = normalize(&generate(&handoff));
        let second = normalize(&generate(&handoff));

        assert_eq!(first.debug_text(), second.debug_text());
        assert!(first.debug_text().contains("vc-set-debug-v1"));
        assert_eq!(first.vcs()[0].local_context.entries().len(), 1);
        let anchor = &first.vcs()[0].anchor;
        assert!(matches!(
            anchor.completeness,
            AnchorCompleteness::Incomplete { .. }
        ));
        assert!(anchor.source_shape_hash.is_available());
        assert!(!anchor.canonical_goal_hash.is_available());
        assert!(!anchor.canonical_context_hash.is_available());
    }

    #[test]
    fn normalization_rejects_duplicate_candidate_sort_key() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::TheoremProof,
                    Some(CoreFormulaId::new(0)),
                    "proof/step/0",
                    "theorem:sample:proof-step:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(0),
                },
            ),
            (
                obligation_seed(
                    source,
                    ObligationSeedKind::GeneratedSethood,
                    Some(CoreFormulaId::new(1)),
                    "generated/sethood/0",
                    "generated:sethood:0",
                )
                .into(),
                ObligationHandoffOrigin::ExistingCore {
                    seed: ObligationSeedId::new(1),
                },
            ),
        ]);
        let mut candidates = generate(&handoff);
        candidates.candidates[1].sort_key = candidates.candidates[0].sort_key.clone();

        assert!(matches!(
            try_normalize(&candidates),
            Err(GeneratorError::DuplicateCandidateSortKey { .. })
        ));
    }

    #[test]
    fn normalization_rejects_duplicate_seed_output() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(0)),
                "proof/step/0",
                "theorem:sample:proof-step:0",
            )
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);
        let mut candidates = generate(&handoff);
        let candidate = candidates.candidates()[0].clone();
        candidates.no_candidates.push(CoreGenerationNoCandidate {
            handoff: candidate.handoff,
            origin: candidate.origin,
            seed_status: candidate.seed_status,
            reason: SeedNoVcReason::DeferredExternal(VcText::new("duplicate test row")),
        });

        assert!(matches!(
            try_normalize(&candidates),
            Err(GeneratorError::DuplicateSeedOutput { handoff })
                if handoff == ObligationHandoffId::new(0)
        ));
    }

    #[test]
    fn normalization_keeps_existing_expanded_mapping_contract_validated() {
        let source = sample_source_id();
        let handoff = seed_handoff(vec![(
            obligation_seed(
                source,
                ObligationSeedKind::TheoremProof,
                Some(CoreFormulaId::new(0)),
                "proof/step/0",
                "theorem:sample:proof-step:0",
            )
            .into(),
            ObligationHandoffOrigin::ExistingCore {
                seed: ObligationSeedId::new(0),
            },
        )]);
        let vc_set = normalize(&generate(&handoff));
        let mut parts = VcSetParts {
            schema_version: vc_set.schema_version().clone(),
            snapshot: vc_set.snapshot(),
            source: vc_set.source(),
            module: vc_set.module().clone(),
            generated_formulas: vc_set.generated_formulas().to_vec(),
            vcs: vc_set.vcs().to_vec(),
            seed_accounting: vc_set.seed_accounting().to_vec(),
        };
        parts.seed_accounting[0].mapping = SeedVcMapping::Expanded {
            vcs: vec![ExpandedVcRef {
                expansion_index: 0,
                vc: VcId::new(0),
            }],
            expansion_schema: ExpansionSchemaVersion::new("task-8-validation-test"),
        };

        VcSet::try_new(parts).expect("expanded mapping remains validated by VcSet");
    }

    fn generate(handoff: &ObligationSeedHandoff) -> CoreGenerationCandidateSet {
        let intake = SeedIntakeTable::try_from_handoff(handoff).expect("intake");
        CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
            schema_version: &GenerationSchemaVersion::new("generator-task-6-test"),
            module: &VcModuleRef::new("sample"),
            intake: &intake,
            handoff,
            flow_output: None,
        })
        .expect("generation candidates")
    }

    fn normalize(candidates: &CoreGenerationCandidateSet) -> VcSet {
        try_normalize(candidates).expect("normalized vc set")
    }

    fn try_normalize(candidates: &CoreGenerationCandidateSet) -> Result<VcSet, GeneratorError> {
        let source = sample_source_id();
        CoreGenerationCandidateSet::try_normalize(VcNormalizationInput {
            schema_version: &VcSchemaVersion::new("vc-task-8-test"),
            snapshot: sample_snapshot_id(),
            source,
            candidates,
        })
    }

    fn generate_with_flows(
        handoff: &ObligationSeedHandoff,
        flow_output: &ControlFlowOutput,
    ) -> CoreGenerationCandidateSet {
        let intake = SeedIntakeTable::try_from_handoff(handoff).expect("intake");
        CoreGenerationCandidateSet::try_from_seed_intake(CoreGenerationInput {
            schema_version: &GenerationSchemaVersion::new("generator-task-7-test"),
            module: &VcModuleRef::new("sample"),
            intake: &intake,
            handoff,
            flow_output: Some(flow_output),
        })
        .expect("generation candidates")
    }

    fn assert_policy_input(candidate: &CoreGenerationCandidate, key: &str, value: &str) {
        assert!(
            candidate
                .local_context
                .policy_inputs()
                .iter()
                .any(|input| input.key == PolicyKey::new(key)
                    && input.value == PolicyValue::new(value)),
            "missing policy input {key}={value} in {:?}",
            candidate.local_context.policy_inputs()
        );
    }

    fn seed_handoff(
        entries: Vec<(ObligationSeed, ObligationHandoffOrigin)>,
    ) -> ObligationSeedHandoff {
        seed_handoff_with_sites(
            entries
                .into_iter()
                .map(|(seed, origin)| (seed, origin, None))
                .collect(),
        )
    }

    fn seed_handoff_with_sites(
        entries: Vec<(
            ObligationSeed,
            ObligationHandoffOrigin,
            Option<ControlFlowObligationSite>,
        )>,
    ) -> ObligationSeedHandoff {
        let mut table = ObligationHandoffTable::new();
        let mut source_map = std::collections::BTreeMap::new();

        for (seed, origin, flow_site) in entries {
            let source = seed.source.clone();
            let id = table.insert(ObligationHandoffEntry {
                seed,
                origin,
                flow_site,
            });
            source_map.insert(id, source);
        }

        ObligationSeedHandoff {
            entries: table,
            source_map,
        }
    }

    fn flow_seed(
        source: mizar_session::SourceId,
        goal: CoreFormulaId,
        local_path: &str,
        semantic_origin: &str,
        site: impl Into<ControlFlowObligationSite>,
    ) -> (
        ObligationSeed,
        ObligationHandoffOrigin,
        Option<ControlFlowObligationSite>,
    ) {
        (
            obligation_seed(
                source,
                ObligationSeedKind::AlgorithmContract,
                Some(goal),
                local_path,
                semantic_origin,
            )
            .with_status(ObligationSeedStatus::Deferred)
            .into(),
            flow_origin(),
            Some(site.into()),
        )
    }

    fn flow_origin() -> ObligationHandoffOrigin {
        ObligationHandoffOrigin::FlowDerived {
            flow: ControlFlowId::new(0),
            algorithm: CoreAlgorithmId::new(0),
        }
    }

    fn flow_site(kind: ControlFlowObligationSiteKind, ordinal: usize) -> FlowSiteBuilder {
        FlowSiteBuilder {
            site: ControlFlowObligationSite {
                kind,
                ordinal,
                statement: None,
                block: None,
                loop_id: None,
                exit: None,
                local: None,
                assignment_effect: None,
            },
        }
    }

    struct FlowSiteBuilder {
        site: ControlFlowObligationSite,
    }

    impl FlowSiteBuilder {
        fn with_statement(mut self, statement: usize) -> Self {
            self.site.statement = Some(mizar_core::core_ir::CoreAlgorithmStmtId::new(statement));
            self
        }

        fn with_block(mut self, block: usize) -> Self {
            self.site.block = Some(BasicBlockId::new(block));
            self
        }

        fn with_loop(mut self, loop_id: usize) -> Self {
            self.site.loop_id = Some(LoopId::new(loop_id));
            self
        }

        fn with_exit(mut self, exit: usize) -> Self {
            self.site.exit = Some(ControlFlowExitId::new(exit));
            self
        }

        fn with_local(mut self, local: usize) -> Self {
            self.site.local = Some(LocalId::new(local));
            self
        }

        fn with_assignment_effect(mut self, effect: usize) -> Self {
            self.site.assignment_effect =
                Some(mizar_core::control_flow::AssignmentEffectId::new(effect));
            self
        }
    }

    impl From<FlowSiteBuilder> for ControlFlowObligationSite {
        fn from(builder: FlowSiteBuilder) -> Self {
            builder.site
        }
    }

    fn sample_flow_output(source: mizar_session::SourceId) -> ControlFlowOutput {
        sample_flow_output_for_algorithm(source, CoreAlgorithmId::new(0))
    }

    fn sample_flow_output_for_algorithm(
        source: mizar_session::SourceId,
        algorithm: CoreAlgorithmId,
    ) -> ControlFlowOutput {
        let mut loops = ControlFlowLoopTable::new();
        let loop_id = loops.insert(ControlFlowLoop {
            algorithm,
            header: BasicBlockId::new(0),
            body: BasicBlockId::new(1),
            exit: BasicBlockId::new(2),
            condition: CoreFormulaId::new(90),
            invariants: vec![CoreFormulaId::new(91)],
            decreasing: Vec::new(),
            source: source_ref(source),
        });
        assert_eq!(loop_id, LoopId::new(0));

        let mut exits = ControlFlowExitTable::new();
        let break_exit = exits.insert(ControlFlowExit {
            algorithm,
            statement: None,
            from: BasicBlockId::new(3),
            target: Some(BasicBlockId::new(2)),
            kind: ControlFlowExitKind::Break { loop_id },
            source: source_ref(source),
        });
        let continue_exit = exits.insert(ControlFlowExit {
            algorithm,
            statement: None,
            from: BasicBlockId::new(4),
            target: Some(BasicBlockId::new(0)),
            kind: ControlFlowExitKind::Continue { loop_id },
            source: source_ref(source),
        });
        assert_eq!(break_exit, ControlFlowExitId::new(0));
        assert_eq!(continue_exit, ControlFlowExitId::new(1));

        let mut flows = ControlFlowTable::new();
        let flow_id = flows.insert(ControlFlowIr {
            algorithm,
            item: CoreItemId::new(0),
            symbol: sample_symbol("Algorithm"),
            entry: BasicBlockId::new(0),
            blocks: ControlFlowBlockTable::new(),
            locals: ControlFlowLocalTable::new(),
            contexts: ProgramContextTable::new(),
            context_facts: ContextFactTable::new(),
            assignment_effects: mizar_core::control_flow::AssignmentEffectTable::new(),
            call_sites: CallSiteTable::new(),
            contracts: ControlFlowContractSet {
                requires: vec![ContractSite {
                    kind: ContractSiteKind::Requires,
                    formula: CoreFormulaId::new(10),
                    placement: ContractSitePlacement::Entry {
                        block: BasicBlockId::new(0),
                        context: ProgramContextId::new(0),
                    },
                    source: source_ref(source),
                }],
                ensures: vec![ContractSite {
                    kind: ContractSiteKind::Ensures,
                    formula: CoreFormulaId::new(11),
                    placement: ContractSitePlacement::Return {
                        block: BasicBlockId::new(2),
                        exit: ControlFlowExitId::new(0),
                    },
                    source: source_ref(source),
                }],
                calls: Vec::new(),
                assertions: vec![
                    AssertionSite {
                        formula: CoreFormulaId::new(12),
                        placement: AssertionPlacement::AlgorithmContract {
                            block: BasicBlockId::new(0),
                            context: ProgramContextId::new(0),
                        },
                        source: source_ref(source),
                    },
                    AssertionSite {
                        formula: CoreFormulaId::new(13),
                        placement: AssertionPlacement::Statement {
                            statement: mizar_core::core_ir::CoreAlgorithmStmtId::new(0),
                            block: BasicBlockId::new(1),
                            successor_context: ProgramContextId::new(0),
                        },
                        source: source_ref(source),
                    },
                ],
                loop_invariants: vec![
                    LoopInvariantSite {
                        formula: CoreFormulaId::new(14),
                        placement: LoopInvariantPlacement::AlgorithmContract {
                            block: BasicBlockId::new(0),
                            context: ProgramContextId::new(0),
                        },
                        source: source_ref(source),
                    },
                    LoopInvariantSite {
                        formula: CoreFormulaId::new(15),
                        placement: LoopInvariantPlacement::Header {
                            loop_id: LoopId::new(0),
                            block: BasicBlockId::new(0),
                        },
                        source: source_ref(source),
                    },
                    LoopInvariantSite {
                        formula: CoreFormulaId::new(16),
                        placement: LoopInvariantPlacement::NormalBackedge {
                            loop_id: LoopId::new(0),
                            from: BasicBlockId::new(1),
                            to: BasicBlockId::new(0),
                        },
                        source: source_ref(source),
                    },
                    LoopInvariantSite {
                        formula: CoreFormulaId::new(17),
                        placement: LoopInvariantPlacement::BreakExit {
                            loop_id: LoopId::new(0),
                            exit: ControlFlowExitId::new(0),
                        },
                        source: source_ref(source),
                    },
                    LoopInvariantSite {
                        formula: CoreFormulaId::new(18),
                        placement: LoopInvariantPlacement::ContinueExit {
                            loop_id: LoopId::new(0),
                            exit: ControlFlowExitId::new(1),
                        },
                        source: source_ref(source),
                    },
                ],
                decreasing: Vec::new(),
            },
            loops,
            exits,
            ghost_effects: ControlFlowGhostTable::default(),
            termination: mizar_core::control_flow::ControlFlowTerminationPlan::default(),
            source_map: ControlFlowSourceMap::default(),
            diagnostics: ControlFlowDiagnosticTable::new(),
        });
        assert_eq!(flow_id, ControlFlowId::new(0));

        ControlFlowOutput {
            flows,
            flow_map: std::collections::BTreeMap::from([(algorithm, flow_id)]),
        }
    }

    fn sample_symbol(name: &str) -> SymbolId {
        let module = ModuleId::new(PackageId::new("pkg"), ModulePath::new("vc_fixture"));
        SymbolId::new(
            module,
            LocalSymbolId::new(name),
            FullyQualifiedName::new(format!("pkg::vc_fixture::{name}")),
        )
    }

    fn obligation_seed(
        source: mizar_session::SourceId,
        kind: ObligationSeedKind,
        goal: Option<CoreFormulaId>,
        local_path: &str,
        semantic_origin: &str,
    ) -> ObligationSeedBuilder {
        ObligationSeedBuilder {
            seed: ObligationSeed {
                owner: CoreItemId::new(0),
                kind,
                goal,
                context: Vec::new(),
                local_path: LocalProofOrProgramPath::new(local_path),
                label: None,
                semantic_origin: NormalizedSemanticOrigin::new(semantic_origin),
                provenance: vec![CoreProvenance::new(
                    CoreProvenancePhase::ProofSkeleton,
                    CoreProvenanceKey::new(local_path),
                )],
                source: source_ref(source),
                core_refs: goal.map(CoreNodeRef::Formula).into_iter().collect(),
                status: ObligationSeedStatus::Active,
                diagnostics: Vec::new(),
            },
        }
    }

    struct ObligationSeedBuilder {
        seed: ObligationSeed,
    }

    impl ObligationSeedBuilder {
        fn with_context(mut self, context: Vec<CoreFormulaId>) -> Self {
            self.seed.context = context;
            self
        }

        fn with_label(mut self, label: &str) -> Self {
            self.seed.label = Some(CoreLabelRef::new(label));
            self
        }

        fn with_core_ref(mut self, reference: CoreNodeRef) -> Self {
            self.seed.core_refs.push(reference);
            self
        }

        fn with_provenance_key(mut self, key: &str) -> Self {
            self.seed.provenance.push(CoreProvenance::new(
                CoreProvenancePhase::Generated,
                CoreProvenanceKey::new(key),
            ));
            self
        }

        fn with_status(mut self, status: ObligationSeedStatus) -> Self {
            self.seed.status = status;
            self
        }

        fn with_diagnostics(mut self, diagnostics: Vec<CoreDiagnosticId>) -> Self {
            self.seed.diagnostics = diagnostics;
            self
        }
    }

    impl From<ObligationSeedBuilder> for ObligationSeed {
        fn from(builder: ObligationSeedBuilder) -> Self {
            builder.seed
        }
    }

    fn source_ref(source: mizar_session::SourceId) -> CoreSourceRef {
        CoreSourceRef::direct(SourceRange {
            source_id: source,
            start: 0,
            end: 10,
        })
        .with_provenance(vec![CoreProvenance::new(
            CoreProvenancePhase::Generated,
            CoreProvenanceKey::new("source"),
        )])
    }

    fn generated_source_ref() -> CoreSourceRef {
        CoreSourceRef::generated(GeneratedFrom {
            owner: CoreNodeRef::Item(CoreItemId::new(0)),
            kind: GeneratedOriginKind::TypePredicate,
            key: GeneratedOriginKey::new("generated-source"),
            reason: CoreProvenanceKey::new("generated"),
        })
    }

    fn sample_source_id() -> mizar_session::SourceId {
        InMemorySessionIdAllocator::new()
            .next_source_id(sample_snapshot_id())
            .expect("source id")
    }

    fn sample_snapshot_id() -> BuildSnapshotId {
        BuildSnapshotId::from_published_schema_str(
            "mizar-session-build-snapshot-v1:\
             2222222222222222222222222222222222222222222222222222222222222222",
        )
        .expect("snapshot id")
    }

    #[test]
    fn generated_source_refs_remain_unranged() {
        let source = generated_source_ref();
        assert_eq!(source_range(&source), None);
    }
}
