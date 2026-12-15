//! Finite Boolean execution judgments, independent of native execution.
use crate::checker::{TgFiniteOrdinals, boolean_guard, boolean_profile, check_boolean_pairing};
use mizar_core::{
    control_flow::{BasicBlockId, ControlFlowIr, ControlFlowOutput, ControlFlowTerminator as Exit},
    core_ir::{
        CoreAlgorithm, CoreAlgorithmStmtKind as S, CoreFormulaId, CoreFormulaKind, CoreIr,
        CoreTermId, CoreTermKind, CoreVarId,
    },
};
use mizar_session::{Hash, SourceRange};
use std::collections::{BTreeMap, BTreeSet};

/// Untrusted candidate. The source site and context must also be supplied independently.
#[derive(Clone, Debug)]
pub struct BooleanDerivation {
    pub rule: u32,
    pub context: Hash,
    pub site: SourceRange,
    pub input: bool,
    pub path: Vec<BasicBlockId>,
    pub result: bool,
}

// Only Kernel-derived paths for earlier declarations in this acyclic program.
// The finite deterministic fragment has one path per admitted input. This is
// neither a uniqueness premise for arbitrary Algorithms nor E5 evidence.
type Children<'a> = [(&'a CoreAlgorithm, [BooleanPath; 2])];

fn value(
    core: &CoreIr,
    mut id: CoreTermId,
    store: &BTreeMap<CoreVarId, u8>,
    ordinals: &TgFiniteOrdinals,
    children: &Children<'_>,
) -> Result<Option<u8>, &'static str> {
    let mut calls = Vec::new();
    let mut actual = loop {
        match &core.terms().get(id).ok_or("boolean.transition")?.kind {
            CoreTermKind::Var(variable) => break *store.get(variable).ok_or("boolean.frame")?,
            CoreTermKind::Numeral(text) => break ordinals.numeral(text).ok_or("boolean.guard")?,
            CoreTermKind::Apply { functor, args } => {
                let (_, paths) = children
                    .iter()
                    .find(|(a, _)| &a.symbol == functor)
                    .ok_or("boolean.call_target")?;
                calls.push(paths);
                id = args[0];
            }
            _ => return Err("boolean.transition"),
        }
    };
    for paths in calls.into_iter().rev() {
        let (outcome, path) = &paths[usize::from(actual)];
        if path.is_empty() {
            return Err("boolean.call_precondition");
        }
        let Some(result) = outcome else {
            return Ok(None);
        };
        actual = *result;
    }
    Ok(Some(actual))
}

// Executable clauses are equality with any finite prefix of Not. Complete
// storage guards are checked separately against the admitted Mode definition.
fn formula(
    core: &CoreIr,
    id: CoreFormulaId,
    store: &BTreeMap<CoreVarId, u8>,
    ordinals: &TgFiniteOrdinals,
    children: &Children<'_>,
) -> Result<Option<bool>, &'static str> {
    match core.formulas().get(id).ok_or("boolean.profile")?.kind {
        CoreFormulaKind::Equals { left, right } => {
            let Some(a) = value(core, left, store, ordinals, children)? else {
                return Ok(None);
            };
            let Some(b) = value(core, right, store, ordinals, children)? else {
                return Ok(None);
            };
            ordinals.equals(a, b).map(Some).ok_or("boolean.guard")
        }
        CoreFormulaKind::Not(child) => {
            Ok(formula(core, child, store, ordinals, children)?.map(|v| !v))
        }
        _ => Err("boolean.profile"),
    }
}

fn term_scope(
    core: &CoreIr,
    mut id: CoreTermId,
    scope: &BTreeMap<CoreVarId, bool>,
    ordinals: &TgFiniteOrdinals,
    executable: bool,
) -> bool {
    while executable
        && let Some(CoreTermKind::Apply { args, .. }) = core.terms().get(id).map(|t| &t.kind)
    {
        id = args[0];
    }
    match core.terms().get(id).map(|t| &t.kind) {
        Some(CoreTermKind::Var(var)) => scope.contains_key(var),
        Some(CoreTermKind::Numeral(text)) => ordinals.numeral(text).is_some(),
        _ => false,
    }
}

fn formula_scope(
    core: &CoreIr,
    id: CoreFormulaId,
    scope: &BTreeMap<CoreVarId, bool>,
    ordinals: &TgFiniteOrdinals,
    executable: bool,
) -> bool {
    match core.formulas().get(id).map(|f| &f.kind) {
        Some(CoreFormulaKind::Equals { left, right }) => {
            term_scope(core, *left, scope, ordinals, executable)
                && term_scope(core, *right, scope, ordinals, executable)
        }
        Some(CoreFormulaKind::Not(child)) => {
            formula_scope(core, *child, scope, ordinals, executable)
        }
        _ => false,
    }
}

pub(crate) fn state_profile<'a>(
    core: &'a CoreIr,
    cfg: &'a ControlFlowOutput,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
    children: &Children<'_>,
) -> Result<(&'a CoreAlgorithm, &'a ControlFlowIr), &'static str> {
    let mut algorithms = core.algorithms().iter();
    let (algorithm_id, algorithm) = algorithms.next().ok_or("boolean.profile")?;
    let [parameter] = algorithm.params.as_slice() else {
        return Err("boolean.profile");
    };
    let result = algorithm.result.as_ref().ok_or("boolean.profile")?;
    if algorithms.next().is_some()
        || core.has_error_nodes()
        || !core.diagnostics().is_empty()
        || core.items().len() != 1
        || !core.definitions().is_empty()
        || !core.proofs().is_empty()
        || !core.generated().is_empty()
        || core.terms().len() > 512
        || core.formulas().len() > 1024
        || core.algorithm_statements().len() > 256
        || !algorithm.diagnostics.is_empty()
        || !algorithm.ghost_effects.is_empty()
        || parameter.role.as_str() != "parameter"
        || result.role.as_str() != "result"
        || parameter.var == result.var
        || !algorithm.contracts.invariants.is_empty()
        || !algorithm.contracts.assertions.is_empty()
        || !algorithm.contracts.decreasing.is_empty()
    {
        return Err("boolean.profile");
    }
    // Check all graphs, including unused nodes, before any recursive walk or
    // CFG rebuilding. Formula ids increase strictly with their dependencies.
    for (id, term) in core.terms().iter() {
        if let CoreTermKind::Apply { functor, args } = &term.kind {
            if !matches!(args.as_slice(), [arg] if arg.index() < id.index())
                || !children.iter().any(|(a, _)| &a.symbol == functor)
            {
                return Err("boolean.call_target");
            }
            continue;
        }
        if !matches!(&term.kind, CoreTermKind::Var(_))
            && !matches!(&term.kind, CoreTermKind::Numeral(text) if ordinals.numeral(text).is_some())
        {
            return Err("boolean.profile");
        }
    }
    for (id, node) in core.formulas().iter() {
        let children = match &node.kind {
            CoreFormulaKind::And(parts) | CoreFormulaKind::Or(parts) => parts.as_slice(),
            CoreFormulaKind::Not(child) => std::slice::from_ref(child),
            CoreFormulaKind::Equals { left, right }
                if core.terms().get(*left).is_some() && core.terms().get(*right).is_some() =>
            {
                &[]
            }
            CoreFormulaKind::TypePred { subject, ty }
                if core.terms().get(*subject).is_some() && ty.as_str() == mode =>
            {
                &[]
            }
            _ => return Err("boolean.profile"),
        };
        if children.iter().any(|child| child.index() >= id.index()) {
            return Err("boolean.profile");
        }
    }
    for binder in [parameter, result] {
        if !binder
            .ty_guard
            .is_some_and(|guard| boolean_guard(core, guard, binder.var, mode, ordinals))
        {
            return Err("boolean.guard");
        }
    }
    let scope = BTreeMap::from([(parameter.var, false)]);
    if !algorithm
        .contracts
        .requires
        .iter()
        .all(|clause| formula_scope(core, *clause, &scope, ordinals, false))
    {
        return Err("boolean.profile");
    }
    let mut terminal_scope = scope.clone();
    terminal_scope.insert(result.var, false);
    if !algorithm.contracts.ensures.iter().all(|clause| {
        Some(*clause) == result.ty_guard
            || formula_scope(core, *clause, &terminal_scope, ordinals, false)
    }) {
        return Err("boolean.profile");
    }
    let mut variables = BTreeSet::from([parameter.var, result.var]);
    let mut seen = BTreeSet::new();
    let mut pending = vec![(algorithm.statements.as_slice(), scope, false)];
    while let Some((body, mut scope, nested)) = pending.pop() {
        for id in body {
            if !seen.insert(*id) {
                return Err("boolean.profile");
            }
            let statement = core
                .algorithm_statements()
                .get(*id)
                .ok_or("boolean.profile")?;
            if statement.owner != algorithm_id || !statement.diagnostics.is_empty() {
                return Err("boolean.profile");
            }
            match &statement.kind {
                S::Let {
                    binder,
                    value: Some(value),
                    ghost,
                } => {
                    if !matches!(binder.role.as_str(), "local:var" | "local:const")
                        || nested
                            && (*ghost
                                || binder.role.as_str() != "local:const"
                                || binder.source_name.is_some())
                        || !term_scope(core, *value, &scope, ordinals, true)
                        || !variables.insert(binder.var)
                    {
                        return Err("boolean.profile");
                    }
                    if !binder
                        .ty_guard
                        .is_some_and(|guard| boolean_guard(core, guard, binder.var, mode, ordinals))
                    {
                        return Err("boolean.guard");
                    }
                    scope.insert(binder.var, binder.role.as_str() == "local:var");
                }
                S::AssignLocal { target, value } => {
                    if scope.get(target) != Some(&true)
                        || !term_scope(core, *value, &scope, ordinals, true)
                    {
                        return Err("boolean.frame");
                    }
                }
                S::If {
                    condition,
                    then_body,
                    else_body,
                } => {
                    if !formula_scope(core, *condition, &scope, ordinals, true) {
                        return Err("boolean.profile");
                    }
                    for branch in [then_body, else_body] {
                        pending.push((branch.as_slice(), scope.clone(), true));
                    }
                }
                S::Return(Some(term)) if term_scope(core, *term, &scope, ordinals, true) => {}
                S::Fail => {}
                _ => return Err("boolean.profile"),
            }
        }
    }
    if seen.len() != core.algorithm_statements().len()
        || core.terms().iter().any(
            |(_, term)| matches!(&term.kind, CoreTermKind::Var(var) if !variables.contains(var)),
        )
    {
        return Err("boolean.profile");
    }
    check_boolean_pairing(core, ordinals).ok_or("boolean.pairing")?;
    // Exact rebuilding covers every branch and all joins, initialization,
    // conservative MayWrite, frame effects and contexts, even off-domain paths.
    if cfg != &mizar_core::control_flow::build_control_flow_ir(core) {
        return Err("boolean.frame");
    }
    let flow = cfg
        .flows
        .get(*cfg.flow_map.get(&algorithm_id).ok_or("boolean.frame")?)
        .ok_or("boolean.frame")?;
    if flow.algorithm != algorithm_id || !flow.diagnostics.is_empty() || flow.blocks.len() > 1024 {
        return Err("boolean.frame");
    }
    Ok((algorithm, flow))
}

/// A normal result and visited blocks. An empty path excludes the input.
/// A nonempty path without a result ends in semantic failure.
pub type BooleanPath = (Option<u8>, Vec<BasicBlockId>);

// Run only the validated finite transition relation. Every read consults the
// current store; const copies retain their captured value across later writes.
fn trace(
    core: &CoreIr,
    algorithm: &CoreAlgorithm,
    flow: &ControlFlowIr,
    ordinals: &TgFiniteOrdinals,
    input: u8,
    children: &Children<'_>,
    erase: bool,
) -> Result<BooleanPath, &'static str> {
    let mut store = BTreeMap::from([(algorithm.params[0].var, input)]);
    let mut block = flow.entry;
    let mut path = Vec::new();
    while !path.contains(&block) {
        path.push(block);
        let node = flow.blocks.get(block).ok_or("boolean.transition")?;
        for id in &node.statements {
            let statement = &core
                .algorithm_statements()
                .get(*id)
                .ok_or("boolean.transition")?
                .kind;
            let (target, term, initializing) = match statement {
                S::Let {
                    binder,
                    value: Some(term),
                    ..
                } => (binder.var, term, true),
                S::AssignLocal { target, value } => (*target, value, false),
                S::If { .. } | S::Return(_) | S::Fail => continue,
                _ => return Err("boolean.transition"),
            };
            let ghost = flow
                .ghost_effects
                .ghost_assignment_effects
                .iter()
                .any(|effect| {
                    flow.assignment_effects
                        .get(*effect)
                        .is_some_and(|e| e.statement == *id)
                });
            if erase && ghost {
                continue;
            }
            let Some(actual) = value(core, *term, &store, ordinals, children)? else {
                if ghost {
                    return Err("boolean.ghost_return");
                }
                return Ok((None, path));
            };
            if store.insert(target, actual).is_none() != initializing {
                return Err("boolean.frame");
            }
        }
        match node.terminator {
            Exit::Goto(next) => block = next,
            Exit::Branch {
                condition,
                then_block,
                else_block,
            } => {
                let Some(branch) = formula(core, condition, &store, ordinals, children)? else {
                    return Ok((None, path));
                };
                block = if branch { then_block } else { else_block };
            }
            Exit::Return(Some(term)) => {
                return Ok((value(core, term, &store, ordinals, children)?, path));
            }
            Exit::Fail => return Ok((None, path)),
            _ => return Err("boolean.transition"),
        }
    }
    Err("boolean.transition")
}

/// Exhaust the complete Boolean guard, conjoining every requires and normal
/// ensures. Empty paths mark excluded inputs; failure retains its actual path.
/// This proves no E5 instance or import eligibility for the extended language.
pub fn boolean_paths(
    core: &CoreIr,
    cfg: &ControlFlowOutput,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
) -> Result<[BooleanPath; 2], &'static str> {
    boolean_program_paths(core, cfg, mode, ordinals, &[])
}

/// Replay the complete dependency-first program. No caller-supplied outcome,
/// interface status or terminating flag can replace a child derivation.
pub fn boolean_program_paths(
    core: &CoreIr,
    cfg: &ControlFlowOutput,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
    dependencies: &[(&CoreIr, &ControlFlowOutput)],
) -> Result<[BooleanPath; 2], &'static str> {
    let mut children = Vec::new();
    let verify = |core: &CoreIr, cfg: &ControlFlowOutput, children: &Children<'_>| {
        let (algorithm, flow) = state_profile(core, cfg, mode, ordinals, children)?;
        if children.iter().any(|(a, _)| a.symbol == algorithm.symbol) {
            return Err("boolean.call_target");
        }
        let check = |input| {
            let mut bindings = BTreeMap::from([(algorithm.params[0].var, input)]);
            for clause in &algorithm.contracts.requires {
                if !formula(core, *clause, &bindings, ordinals, children)?
                    .ok_or("boolean.profile")?
                {
                    return Ok((None, Vec::new()));
                }
            }
            // The rebuilt CFG excludes ghost reads from all ordinary operands.
            // Starting with identical inputs, every retained write and call
            // thus sees the same store projection. Check the actual decisions
            // and terminal outcome again with ghost steps and storage absent.
            let run = |erase| trace(core, algorithm, flow, ordinals, input, children, erase);
            let execution = run(false)?;
            if !flow.ghost_effects.ghost_assignment_effects.is_empty() && run(true)? != execution {
                return Err("boolean.erasure");
            }
            let (returned, path) = execution;
            if let Some(returned) = returned {
                bindings.insert(
                    algorithm.result.as_ref().ok_or("boolean.guard")?.var,
                    returned,
                );
                for clause in &algorithm.contracts.ensures {
                    // Core's no-plain-clause placeholder is this exact already
                    // checked complete result guard, satisfied by the returned bit.
                    if Some(*clause) == algorithm.result.as_ref().and_then(|binder| binder.ty_guard)
                    {
                        continue;
                    }
                    if !formula(core, *clause, &bindings, ordinals, children)?
                        .ok_or("boolean.profile")?
                    {
                        return Err("boolean.e2_postcondition");
                    }
                }
            } else if algorithm.declared_terminating {
                return Err("boolean.e4_failure");
            }
            Ok((returned, path))
        };
        Ok([check(0)?, check(1)?])
    };
    for &(callee, flow) in dependencies {
        let paths = verify(callee, flow, &children)?;
        let (_, row) = callee.algorithms().iter().next().ok_or("boolean.profile")?;
        children.push((row, paths));
    }
    verify(core, cfg, &children)
}

/// T1/T8 instance in the authenticated Core. Both guards and the entire sole
/// ensures are scoped by the same simultaneous terminal substitution.
#[derive(Debug)]
pub struct BooleanClause {
    formulas: [CoreFormulaId; 3],
    bindings: [(CoreVarId, bool); 2],
}

impl BooleanClause {
    pub fn formulas(&self) -> [CoreFormulaId; 3] {
        self.formulas
    }

    pub fn bindings(&self) -> [(CoreVarId, bool); 2] {
        self.bindings
    }

    /// Exact projection of the checked result = parameter conjunct.
    pub fn equality(&self) -> [bool; 2] {
        [self.bindings[1].1, self.bindings[0].1]
    }
}

/// Check the particular return before applying E2. VC supplies the current
/// source/IR association, conservative mode definition and explicit application.
pub fn check_boolean_return(
    core: &CoreIr,
    cfg: &ControlFlowOutput,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
    (context, site, input): (Hash, SourceRange, bool),
    record: &BooleanDerivation,
) -> Result<BooleanClause, &'static str> {
    if record.rule != 1 {
        return Err("e5.rule");
    }
    if record.context != context {
        return Err("e5.context");
    }
    if record.site != site || site.source_id != core.source_id() || site.start >= site.end {
        return Err("e5.occurrence");
    }
    if record.input != input {
        return Err("e5.input");
    }
    let (algorithm, flow) = boolean_profile(core, cfg, mode, ordinals).ok_or("e5.profile")?;
    let (returned, path) = trace(core, algorithm, flow, ordinals, u8::from(input), &[], false)
        .map_err(|_| "e5.transition")?;
    if path != record.path {
        return Err("e5.transition");
    }
    let returned = returned.ok_or("e5.transition")?;
    if returned != u8::from(record.result) {
        return Err("e5.result");
    }
    // The profile checked the exact nominal predicates, 0/1 disjunctions
    // and binder order. Both literal ordinals satisfy their full guards.
    let parameter = &algorithm.params[0];
    let result = algorithm.result.as_ref().ok_or("e5.profile")?;
    if ordinals.equals(returned, u8::from(input)) != Some(true) {
        return Err("e5.postcondition");
    }
    Ok(BooleanClause {
        formulas: [
            parameter.ty_guard.ok_or("e5.guard")?,
            result.ty_guard.ok_or("e5.guard")?,
            algorithm.contracts.ensures[0],
        ],
        bindings: [(parameter.var, input), (result.var, record.result)],
    })
}
