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

    /// An owned Nat prefix. No mutable element references escape validation.
    #[derive(Clone)]
    pub struct Validated(Vec<Integer>);

    impl TryFrom<Vec<Integer>> for Validated {
        type Error = &'static str;

        fn try_from(values: Vec<Integer>) -> Result<Self, Self::Error> {
            validate(&values)?;
            Ok(Self(values))
        }
    }

    impl Validated {
        pub fn append(&mut self, value: Integer) -> Result<(), &'static str> {
            if value.is_negative() {
                return Err("negative Nat element");
            }
            self.0.push(value);
            Ok(())
        }

        pub fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        pub fn len(&self) -> Integer {
            Integer::from(self.0.len())
        }

        pub fn last_index(&self) -> Option<Integer> {
            self.0.len().checked_sub(1).map(Integer::from)
        }

        pub fn get(&self, index: &Integer) -> Result<Option<&Integer>, &'static str> {
            lookup(&self.0, index)
        }
    }

    /// Transfer the sequence and its new element, retaining the original prefix.
    pub fn append(values: Vec<Integer>, value: Integer) -> Result<Vec<Integer>, &'static str> {
        let mut values = Validated::try_from(values)?;
        values.append(value)?;
        Ok(values.0)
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
        lookup(values, index)
    }

    fn lookup<'a>(
        values: &'a [Integer],
        index: &Integer,
    ) -> Result<Option<&'a Integer>, &'static str> {
        if index.is_negative() {
            return Err("negative Nat index");
        }
        Ok(index.to_usize().and_then(|i| values.get(i)))
    }
}

/// Emit a finite-set comparison unit, never an admitted export. Each required
/// opN is intentionally undefined. Its representative Apply site binds N to
/// an original symbol, including dependencies on paths the host never takes.
pub fn emit_set_comparison(
    core: &mizar_core::core_ir::CoreIr,
) -> Result<(String, Vec<mizar_core::core_ir::CoreTermId>), String> {
    use mizar_core::core_ir::{CoreBinder, CoreFormulaKind as F, CoreTermId, CoreTermKind as T};
    let invalid = || "algorithms.unsupported_source_types".to_owned();
    let mut algorithms = core.algorithms().iter();
    let (_, entry) = algorithms.next().ok_or_else(invalid)?;
    let [input] = entry.params.as_slice() else {
        return Err(invalid());
    };
    let check = |b: &CoreBinder| match &core
        .formulas()
        .get(b.ty_guard.ok_or_else(invalid)?)
        .ok_or_else(invalid)?
        .kind
    {
        F::TypePred { subject, ty }
            if ty.as_str() == "set"
                && core.terms().get(*subject).ok_or_else(invalid)?.kind == T::Var(b.var) =>
        {
            Ok(())
        }
        _ => Err(invalid()),
    };
    check(input)?;
    check(entry.result.as_ref().ok_or_else(invalid)?)?;
    if algorithms.next().is_some()
        || !core.diagnostics().is_empty()
        || !entry.contracts.recipes.is_empty()
        || !entry.ghost_effects.is_empty()
        || !core.obligation_seeds().is_empty()
    {
        return Err(invalid());
    }
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let (_, flow) = cfg.flows.iter().next().ok_or_else(invalid)?;
    if !flow.diagnostics.is_empty() {
        return Err(invalid());
    }
    let mut rust = format!(
        "#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd)]\nstruct Set(std::collections::BTreeSet<Set>);\nfn evaluate(v{}: Set) -> Result<Set, &'static str> {{\n",
        input.var.index()
    );
    let mut slots = std::collections::BTreeMap::new();
    let mut operations = vec![];
    let mut term = |root| {
        let mut todo = vec![(root, false)];
        let mut values = Vec::<String>::new();
        while let Some((id, finish)) = todo.pop() {
            match &core.terms().get(id).ok_or_else(invalid)?.kind {
                T::Var(v) => values.push(format!("v{}.clone()", v.index())),
                T::Apply { functor, args } if finish => {
                    let i = slots.entry(functor).or_insert_with(|| {
                        operations.push(id);
                        operations.len() - 1
                    });
                    let args = values.split_off(values.len() - args.len());
                    values.push(format!("op{i}({})", args.join(", ")));
                }
                T::Apply { args, .. } if args.iter().all(|arg| arg.index() < id.index()) => {
                    todo.push((id, true));
                    todo.extend(args.iter().rev().map(|&a| (a, false)));
                }
                _ => return Err(invalid()),
            }
        }
        values.pop().ok_or_else(invalid)
    };
    let condition = |id, term: &mut dyn FnMut(CoreTermId) -> Result<String, String>| match core
        .formulas()
        .get(id)
        .ok_or_else(invalid)?
        .kind
    {
        F::Equals { left, right } => Ok(format!("{} == {}", term(left)?, term(right)?)),
        F::Membership { element, set } => Ok(format!(
            "{{ let element = {}; {}.0.contains(&element) }}",
            term(element)?,
            term(set)?
        )),
        _ => Err(invalid()),
    };
    for &id in &entry.contracts.requires {
        rust.push_str(&format!(
            "    if !({}) {{ return Err(\"precondition\"); }}\n",
            condition(id, &mut term)?
        ));
    }
    for &id in &entry.statements {
        let stmt = |id| {
            core.algorithm_statements()
                .get(id)
                .map(|s| &s.kind)
                .ok_or_else(invalid)
        };
        let line = match stmt(id)? {
            S::Let {
                binder,
                value: Some(value),
                ghost: false,
            } => {
                check(binder)?;
                let modifier = match binder.role.as_str() {
                    "local:var" => "mut ",
                    "local:const" => "",
                    _ => return Err(invalid()),
                };
                format!("let {modifier}v{} = {};", binder.var.index(), term(*value)?)
            }
            S::AssignLocal { target, value } => format!("v{} = {};", target.index(), term(*value)?),
            S::If {
                condition: test,
                then_body,
                else_body,
            } if else_body.is_empty() => {
                let [branch] = then_body.as_slice() else {
                    return Err(invalid());
                };
                let S::Return(Some(value)) = stmt(*branch)? else {
                    return Err(invalid());
                };
                format!(
                    "if {} {{ return Ok({}); }}",
                    condition(*test, &mut term)?,
                    term(*value)?
                )
            }
            S::Return(Some(value)) => format!("return Ok({});", term(*value)?),
            _ => return Err(invalid()),
        };
        rust.push_str(&format!("    {line}\n"));
    }
    rust.push_str("}\n");
    Ok((rust, operations))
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
