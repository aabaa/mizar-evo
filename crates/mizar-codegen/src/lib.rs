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

/// Emit a dependency-ordered closure of checked transfers. Track the
/// parameter supplying each set result through calls and copy loops.
pub fn emit_set_transfers(
    programs: &[(mizar_core::core_ir::CoreIr, &str)],
) -> Result<String, String> {
    use mizar_core::core_ir::CoreTermKind as T;
    let invalid = || "unsupported linked verification".to_owned();
    let mut available = std::collections::BTreeMap::new();
    let mut projections = std::collections::BTreeMap::new();
    let mut functions = std::collections::BTreeMap::new();
    let mut modules = std::collections::BTreeMap::<_, String>::new();
    let mut layouts = std::collections::BTreeMap::new();
    let mut exports = std::collections::BTreeSet::new();
    if programs.is_empty() {
        return Err(invalid());
    }
    let mut output = String::from(
        "#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd)]\npub struct Set(pub ::std::sync::Arc<::std::collections::BTreeSet<Set>>);\n",
    );
    for (core, name) in programs {
        let module = core.module_id().path().as_str();
        if module == "Set" || !rust_identifier(module) || !rust_identifier(name) {
            return Err(invalid());
        }
        let entry = set_entry(core, true).map_err(|_| invalid())?;
        let input = entry.params.first().ok_or_else(invalid)?;
        let result = entry.result.as_ref().ok_or_else(invalid)?;
        let rust = modules.entry(module).or_default();
        if !exports.insert((module, name.to_string()))
            || entry.statements.is_empty()
            || !entry.contracts.requires.is_empty()
            || !entry.contracts.invariants.is_empty()
            || !entry.contracts.assertions.is_empty()
            || !entry.contracts.decreasing.is_empty()
        {
            return Err(invalid());
        }
        if !set_binder(core, input) {
            if entry.params.len() != 1 || !entry.contracts.ensures.is_empty() {
                return Err(invalid());
            }
            let Some(CoreFormulaKind::Atom { predicate, args }) = input
                .ty_guard
                .and_then(|id| core.formulas().get(id))
                .map(|f| &f.kind)
            else {
                return Err(invalid());
            };
            let [subject] = args.as_slice() else {
                return Err(invalid());
            };
            let is_input = |id| {
                core.terms()
                    .get(id)
                    .is_some_and(|t| t.kind == T::Var(input.var))
            };
            let [stmt] = entry.statements.as_slice() else {
                return Err(invalid());
            };
            let S::Return(Some(term)) = core
                .algorithm_statements()
                .get(*stmt)
                .ok_or_else(invalid)?
                .kind
            else {
                return Err(invalid());
            };
            if !is_input(*subject) || *name == "Input" {
                return Err(invalid());
            }
            let record_result = !set_binder(core, result);
            if record_result
                && !matches!(result.ty_guard.and_then(|i|core.formulas().get(i)).map(|f|&f.kind),
                Some(CoreFormulaKind::Atom { predicate: owner, args }) if owner==predicate &&
                    matches!(args.as_slice(),[id] if core.terms().get(*id).is_some_and(|t| t.kind==T::Var(result.var))))
            {
                return Err(invalid());
            }
            let term = &core.terms().get(term).ok_or_else(invalid)?.kind;
            let (layout, body) = if predicate.module() == core.module_id() {
                let fields = core
                    .items()
                    .iter()
                    .filter(|(_, i)| i.kind == mizar_core::core_ir::CoreItemKind::Functor)
                    .map(|(_, i)| &i.symbol)
                    .collect::<Vec<_>>();
                if fields.is_empty() {
                    return Err(invalid());
                }
                let body = match term {
                    T::Select { selector, base } if is_input(*base) && !record_result => {
                        let slot = fields
                            .iter()
                            .position(|s| *s == selector)
                            .ok_or_else(invalid)?;
                        format!("super::Set(::std::sync::Arc::clone(&value.{slot}.0))")
                    }
                    T::Var(v) if *v == input.var && record_result => "Input::clone(value)".into(),
                    _ => return Err(invalid()),
                };
                (
                    format!(
                        "#[derive(Clone)] pub struct Input({});",
                        vec!["pub super::Set"; fields.len()].join(", ")
                    ),
                    body,
                )
            } else {
                let T::Apply { functor, args } = term else {
                    return Err(invalid());
                };
                let (expected, returns, target, callee) =
                    projections.get(functor).ok_or_else(invalid)?;
                if predicate != *expected
                    || record_result != *returns
                    || !matches!(args.as_slice(),[arg] if is_input(*arg))
                {
                    return Err(invalid());
                }
                (
                    format!("pub use super::{target}::Input;"),
                    format!("super::{target}::{callee}(value)"),
                )
            };
            if let Some(previous) = layouts.insert(module, (predicate, layout.clone())) {
                if previous != (predicate, layout) {
                    return Err(invalid());
                }
            } else {
                if !exports.insert((module, "Input".into())) {
                    return Err(invalid());
                }
                rust.push_str(&layout);
            }
            let ty = if record_result { "Input" } else { "super::Set" };
            rust.push_str(&format!(
                "pub fn r#{name}(value: &Input) -> {ty} {{ {body} }}\n"
            ));
            if projections
                .insert(
                    &entry.symbol,
                    (
                        predicate,
                        record_result,
                        format!("r#{module}"),
                        format!("r#{name}"),
                    ),
                )
                .is_some()
            {
                return Err(invalid());
            }
            continue;
        }
        if !set_binder(core, result) || !entry.params.iter().all(|p| set_binder(core, p)) {
            return Err(invalid());
        }
        let term = |id| core.terms().get(id).map(|t| &t.kind).ok_or_else(invalid);
        let var = |id| match term(id)? {
            T::Var(v) => Ok(*v),
            _ => Err(invalid()),
        };
        let parameter = |id| {
            let value = var(id)?;
            entry
                .params
                .iter()
                .position(|p| p.var == value)
                .ok_or_else(invalid)
        };
        let formula = |id| core.formulas().get(id).map(|f| &f.kind).ok_or_else(invalid);
        let ensures = |index: usize| {
            for &clause in &entry.contracts.ensures {
                let CoreFormulaKind::Equals { left, right } = formula(clause)? else {
                    return Err(invalid());
                };
                if var(*left)? != result.var || parameter(*right)? != index {
                    return Err(invalid());
                }
            }
            Ok(())
        };
        if entry.params.len() > 1
            || entry.statements.iter().any(|&id| {
                core.algorithm_statements()
                    .get(id)
                    .is_some_and(|s| matches!(s.kind, S::While { .. }))
            })
        {
            let statement = |id| {
                core.algorithm_statements()
                    .get(id)
                    .map(|s| &s.kind)
                    .ok_or_else(invalid)
            };
            let (last, before) = entry.statements.split_last().ok_or_else(invalid)?;
            let S::Return(Some(value)) = statement(*last)? else {
                return Err(invalid());
            };
            let (index, body) = match before {
                [] => match term(*value)? {
                    T::Var(_) => {
                        let n = parameter(*value)?;
                        (n, format!("super::Set::clone(_x{n})"))
                    }
                    T::Apply { functor, args } => {
                        let &(arity, returned, ref target) =
                            functions.get(functor).ok_or_else(invalid)?;
                        if args.len() != arity {
                            return Err(invalid());
                        }
                        let actuals = args
                            .iter()
                            .copied()
                            .map(parameter)
                            .collect::<Result<Vec<_>, _>>()?;
                        let operands = actuals.iter().map(|n| format!("_x{n}")).collect::<Vec<_>>();
                        (
                            actuals[returned],
                            format!("super::{target}({})", operands.join(", ")),
                        )
                    }
                    _ => return Err(invalid()),
                },
                _ => {
                    use mizar_vc::vc_ir::VcKind;
                    let index = mizar_vc::generator::generate_set_copy_conditions(
                        core,
                        |kind, site, a, b| {
                            if a == b {
                                return Ok(());
                            }
                            let reason = if matches!(kind, VcKind::LoopInvariant { .. }) {
                                "algorithms.unsupported_source_types"
                            } else {
                                "unsupported linked verification"
                            };
                            Err(format!("{reason}: {kind:?} at formula {}", site.index()))
                        },
                    )?;
                    // All sources are immutable handles. Rebinding a local
                    // changes neither earlier copies nor any input.
                    let mut body = String::new();
                    for (i, p) in entry.params.iter().enumerate() {
                        body.push_str(&format!("let _v{} = _x{i}; ", p.var.index()));
                    }
                    let assignment = |id| {
                        let S::AssignLocal { target, value } = statement(id)? else {
                            return Err(invalid());
                        };
                        Ok(format!(
                            "_v{} = _v{}; ",
                            target.index(),
                            var(*value)?.index()
                        ))
                    };
                    for &id in before {
                        match statement(id)? {
                            S::Let {
                                binder,
                                value: Some(value),
                                ghost: false,
                            } if set_binder(core, binder) => {
                                let modifier = if binder.role.as_str() == "local:var" {
                                    "mut "
                                } else {
                                    ""
                                };
                                body.push_str(&format!(
                                    "let {modifier}_v{} = _v{}; ",
                                    binder.var.index(),
                                    var(*value)?.index()
                                ));
                            }
                            S::AssignLocal { .. } => body.push_str(&assignment(id)?),
                            S::While {
                                condition,
                                body: steps,
                                ..
                            } => {
                                let CoreFormulaKind::Not(test) = formula(*condition)? else {
                                    return Err(invalid());
                                };
                                let CoreFormulaKind::Equals { left, right } = formula(*test)?
                                else {
                                    return Err(invalid());
                                };
                                body.push_str(&format!(
                                    "while _v{} != _v{} {{ ",
                                    var(*left)?.index(),
                                    var(*right)?.index()
                                ));
                                for &step in steps {
                                    body.push_str(&assignment(step)?);
                                }
                                body.push_str("} ");
                            }
                            _ => return Err(invalid()),
                        }
                    }
                    body.push_str(&format!("super::Set::clone(_v{})", var(*value)?.index()));
                    (index, body)
                }
            };
            ensures(index)?;
            let args = (0..entry.params.len())
                .map(|n| format!("_x{n}: &super::Set"))
                .collect::<Vec<_>>();
            rust.push_str(&format!(
                "pub fn r#{name}({}) -> super::Set {{ {body} }}\n",
                args.join(", ")
            ));
            if entry.params.len() == 1 {
                if !exports.insert((module, format!("__transfer_{name}")))
                    || available
                        .insert(&entry.symbol, format!("r#{module}::__transfer_{name}"))
                        .is_some()
                {
                    return Err(invalid());
                }
                rust.push_str(&format!("pub(super) fn __transfer_{name}(value: super::Set) -> super::Set {{ r#{name}(&value) }}\n"));
                continue;
            }
            if functions
                .insert(
                    &entry.symbol,
                    (entry.params.len(), index, format!("r#{module}::r#{name}")),
                )
                .is_some()
            {
                return Err(invalid());
            }
            continue;
        }
        ensures(0)?;
        if !exports.insert((module, format!("__transfer_{name}"))) {
            return Err(invalid());
        }
        rust.push_str(&format!(
            "
    pub fn r#{name}(value: &super::Set) -> super::Set {{
        __transfer_{name}(super::Set(::std::sync::Arc::clone(&value.0)))
    }}
    pub(super) fn __transfer_{name}(value: super::Set) -> super::Set {{\n"
        ));
        let mut current = input.var;
        for (i, &id) in entry.statements.iter().enumerate() {
            let stmt = core.algorithm_statements().get(id).ok_or_else(invalid)?;
            let (mut term, next) = match (&stmt.kind, i + 1 == entry.statements.len()) {
                (
                    S::Let {
                        binder,
                        value: Some(value),
                        ghost: false,
                    },
                    false,
                ) if binder.role.as_str() == "local:const" && set_binder(core, binder) => {
                    (*value, Some(binder.var))
                }
                (S::Return(Some(value)), true) => (*value, None),
                _ => return Err(invalid()),
            };
            let mut calls = vec![];
            loop {
                match &core.terms().get(term).ok_or_else(invalid)?.kind {
                    T::Var(var) if *var == current => break,
                    T::Apply { functor, args } => {
                        let [arg] = args.as_slice() else {
                            return Err(invalid());
                        };
                        if arg.index() >= term.index() {
                            return Err(invalid());
                        }
                        calls.push(available.get(functor).ok_or_else(invalid)?);
                        term = *arg;
                    }
                    _ => return Err(invalid()),
                }
            }
            for target in calls.into_iter().rev() {
                rust.push_str(&format!("        let value = super::{target}(value);\n"));
            }
            if let Some(var) = next {
                current = var;
            }
        }
        rust.push_str("        value\n    }\n");
        if available
            .insert(&entry.symbol, format!("r#{module}::__transfer_{name}"))
            .is_some()
        {
            return Err(invalid());
        }
    }
    for (module, items) in modules {
        output.push_str(&format!("pub mod r#{module} {{\n{items}}}\n"));
    }
    Ok(output)
}

fn rust_identifier(ident: &str) -> bool {
    ident.starts_with(|c: char| c == '_' || c.is_ascii_alphabetic())
        && ident.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
        && !matches!(ident, "_" | "self" | "Self" | "super" | "crate")
}

fn set_binder(
    core: &mizar_core::core_ir::CoreIr,
    binder: &mizar_core::core_ir::CoreBinder,
) -> bool {
    matches!(binder.ty_guard.and_then(|id| core.formulas().get(id)).map(|f| &f.kind),
        Some(CoreFormulaKind::TypePred { subject, ty }) if ty.as_str() == "set"
            && core.terms().get(*subject).is_some_and(|t| t.kind == CoreTermKind::Var(binder.var)))
}

fn set_entry(
    core: &mizar_core::core_ir::CoreIr,
    transfer: bool,
) -> Result<&mizar_core::core_ir::CoreAlgorithm, String> {
    let invalid = || "algorithms.unsupported_source_types".to_owned();
    let mut algorithms = core.algorithms().iter();
    let (_, entry) = algorithms.next().ok_or_else(invalid)?;
    if !transfer
        && (entry.params.len() > 1
            || entry.params.iter().any(|b| !set_binder(core, b))
            || !set_binder(core, entry.result.as_ref().ok_or_else(invalid)?))
        || algorithms.next().is_some()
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
    Ok(entry)
}

/// Expand a separately selected, checked sequence of unconditional equals
/// definitions for finite-set comparisons. Names use sequence indices.
/// The comparison client must explicitly associate operations with these
/// constructors. No implementation is registered for ordinary compilation.
pub fn emit_set_constructors(
    definitions: &mizar_core::source_sequent::DefinitionSequence<'_>,
) -> Result<String, String> {
    use mizar_core::source_sequent::{DefinitionExpr as E, DefinitionRole};
    let invalid = || "algorithms.unsupported_source_types".to_owned();
    let mut rust = String::new();
    for (i, item) in definitions.items().iter().enumerate() {
        let [(E::True, rhs)] = item.cases.as_slice() else {
            return Err(invalid());
        };
        if item.kind != DefinitionRole::Functor
            || !item.equals
            || item.assumption != E::True
            || item.result_guard != E::True
            || item.parameters.iter().any(|g| g != &E::True)
        {
            return Err(invalid());
        }
        let args = (0..item.parameters.len())
            .map(|n| format!("x{n}: Set"))
            .collect::<Vec<_>>();
        let mut todo = vec![(rhs, false)];
        let mut values = Vec::new();
        while let Some((expr, finish)) = todo.pop() {
            let term = match expr {
                E::Var(n) if *n < args.len() => format!("x{n}.clone()"),
                E::EmptySet => "Set(Default::default())".into(),
                E::Enumeration(xs) if finish => {
                    let elements = values.split_off(values.len() - xs.len());
                    format!("Set([{}].into())", elements.join(", "))
                }
                E::Enumeration(xs) => {
                    todo.push((expr, true));
                    todo.extend(xs.iter().rev().map(|x| (x, false)));
                    continue;
                }
                E::App(j, xs) if *j < i && xs.len() == definitions.items()[*j].parameters.len() => {
                    if !finish {
                        todo.push((expr, true));
                        todo.extend(xs.iter().rev().map(|x| (x, false)));
                        continue;
                    }
                    let terms = values.split_off(values.len() - xs.len());
                    format!("ctor{j}({})", terms.join(", "))
                }
                _ => return Err(invalid()),
            };
            values.push(term);
        }
        rust.push_str(&format!(
            "fn ctor{i}({}) -> Set {{ {} }}\n",
            args.join(", "),
            values.pop().ok_or_else(invalid)?
        ));
    }
    Ok(rust)
}

/// Optional Rust operations for the finite Set comparison unit. The host
/// supplies each slot correspondence explicitly. No source name selects one.
pub const SET_GRAPH_OPERATIONS: &str = r#"
fn graph_pair(key: Set, value: Set) -> Set {
    Set([Set([key.clone()].into()), Set([key, value].into())].into())
}

fn graph_row(row: &Set) -> Option<(&Set, &Set)> {
    // {{k}} encodes (k,k). Otherwise require exactly {{k},{k,v}}.
    let single = row.0.iter().find(|s| s.0.len() == 1)?;
    let key = single.0.first()?;
    match row.0.len() {
        1 => Some((key, key)),
        2 => {
            let both = row.0.iter().find(|s| s.0.len() == 2 && s.0.contains(key))?;
            Some((key, both.0.iter().find(|v| *v != key)?))
        }
        _ => None,
    }
}

fn graph_get(graph: Set, key: Set) -> Set {
    let mut hits = graph.0.iter().filter_map(graph_row)
        .filter(|(k, _)| **k == key).map(|(_, v)| v);
    match (hits.next(), hits.next()) {
        (Some(value), None) => value.clone(),
        _ => Set(Default::default()),
    }
}

fn graph_sequence(graph: &Set) -> Option<(Set, Vec<&Set>)> {
    let mut rows = std::collections::BTreeMap::new();
    for row in &graph.0 {
        let (k, v) = graph_row(row)?;
        if rows.insert(k, v).is_some() { return None; }
    }
    let mut n = Set(Default::default());
    let mut values = Vec::new();
    while !rows.is_empty() {
        values.push(rows.remove(&n)?);
        n.0.insert(n.clone());
    }
    Some((n, values))
}

fn graph_length(graph: Set) -> Set {
    graph_sequence(&graph).map_or_else(|| Set(Default::default()), |(n, _)| n)
}

fn graph_concat(mut left: Set, right: Set) -> Set {
    let (Some((mut n, _)), Some((_, values))) =
        (graph_sequence(&left), graph_sequence(&right)) else { return Set(Default::default()) };
    for v in values {
        left.0.insert(graph_pair(n.clone(), v.clone()));
        n.0.insert(n.clone());
    }
    left
}
"#;

/// Emit a finite-set comparison unit, never an admitted export. Each required
/// opN is intentionally undefined. Its representative Apply site binds N to
/// an original symbol, including dependencies on paths the host never takes.
pub fn emit_set_comparison(
    core: &mizar_core::core_ir::CoreIr,
) -> Result<(String, Vec<mizar_core::core_ir::CoreTermId>), String> {
    let (rust, slots) = emit_linked_set_comparison(std::slice::from_ref(core))?;
    Ok((rust, slots.into_iter().map(|(_, id)| id).collect()))
}

/// Emit selected bodies in dependency order. The last is the entry. Slots for
/// unresolved operations identify their representative program and term.
/// This comparison surface has no execution or proof authority.
pub fn emit_linked_set_comparison(
    programs: &[mizar_core::core_ir::CoreIr],
) -> Result<(String, Vec<(usize, mizar_core::core_ir::CoreTermId)>), String> {
    use mizar_core::core_ir::{CoreFormulaKind as F, CoreTermId, CoreTermKind as T};
    let invalid = || "algorithms.unsupported_source_types".to_owned();
    if programs.is_empty() {
        return Err(invalid());
    }
    let mut rust = String::from(
        "#[derive(Clone,Debug,Eq,Ord,PartialEq,PartialOrd)]\nstruct Set(std::collections::BTreeSet<Set>);\n",
    );
    let mut slots = std::collections::BTreeMap::new();
    let mut operations = vec![];
    let mut helpers = std::collections::BTreeMap::new();
    for (index, core) in programs.iter().enumerate() {
        let entry = set_entry(core, false)?;
        let name = if index + 1 == programs.len() {
            "evaluate".into()
        } else {
            format!("helper{index}")
        };
        let param = entry
            .params
            .first()
            .map(|p| format!("v{}: Set", p.var.index()))
            .unwrap_or_default();
        rust.push_str(&format!(
            "fn {name}({param}) -> Result<Set, &'static str> {{\n"
        ));
        let mut term = |root| {
            let mut todo = vec![(root, false)];
            let mut values = Vec::<String>::new();
            while let Some((id, finish)) = todo.pop() {
                match &core.terms().get(id).ok_or_else(invalid)?.kind {
                    T::Var(v) => values.push(format!("v{}.clone()", v.index())),
                    T::Apply { functor, args } if finish => {
                        let args = values.split_off(values.len() - args.len());
                        if let Some((callee, arity)) = helpers.get(functor) {
                            if args.len() != *arity {
                                return Err(invalid());
                            }
                            values.push(format!("{callee}({})?", args.join(", ")));
                        } else {
                            let i = slots.entry(functor).or_insert_with(|| {
                                operations.push((index, id));
                                operations.len() - 1
                            });
                            values.push(format!("op{i}({})", args.join(", ")));
                        }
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
        let condition = |id, term: &mut dyn FnMut(CoreTermId) -> Result<String, String>| {
            let mut todo = vec![(id, false)];
            let mut values = Vec::<String>::new();
            while let Some((id, finish)) = todo.pop() {
                let kind = &core.formulas().get(id).ok_or_else(invalid)?.kind;
                let value = match kind {
                    F::Equals { left, right } => format!("{} == {}", term(*left)?, term(*right)?),
                    F::Membership { element, set } => format!(
                        "{{ let element = {}; {}.0.contains(&element) }}",
                        term(*element)?,
                        term(*set)?
                    ),
                    F::Not(_) if finish => format!("!({})", values.pop().ok_or_else(invalid)?),
                    F::Not(child) if child.index() < id.index() => {
                        todo.extend([(id, true), (*child, false)]);
                        continue;
                    }
                    F::Or(_) if finish => {
                        let right = values.pop().ok_or_else(invalid)?;
                        format!("({}) || ({right})", values.pop().ok_or_else(invalid)?)
                    }
                    F::Or(children) => {
                        let [left, right] = children.as_slice() else {
                            return Err(invalid());
                        };
                        if left.index() >= id.index() || right.index() >= id.index() {
                            return Err(invalid());
                        }
                        todo.extend([(id, true), (*right, false), (*left, false)]);
                        continue;
                    }
                    _ => return Err(invalid()),
                };
                values.push(value);
            }
            values.pop().ok_or_else(invalid)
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
                    if !set_binder(core, binder) {
                        return Err(invalid());
                    }
                    let modifier = match binder.role.as_str() {
                        "local:var" => "mut ",
                        "local:const" => "",
                        _ => return Err(invalid()),
                    };
                    format!("let {modifier}v{} = {};", binder.var.index(), term(*value)?)
                }
                S::AssignLocal { target, value } => {
                    format!("v{} = {};", target.index(), term(*value)?)
                }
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
        if slots.contains_key(&entry.symbol)
            || helpers
                .insert(&entry.symbol, (name, entry.params.len()))
                .is_some()
        {
            return Err(invalid());
        }
    }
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
        if !rust_identifier(ident) {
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
