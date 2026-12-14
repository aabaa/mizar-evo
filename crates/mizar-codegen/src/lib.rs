//! Rust emission for the authenticated Boolean fragment of the shared CFG.
#![forbid(unsafe_code)]

use mizar_core::{
    control_flow::{ControlFlowStatementPlacement as Placement, ControlFlowTerminator as Exit},
    core_ir::{CoreFormulaKind, CoreSourceAnchor, CoreSourceRef, CoreTermKind},
};
use mizar_vc::generator::BooleanAlgorithmValidation;
use std::ops::Range;

type SourceMap = Vec<(usize, Range<usize>)>;

/// Return a direct Rust export and its line-to-source byte ranges.
pub fn emit_boolean(
    checked: &BooleanAlgorithmValidation<'_>,
) -> Result<(String, SourceMap), String> {
    let invalid = || "boolean.unsupported_projection".to_owned();
    checked.runtime_context().ok_or_else(invalid)?;
    let (core, cfg, name) = checked.program();
    let module = core.module_id().path().as_str();
    for ident in [module, name] {
        if !ident.starts_with(|c: char| c == '_' || c.is_ascii_alphabetic())
            || !ident.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
            || matches!(ident, "_" | "self" | "Self" | "super" | "crate")
        {
            return Err(invalid());
        }
    }
    let (id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let [parameter] = algorithm.params.as_slice() else {
        return Err(invalid());
    };
    let flow = cfg
        .flows
        .get(*cfg.flow_map.get(&id).ok_or_else(invalid)?)
        .ok_or_else(invalid)?;
    let term = |id| match &core.terms().get(id).ok_or_else(invalid)?.kind {
        CoreTermKind::Var(var) if *var == parameter.var => Ok("*input"),
        CoreTermKind::Numeral(n) if n == "0" => Ok("false"),
        CoreTermKind::Numeral(n) if n == "1" => Ok("true"),
        _ => Err(invalid()),
    };
    let exit = |mut block| {
        for _ in 0..flow.blocks.len() {
            let current = flow.blocks.get(block).ok_or_else(invalid)?;
            if let Exit::Goto(next) = current.terminator {
                block = next;
                continue;
            }
            let (statement, _) = flow
                .source_map
                .statement_placements
                .iter()
                .find(|(_, p)| **p == Placement::Terminator { block })
                .ok_or_else(invalid)?;
            let source = core
                .source_map()
                .algorithm_sources
                .get(statement)
                .ok_or_else(invalid)?;
            return Ok((&current.terminator, source));
        }
        Err(invalid())
    };
    let mut rust = format!("pub mod r#{module} {{\n");
    let mut map = Vec::new();
    let mut emit = |line: String, source: &CoreSourceRef| {
        let CoreSourceAnchor::SourceRange(range) = source.anchor else {
            return Err(invalid());
        };
        if range.source_id != core.source_id() || range.start >= range.end {
            return Err(invalid());
        }
        map.push((map.len() + 2, range.start..range.end));
        rust.push_str(&line);
        rust.push('\n');
        Ok(())
    };
    emit(
        format!("    pub fn r#{name}(input: &bool) -> bool {{"),
        &algorithm.source,
    )?;
    let (first, source) = exit(flow.entry)?;
    match first {
        Exit::Return(Some(value)) => emit(format!("        return {};", term(*value)?), source)?,
        Exit::Branch {
            condition,
            then_block,
            else_block,
        } => {
            let CoreFormulaKind::Equals { left, right } =
                core.formulas().get(*condition).ok_or_else(invalid)?.kind
            else {
                return Err(invalid());
            };
            emit(
                format!("        if {} == {} {{", term(left)?, term(right)?),
                source,
            )?;
            for block in [then_block, else_block] {
                if block == else_block {
                    emit("        } else {".into(), source)?;
                }
                let (Exit::Return(Some(value)), at) = exit(*block)? else {
                    return Err(invalid());
                };
                emit(format!("            return {};", term(*value)?), at)?;
            }
            emit("        }".into(), source)?;
        }
        _ => return Err(invalid()),
    }
    rust.push_str("    }\n}\n");
    Ok((rust, map))
}
