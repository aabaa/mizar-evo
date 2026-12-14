//! Finite Boolean execution judgments, independent of native execution.
use crate::checker::{TgFiniteOrdinals, boolean_profile};
use mizar_core::{
    control_flow::{BasicBlockId, ControlFlowIr, ControlFlowOutput, ControlFlowTerminator as Exit},
    core_ir::{CoreAlgorithm, CoreFormulaId, CoreFormulaKind, CoreIr, CoreTermKind, CoreVarId},
};
use mizar_session::{Hash, SourceRange};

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

// The guarded parameter is the entire immutable state. The profile excludes
// assignments, calls, captures, failure and attached checks before this walk.
fn trace(
    core: &CoreIr,
    algorithm: &CoreAlgorithm,
    flow: &ControlFlowIr,
    ordinals: &TgFiniteOrdinals,
    input: u8,
) -> Option<(u8, Vec<BasicBlockId>)> {
    let value = |id| match &core.terms().get(id)?.kind {
        CoreTermKind::Var(variable) if *variable == algorithm.params[0].var => Some(input),
        CoreTermKind::Numeral(text) => ordinals.numeral(text),
        _ => None,
    };
    let mut block = flow.entry;
    let mut path = Vec::new();
    while !path.contains(&block) {
        path.push(block);
        match flow.blocks.get(block)?.terminator {
            Exit::Goto(next) => block = next,
            Exit::Branch {
                condition,
                then_block,
                else_block,
            } => {
                let CoreFormulaKind::Equals { left, right } = core.formulas().get(condition)?.kind
                else {
                    return None;
                };
                block = if ordinals.equals(value(left)?, value(right)?)? {
                    then_block
                } else {
                    else_block
                };
            }
            Exit::Return(Some(term)) => return Some((value(term)?, path)),
            _ => return None,
        }
    }
    None
}

/// E2/E4 exhaust the complete input guard. Retain paths as candidate steps only.
pub fn boolean_paths(
    core: &CoreIr,
    cfg: &ControlFlowOutput,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
) -> Option<[(u8, Vec<BasicBlockId>); 2]> {
    let (algorithm, flow) = boolean_profile(core, cfg, mode, ordinals)?;
    let check = |input| {
        let (returned, path) = trace(core, algorithm, flow, ordinals, input)?;
        ordinals
            .equals(returned, input)?
            .then_some((returned, path))
    };
    Some([check(0)?, check(1)?])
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
    let (returned, path) =
        trace(core, algorithm, flow, ordinals, u8::from(input)).ok_or("e5.transition")?;
    if path != record.path {
        return Err("e5.transition");
    }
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
