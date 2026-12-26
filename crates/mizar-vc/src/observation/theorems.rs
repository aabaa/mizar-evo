//! X1-STAGE1-PREP. Read the original checked formulas and proof instructions.
//! No native search result or policy judgment is an input.
use mizar_core::source_sequent::{DefinitionExpr as E, DefinitionSequence, DefinitionStep as Step};
use std::collections::{BTreeMap, BTreeSet};

/// Keep all occurrences (including duplicates). An occurrence of a predicate
/// or functor records its owner even when its definition was not explicitly cited.
pub fn closure(
    seq: &DefinitionSequence<'_>,
    target: usize,
) -> Result<(BTreeMap<usize, Vec<usize>>, usize), String> {
    fn debit(nodes: &mut usize) -> Result<(), String> {
        if *nodes >= 100_000 {
            return Err("resource-limited: formula/trace nodes".into());
        }
        *nodes += 1;
        Ok(())
    }
    fn formula(e: &E, out: &mut Vec<usize>, n: &mut usize) -> Result<(), String> {
        debit(n)?;
        match e {
            E::App(i, args) => {
                out.push(*i);
                for x in args {
                    formula(x, out, n)?;
                }
            }
            E::Enumeration(xs) => {
                for x in xs {
                    formula(x, out, n)?;
                }
            }
            E::All(_, x) | E::Exists(_, x) | E::Not(x) => formula(x, out, n)?,
            E::Eq(x, y)
            | E::Member(x, y)
            | E::And(x, y)
            | E::Or(x, y)
            | E::Implies(x, y)
            | E::Iff(x, y) => {
                formula(x, out, n)?;
                formula(y, out, n)?;
            }
            E::Var(_) | E::True | E::EmptySet | E::It => (),
            _ => return Err("unsupported X1 formula".into()),
        }
        Ok(())
    }
    fn proof(steps: &[Step], out: &mut Vec<usize>, n: &mut usize) -> Result<(), String> {
        for step in steps {
            debit(n)?;
            match step {
                Step::Let | Step::Assume => (),
                Step::Take(x) => formula(x, out, n)?,
                Step::Claim(x, children) => {
                    formula(x, out, n)?;
                    proof(children, out, n)?;
                }
                Step::Thus { citations, .. } => out.extend(citations),
                _ => return Err("unsupported X1 proof".into()),
            }
        }
        Ok(())
    }
    let mut pending = BTreeSet::from([target]);
    let mut edges = BTreeMap::new();
    let mut nodes = 0;
    while let Some(i) = pending.pop_last() {
        let item = seq.items().get(i).ok_or("missing declaration")?;
        let mut refs = item.citations.clone();
        for expr in item
            .parameters
            .iter()
            .chain([&item.assumption, &item.result_guard])
            .chain(&item.original)
            .chain(item.cases.iter().flat_map(|(g, v)| [g, v]))
        {
            formula(expr, &mut refs, &mut nodes)?;
        }
        for steps in item.correctness.iter().flatten() {
            proof(steps, &mut refs, &mut nodes)?;
        }
        if let Some(steps) = seq.proof(i) {
            proof(steps, &mut refs, &mut nodes)?;
        }
        if refs.iter().any(|s| *s >= i) {
            return Err("non-prefix declaration use".into());
        }
        pending.extend(&refs);
        edges.insert(i, refs);
    }
    Ok((edges, nodes))
}

/// A lexical application site. Fact indices are resolved against the exact
/// enclosing proof prefix. Subproofs contribute only their own conclusion.
pub struct Site<'a> {
    pub label: &'static str,
    pub parent: &'static str,
    pub formula: &'a E,
    pub witness: Option<(usize, usize)>,
    pub facts: Vec<&'static str>,
    pub citations: &'a [usize],
}

/// The pinned graph fixes the labels for these source-order proof children.
/// Resolve every operand against the original step, not its printed spelling.
pub fn applications<'a>(
    seq: &'a DefinitionSequence<'_>,
    slot: usize,
) -> Result<Vec<Site<'a>>, String> {
    let item = seq.items().get(slot).ok_or("missing owner")?;
    let (root, labels): (&str, &[&str]) = match name(seq, slot)? {
        "PilotFunctionNoConflict" => ("H", &["Single", "Compare", "Impossible", "Clash", "Rows"]),
        "PilotSequenceNoConflict" => ("T", &["Input", "Slots", "Here", "Graph", "Exclude"]),
        "PilotSequenceGetValue" => ("R", &["Row", "Safe", "Lookup", "Read", "Stored"]),
        _ => return Err("unsupported owner".into()),
    };
    let [(E::True, goal)] = item.cases.as_slice() else {
        return Err("missing theorem goal".into());
    };
    let mut names = labels.iter().copied();
    let mut out = Vec::new();
    let mut pending = vec![(
        root,
        root,
        goal,
        seq.proof(slot).ok_or("missing proof")?,
        Vec::new(),
    )];
    while let Some((parent, label, formula, steps, mut scope)) = pending.pop() {
        let mut e = formula;
        let mut witness = None;
        let mut children = Vec::new();
        for step in steps {
            match (step, e) {
                (Step::Let, E::All(_, body)) => e = body,
                (Step::Assume, E::Implies(guard, body)) => {
                    let id = names.next().ok_or("unexpected assumption")?;
                    scope.push(id);
                    out.push(Site {
                        label: id,
                        parent: label,
                        formula: guard,
                        witness: None,
                        facts: vec![],
                        citations: &[],
                    });
                    e = body;
                }
                (Step::Claim(expr, sub), _) => {
                    let id = names.next().ok_or("unexpected claim")?;
                    children.push((label, id, expr, sub.as_slice(), scope.clone()));
                    scope.push(id);
                }
                (Step::Take(E::Var(actual)), E::Exists(id, body)) => {
                    witness = Some((*id, *actual));
                    e = body;
                }
                (Step::Thus { citations, facts }, _) => {
                    let facts = facts
                        .iter()
                        .map(|i| scope.get(*i).copied().ok_or("unknown fact"))
                        .collect::<Result<_, _>>()?;
                    out.push(Site {
                        label,
                        parent,
                        formula,
                        witness,
                        facts,
                        citations,
                    });
                }
                _ => return Err("unsupported proof instruction".into()),
            }
        }
        pending.extend(children.into_iter().rev());
    }
    if names.next().is_some() {
        return Err("incomplete proof".into());
    }
    out.sort_by_key(|s| labels.iter().position(|id| s.label == *id));
    Ok(out)
}

pub fn name<'a>(seq: &'a DefinitionSequence<'_>, slot: usize) -> Result<&'a str, String> {
    seq.items()
        .get(slot)
        .and_then(|item| item.symbol.local().as_str().split(":name=").nth(1))
        .and_then(|tail| tail.split([' ', ':']).next())
        .ok_or_else(|| "unresolved name".to_owned())
}
