//! Untrusted, opt-in projections for doc/design/x1_stage1_preparation.md
//! and doc/design/task_contracts/en/X1-STAGE1-PREP.md. No acceptance entry.
use crate::{
    kernel_evidence_handoff::build_source_algorithm_return_kernel_handoff,
    vc_ir::{GenerationSchemaVersion, VcSet},
};
use mizar_core::core_ir::{CoreAlgorithmStmtKind, CoreFormulaKind, CoreIr, CoreTermKind};

use mizar_core::core_ir::CoreVarId;

/// The producer never receives mutable access to the observer's input.
pub struct ReturnSnapshot {
    owner: mizar_resolve::resolved_ast::SymbolId,
    result: CoreVarId,
    parameter: CoreVarId,
    handoff: crate::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    provenance: String,
}

impl ReturnSnapshot {
    pub fn export(
        core: &CoreIr,
        vcs: &VcSet,
        generation: &GenerationSchemaVersion,
        source: &mizar_session::LoadedSource,
    ) -> Result<Self, String> {
        let [vc] = vcs.vcs() else {
            return Err("ambiguous return VC".into());
        };
        let handoff = build_source_algorithm_return_kernel_handoff(core, vcs, vc.id, generation)?;

        let (_, algo) = core.algorithms().iter().next().ok_or("missing Algorithm")?;
        let parameter = &algo.params[0];
        let result = algo.result.as_ref().ok_or("missing result")?;
        let original = core
            .formulas()
            .get(algo.contracts.ensures[0])
            .ok_or("missing postcondition")?;
        let CoreFormulaKind::Equals { left, right } = original.kind else {
            return Err("unsupported postcondition".into());
        };
        let statement = core
            .algorithm_statements()
            .get(algo.statements[0])
            .ok_or("missing return")?;
        let CoreAlgorithmStmtKind::Return(Some(actual)) = statement.kind else {
            return Err("missing assignment".into());
        };
        for (term, var) in [
            (left, result.var),
            (right, parameter.var),
            (actual, parameter.var),
        ] {
            if core.terms().get(term).map(|t| &t.kind) != Some(&CoreTermKind::Var(var)) {
                return Err("unsupported return correspondence".into());
            }
        }
        if source.source_id != core.source_id()
            || source.module_path != *core.module_id().path()
            || source.package_id != *core.module_id().package()
            || !algo.contracts.requires.is_empty()
            || source.source_hash != mizar_session::hash_text(&source.text)
        {
            return Err("missing or foreign authority".into());
        }
        Ok(Self {
            owner: algo.symbol.clone(),
            result: result.var,
            parameter: parameter.var,
            handoff,
            provenance: format!("{algo:?} {statement:?} {original:?} {vc:?}"),
        })
    }
    pub fn handoff(&self) -> &crate::kernel_evidence_handoff::VcKernelEvidenceHandoff {
        &self.handoff
    }
    pub fn provenance(&self) -> &str {
        &self.provenance
    }
    pub fn owner(&self) -> &mizar_resolve::resolved_ast::SymbolId {
        &self.owner
    }

    /// Simultaneous assignment, then ordered equality operands. The handoff
    /// already checked each operand against the parameter's scoped identity.
    pub fn reflexivity(&self) -> ([(CoreVarId, CoreVarId); 1], [CoreVarId; 2]) {
        (
            [(self.result, self.parameter)],
            [self.parameter, self.parameter],
        )
    }
}
pub mod theorems;
