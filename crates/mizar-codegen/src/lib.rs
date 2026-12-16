//! Rust emission for the authenticated Boolean CFG and optional native value operations.
#![forbid(unsafe_code)]

use mizar_core::{
    control_flow::{
        ControlFlowIr, ControlFlowStatementPlacement as Placement, ControlFlowTerminator as Exit,
    },
    core_ir::{
        CheckRun, CoreAlgorithmStmtId, CoreAlgorithmStmtKind as S, CoreFormulaKind,
        CoreSourceAnchor, CoreSourceRef, CoreTermKind,
    },
};
use mizar_session::SourceAnchor;
use mizar_vc::generator::BooleanAlgorithmValidation;
use std::ops::Range;

type SourceMap = Vec<(usize, Range<usize>)>;

/// Rust operations on the standard Seq[Nat] representation (§3.0).
/// Availability here grants no source declaration or executable admission.
#[cfg(feature = "nat-sequence")]
pub mod nat_sequence {
    use rug::Integer;

    fn validate(values: &[Integer]) -> Result<(), &'static str> {
        if values.iter().any(Integer::is_negative) {
            return Err("negative Nat element");
        }
        Ok(())
    }

    /// Transfer the sequence and its new element, retaining the original prefix.
    pub fn append(mut values: Vec<Integer>, value: Integer) -> Result<Vec<Integer>, &'static str> {
        validate(&values)?;
        if value.is_negative() {
            return Err("negative Nat element");
        }
        values.push(value);
        Ok(values)
    }

    pub fn len(values: &[Integer]) -> Result<Integer, &'static str> {
        validate(values)?;
        Ok(Integer::from(values.len()))
    }

    pub fn last_index(values: &[Integer]) -> Result<Option<Integer>, &'static str> {
        let n = len(values)?;
        Ok((!n.is_zero()).then(|| n - 1))
    }

    /// A valid Nat too large for usize is beyond every Vec index.
    pub fn get<'a>(
        values: &'a [Integer],
        index: &Integer,
    ) -> Result<Option<&'a Integer>, &'static str> {
        validate(values)?;
        if index.is_negative() {
            return Err("negative Nat index");
        }
        Ok(index.to_usize().and_then(|i| values.get(i)))
    }
}

/// Return a direct Rust export and its line-to-source byte ranges.
pub fn emit_boolean(
    checked: &BooleanAlgorithmValidation<'_>,
    supervised: bool,
    optional_checks: bool,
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
    let flow = cfg
        .flows
        .get(*cfg.flow_map.get(&id).ok_or_else(invalid)?)
        .ok_or_else(invalid)?;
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
    // Discover helpers only from retained operands. Proof-only dependencies
    // stay bound by validation but have no Rust body or invocation.
    let mut dependencies = Vec::new();
    sequence(
        checked,
        flow,
        &algorithm.statements,
        2,
        &mut dependencies,
        (supervised, optional_checks),
        &mut emit,
    )?;
    // Private Rust items share the root's namespace for this invocation. The
    // export's source map belongs to the root, never project child offsets onto it.
    let mut index = 0;
    while let Some(&child) = dependencies.get(index) {
        let (core, cfg, _) = child.program();
        let (id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
        let flow = cfg
            .flows
            .get(*cfg.flow_map.get(&id).ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        rust.push_str(&format!(
            "        fn child{index}(input: &bool) -> bool {{\n"
        ));
        sequence(
            child,
            flow,
            &algorithm.statements,
            3,
            &mut dependencies,
            (supervised, optional_checks),
            &mut |line, _| {
                rust.push_str(&line);
                rust.push('\n');
                Ok(())
            },
        )?;
        rust.push_str("        }\n");
        index += 1;
    }
    rust.push_str("    }\n}\n");
    Ok((rust, map))
}

// Use the structured regions of the checked CFG to emit each continuation
// exactly once. A join after a branch must see the writes on the taken edge.
fn sequence<'a>(
    checked: &'a BooleanAlgorithmValidation<'a>,
    flow: &ControlFlowIr,
    body: &[CoreAlgorithmStmtId],
    depth: usize,
    dependencies: &mut Vec<&'a BooleanAlgorithmValidation<'a>>,
    execution: (bool, bool),
    emit: &mut impl FnMut(String, &CoreSourceRef) -> Result<(), String>,
) -> Result<(), String> {
    let (supervised, optional_checks) = execution;
    let invalid = || "boolean.unsupported_projection".to_owned();
    let (core, _, _) = checked.program();
    let parameter = core
        .algorithms()
        .get(flow.algorithm)
        .ok_or_else(invalid)?
        .params
        .first()
        .ok_or_else(invalid)?
        .var;
    let slot = |var| {
        flow.locals
            .iter()
            .filter(|(_, local)| !local.ghost)
            .position(|(_, local)| local.binder.var == var)
            .ok_or_else(invalid)
    };
    let term = |mut id, dependencies: &mut Vec<&'a BooleanAlgorithmValidation<'a>>| {
        let mut calls = Vec::new();
        let mut value = loop {
            match &core.terms().get(id).ok_or_else(invalid)?.kind {
                CoreTermKind::Var(v) if *v == parameter => break "*input".to_owned(),
                CoreTermKind::Var(v) => break format!("v{}", slot(*v)?),
                CoreTermKind::Numeral(n) if n == "0" => break "false".into(),
                CoreTermKind::Numeral(n) if n == "1" => break "true".into(),
                CoreTermKind::Apply { functor, args } => {
                    let [arg] = args.as_slice() else {
                        return Err(invalid());
                    };
                    let child = checked
                        .dependencies()
                        .iter()
                        .copied()
                        .find(|d| {
                            d.program()
                                .0
                                .algorithms()
                                .iter()
                                .any(|(_, a)| &a.symbol == functor)
                        })
                        .ok_or_else(invalid)?;
                    let index = dependencies
                        .iter()
                        .position(|dep| {
                            dep.program().0.module_id() == child.program().0.module_id()
                        })
                        .unwrap_or_else(|| {
                            dependencies.push(child);
                            dependencies.len() - 1
                        });
                    calls.push(index);
                    id = *arg;
                }
                _ => return Err(invalid()),
            }
        };
        for index in calls.into_iter().rev() {
            value = if supervised {
                // Evaluate the operand before charging the callee's entry.
                format!("crate::invoke(child{index}, &{value})")
            } else {
                format!("child{index}(&{value})")
            };
        }
        Ok(value)
    };
    let pad = "    ".repeat(depth);
    for id in body {
        let stmt = core.algorithm_statements().get(*id).ok_or_else(invalid)?;
        let source = &stmt.source;
        let placement = flow
            .source_map
            .statement_placements
            .get(id)
            .ok_or_else(invalid)?;
        match (&stmt.kind, placement) {
            (S::Let { ghost: true, .. }, Placement::LocalBinding { .. }) => continue,
            (S::AssignLocal { target, .. }, Placement::Block { .. })
                if flow
                    .locals
                    .iter()
                    .any(|(_, l)| l.ghost && l.binder.var == *target) =>
            {
                continue;
            }
            (
                S::Let {
                    binder,
                    value: Some(value),
                    ghost: false,
                },
                Placement::LocalBinding { .. },
            ) => {
                let modifier = if binder.role.as_str() == "local:var" {
                    "mut "
                } else {
                    ""
                };
                emit(
                    format!(
                        "{pad}let {modifier}v{} = {};",
                        slot(binder.var)?,
                        term(*value, dependencies)?
                    ),
                    source,
                )?;
            }
            (S::AssignLocal { target, value }, Placement::Block { .. }) => {
                emit(
                    format!(
                        "{pad}v{} = {};",
                        slot(*target)?,
                        term(*value, dependencies)?
                    ),
                    source,
                )?;
            }
            (kind, Placement::Terminator { block }) => {
                let exit = &flow.blocks.get(*block).ok_or_else(invalid)?.terminator;
                match (kind, exit) {
                    (S::Return(_), Exit::Return(Some(value))) => {
                        let algorithm =
                            core.algorithms().get(flow.algorithm).ok_or_else(invalid)?;
                        if !algorithm.contracts.recipes.iter().any(|recipe| {
                            recipe.run == CheckRun::Mandatory
                                || (recipe.run == CheckRun::Optional && optional_checks)
                        }) {
                            emit(
                                format!("{pad}return {};", term(*value, dependencies)?),
                                source,
                            )?;
                            continue;
                        }
                        let result = slot(algorithm.result.as_ref().ok_or_else(invalid)?.var)?;
                        emit(
                            format!("{pad}let v{result} = {};", term(*value, dependencies)?),
                            source,
                        )?;
                        for mode in [CheckRun::Mandatory, CheckRun::Optional] {
                            if mode == CheckRun::Optional && !optional_checks {
                                continue;
                            }
                            for recipe in
                                algorithm.contracts.recipes.iter().filter(|r| r.run == mode)
                            {
                                if supervised {
                                    emit(
                                        format!(
                                            "{pad}crate::checking({}u64, {}u32, || {{",
                                            recipe.timeout_ms.unwrap_or(30_000),
                                            recipe.nest.unwrap_or(1024),
                                        ),
                                        source,
                                    )?;
                                }
                                for root in &recipe.roots {
                                    let reject = if supervised {
                                        format!("crate::reject({})", mode == CheckRun::Optional)
                                    } else {
                                        format!(
                                            "::std::panic::panic_any({:?})",
                                            if mode == CheckRun::Optional {
                                                "optional check rejected"
                                            } else {
                                                "mandatory check rejected"
                                            }
                                        )
                                    };
                                    emit(
                                        format!(
                                            "{pad}if !({}) {{ {reject}; }}",
                                            term(*root, dependencies)?
                                        ),
                                        source,
                                    )?;
                                }
                                if supervised {
                                    emit(format!("{pad}}});"), source)?;
                                }
                            }
                        }
                        emit(format!("{pad}return v{result};"), source)?;
                    }
                    (S::Fail, Exit::Fail) => {
                        let CoreSourceAnchor::SourceRange(site) = source.anchor else {
                            return Err(invalid());
                        };
                        let source_arena = checked.source().arena();
                        let (_, fail) = source_arena
                            .iter()
                            .find(|(_, node)| {
                                node.origin().anchor() == &SourceAnchor::Range(site)
                                    && node.children().len() == 5
                            })
                            .ok_or_else(invalid)?;
                        let token = source_arena.node(fail.children()[2]).ok_or_else(invalid)?;
                        let SourceAnchor::Range(range) = token.origin().anchor() else {
                            return Err(invalid());
                        };
                        let literal = checked
                            .source()
                            .source_context()
                            .ok_or_else(invalid)?
                            .source_text
                            .get(range.start..range.end)
                            .ok_or_else(invalid)?;
                        // Decode only the validated string token. Quote the resulting
                        // value as Rust data and keep it distinct from ordinary panics.
                        let mut chars = literal[1..literal.len() - 1].chars();
                        let mut message = String::new();
                        while let Some(ch) = chars.next() {
                            message.push(if ch == '\\' {
                                chars.next().ok_or_else(invalid)?
                            } else {
                                ch
                            });
                        }
                        emit(
                            format!("{pad}::std::panic::panic_any(({message:?},));"),
                            source,
                        )?;
                    }
                    (
                        S::If {
                            then_body,
                            else_body,
                            ..
                        },
                        Exit::Branch { condition, .. },
                    ) => {
                        let formula = |id| core.formulas().get(id).map(|f| &f.kind);
                        let (condition, op) = match formula(*condition) {
                            Some(CoreFormulaKind::Not(id)) => (*id, "!="),
                            _ => (*condition, "=="),
                        };
                        let Some(CoreFormulaKind::Equals { left, right }) = formula(condition)
                        else {
                            return Err(invalid());
                        };
                        emit(
                            format!(
                                "{pad}if {} {op} {} {{",
                                term(*left, dependencies)?,
                                term(*right, dependencies)?
                            ),
                            source,
                        )?;
                        sequence(
                            checked,
                            flow,
                            then_body,
                            depth + 1,
                            dependencies,
                            execution,
                            emit,
                        )?;
                        if !else_body.is_empty() {
                            emit(format!("{pad}}} else {{"), source)?;
                            sequence(
                                checked,
                                flow,
                                else_body,
                                depth + 1,
                                dependencies,
                                execution,
                                emit,
                            )?;
                        }
                        emit(format!("{pad}}}"), source)?;
                    }
                    _ => return Err(invalid()),
                }
            }
            _ => return Err(invalid()),
        }
    }
    Ok(())
}
