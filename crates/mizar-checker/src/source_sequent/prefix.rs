//! Source-only projection. No Core, implementation binding or evidence conversion.
use super::*;
use mizar_resolve::imports::ModuleResolver;

/// Source IDs (including the continuation) belong to this entry and snapshot.
#[derive(Debug)]
pub struct Prefix<'a> {
    pub algorithm: &'a SymbolId,
    pub source_hash: mizar_session::Hash,
    pub result: BuiltinId,
    pub parameters: Vec<Id>,
    pub blocks: Vec<Block>,
    pub bindings: BTreeMap<Id, Id>,
    pub uses: BTreeMap<Id, Use<'a>>,
}

#[derive(Debug)]
pub struct Use<'a> {
    pub site: ReferenceSite,
    pub target: &'a SymbolEntry,
    pub definition_hash: mizar_session::Hash,
    pub definition_range: SourceRange,
    pub operands: Vec<Id>,
}

#[derive(Debug)]
pub struct Block {
    pub statements: Vec<Id>,
    pub exit: Exit,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Exit {
    Branch {
        statement: Id,
        condition: Id,
        yes: usize,
        no: usize,
    },
    Return(Id),
    Goto(usize),
    ContinueAt(Id),
}

fn set(r: &Reader<'_>, id: Id) -> Result<(), String> {
    let t = r.only(r.only(id, &K::TypeExpression)?, &K::TypeHead)?;
    if r.text(t)? == "set" {
        Ok(())
    } else {
        Err(invalid())
    }
}

/// Select a proper statement prefix ending immediately before `continuation`.
/// The supported fragment has set parameters, values and returns, simple
/// guard returns and one level of while. Domain and decidability stay open.
pub fn inspect<'a>(
    resolver: &'a ModuleResolver,
    snapshot: mizar_session::BuildSnapshotId,
    algorithm: &SymbolId,
    continuation: Id,
) -> Result<Prefix<'a>, String> {
    resolver.current_interface(snapshot).ok_or_else(invalid)?;
    let (source, env) = resolver.source(resolver.entry()).ok_or_else(invalid)?;
    let owner = env.symbols().get(algorithm).ok_or_else(invalid)?;
    let r = Reader(source);
    let decl = resolver.declaration(owner.symbol())?;
    let [_, _, args, _, result, .., body, _] = r.nodes(decl)? else {
        return Err(invalid());
    };
    if owner.kind() != SymbolKind::Algorithm || r.kind(decl)? != &K::AlgorithmDefinition {
        return Err(invalid());
    }
    set(&r, *result)?;
    let [_, list, _] = r.parts(*body, &K::AlgorithmBody)?;
    let statements = r.children(list, &K::AlgorithmStatementList)?;
    let end = statements
        .iter()
        .position(|&s| s == continuation)
        .filter(|&i| i > 0)
        .ok_or_else(invalid)?;
    let [_, params @ .., _] = r.nodes(*args)? else {
        return Err(invalid());
    };
    let parameters = r.separated(params)?;
    // A common type segment can bind several parameters. Keep each header
    // occurrence distinct and check the enclosing declaration's order.
    let blocks = r.nodes(source_items(source, env)?)?;
    let block = blocks
        .iter()
        .find(|&&id| {
            r.kind(id) == Ok(&K::DefinitionBlockItem)
                && r.nodes(id).is_ok_and(|parts| parts.contains(&decl))
        })
        .ok_or_else(invalid)?;
    let [_, lets @ .., algorithm, _, _] = r.nodes(*block)? else {
        return Err(invalid());
    };
    if *algorithm != decl {
        return Err(invalid());
    }
    let mut declared = Vec::new();
    for &item in lets {
        let [_, segment, _] = r.parts(item, &K::DefinitionParameter)?;
        let [names @ .., _, ty] = r.nodes(segment)? else {
            return Err(invalid());
        };
        set(&r, *ty)?;
        for id in r.separated(names)? {
            declared.push(r.identifier(id)?);
        }
    }
    if declared.len() != parameters.len() {
        return Err(invalid());
    }
    let mut scope = BTreeMap::new();
    for (&p, expected) in parameters.iter().zip(declared) {
        let name = r.identifier(p)?;
        if name != expected {
            return Err(invalid());
        }
        let ty = resolver
            .binding_type(source.module(), decl, name)?
            .ok_or_else(invalid)?;
        set(&r, ty)?;
        if scope.insert(name.to_owned(), (p, ty, false)).is_some() {
            return Err(invalid());
        }
    }
    // Resolve the selected declaration, then check only the visited prefix
    // against explicit mathematical signatures. No whole-module verdict.
    let refs = resolver.references_in(Some(decl))?;
    if refs
        .iter()
        .any(|(_, v)| v.recovery() != RecoveryState::Normal)
    {
        return Err(invalid());
    }
    let mut flow = Builder {
        resolver,
        r,
        refs: refs.iter().map(|(_, v)| (v.site().node(), v)).collect(),
        out: Prefix {
            algorithm: owner.symbol(),
            source_hash: source.source_context().ok_or_else(invalid)?.source_hash,
            result: BuiltinId::language_core("set")?,
            parameters,
            blocks: vec![],
            bindings: BTreeMap::new(),
            uses: BTreeMap::new(),
        },
    };
    flow.sequence(&statements[..end], scope, Exit::ContinueAt(continuation))?;
    Ok(flow.out)
}

type Scope = BTreeMap<String, (Id, Id, bool)>;
struct Builder<'a, 'b> {
    resolver: &'a ModuleResolver,
    r: Reader<'a>,
    refs: BTreeMap<Id, &'b mizar_resolve::resolved_ast::NameRefEntry>,
    out: Prefix<'a>,
}

impl<'a> Builder<'a, '_> {
    // Mirror control_flow::build_if/build_while with empty if joins
    // contracted. A returning arm never supplies a normal predecessor.
    fn sequence(&mut self, statements: &[Id], mut scope: Scope, end: Exit) -> Result<(), String> {
        let r = Reader(self.r.0);
        let mut pending = Vec::new();
        for &s in statements {
            let at = self.out.blocks.len();
            match (r.kind(s)?, r.nodes(s)?) {
                (K::IfStatement, [_, cond, _, branch, _, _]) => {
                    let ret = r.only(*branch, &K::AlgorithmStatementList)?;
                    let [_, value, _] = r.parts(ret, &K::ReturnStatement)?;
                    self.expression(*cond, true, &scope)?;
                    self.expression(value, false, &scope)?;
                    self.out.blocks.push(Block {
                        statements: std::mem::take(&mut pending),
                        exit: Exit::Branch {
                            statement: s,
                            condition: *cond,
                            yes: at + 1,
                            no: at + 2,
                        },
                    });
                    self.out.blocks.push(Block {
                        statements: vec![],
                        exit: Exit::Return(ret),
                    });
                }
                (K::WhileStatement, [_, cond, _, body, _, _])
                    if matches!(end, Exit::ContinueAt(_)) =>
                {
                    self.expression(*cond, true, &scope)?;
                    let inner = r.children(*body, &K::AlgorithmStatementList)?;
                    if inner.is_empty() {
                        return Err(invalid());
                    }
                    if !pending.is_empty() {
                        self.out.blocks.push(Block {
                            statements: std::mem::take(&mut pending),
                            exit: Exit::Goto(at + 1),
                        });
                    }
                    let header = self.out.blocks.len();
                    self.out.blocks.push(Block {
                        statements: vec![],
                        exit: Exit::Goto(header),
                    });
                    self.sequence(&inner, scope.clone(), Exit::Goto(header))?;
                    self.out.blocks[header].exit = Exit::Branch {
                        statement: s,
                        condition: *cond,
                        yes: header + 1,
                        no: self.out.blocks.len(),
                    };
                }
                (K::VariableDeclaration, [kw, b, _]) => {
                    let [name, _, value] = r.parts(*b, &K::VariableBinding)?;
                    self.expression(value, false, &scope)?;
                    let mutable = match r.text(*kw)? {
                        "const" => false,
                        "var" => true,
                        _ => return Err(invalid()),
                    };
                    if scope
                        .insert(r.identifier(name)?.to_owned(), (*b, *b, mutable))
                        .is_some()
                    {
                        return Err(invalid());
                    }
                    pending.push(s);
                }
                (K::AssignmentStatement, [lhs, _, value, _]) => {
                    self.expression(*value, false, &scope)?;
                    self.local(*lhs, r.only(*lhs, &K::Lvalue)?, true, &scope)?;
                    pending.push(s);
                }
                _ => return Err(invalid()),
            }
        }
        self.out.blocks.push(Block {
            statements: pending,
            exit: end,
        });
        Ok(())
    }
    fn local(&mut self, site: Id, token: Id, write: bool, scope: &Scope) -> Result<(), String> {
        let name = self.r.identifier(token)?;
        let &(binder, expected, mutable) = scope.get(name).ok_or_else(invalid)?;
        if (write && !mutable)
            || self.resolver.binding(self.r.0.module(), site, name)? != Some(expected)
        {
            return Err(invalid());
        }
        self.out.bindings.insert(site, binder);
        Ok(())
    }

    // Check a bounded set/condition fragment without recursive expression descent.
    fn expression(&mut self, root: Id, condition: bool, scope: &Scope) -> Result<(), String> {
        let r = Reader(self.r.0);
        let mut todo = vec![(root, condition)];
        while let Some((id, formula)) = todo.pop() {
            let operands = match (formula, r.kind(id)?, r.nodes(id)?) {
                (false, K::TermExpression, [child])
                | (true, K::FormulaExpression | K::PredicateApplication, [child]) => {
                    todo.push((*child, formula));
                    continue;
                }
                (true, K::ParenthesizedFormula, [_, inner, _]) => {
                    todo.push((*inner, true));
                    continue;
                }
                (true, K::PrefixFormula(_), [op, child]) if r.text(*op)? == "not" => {
                    todo.push((*child, true));
                    continue;
                }
                (true, K::BinaryFormula(op), [left, _, right])
                    if !op.repeated
                        && matches!(
                            op.connective,
                            SurfaceFormulaConnective::Or | SurfaceFormulaConnective::And
                        ) =>
                {
                    todo.extend([(*left, true), (*right, true)]);
                    continue;
                }
                (true, K::BuiltinPredicateApplication, [left, op, right])
                    if matches!(r.text(*op)?, "in" | "=" | "<>") =>
                {
                    if r.text(*op)? == "in"
                        && !matches!(self.refs.get(&id).map(|v|v.resolution()),Some(NameResolution::ResolvedBuiltin(b)) if b.builtin()==&BuiltinId::language_core("in")?)
                    {
                        return Err(invalid());
                    }
                    todo.extend([(*left, false), (*right, false)]);
                    continue;
                }
                (true, K::PredicateSegment, [head, args @ ..])
                    if r.kind(*head)? == &K::PredicateHead =>
                {
                    r.predicate_list(args)?
                }
                (false, K::SetEnumeration, [_, element, _])
                | (false, K::ParenthesizedTerm, [_, element, _]) => {
                    todo.push((*element, false));
                    continue;
                }
                (false, K::TermReference, [token]) if !self.refs.contains_key(&id) => {
                    self.local(id, *token, false, scope)?;
                    continue;
                }
                (false, K::TermReference, [_]) => vec![],
                (false, K::ApplicationTerm, [_, _, args @ .., _]) => r.separated(args)?,
                _ => return Err(invalid()),
            };
            let Some(NameResolution::Resolved(reference)) =
                self.refs.get(&id).map(|v| v.resolution())
            else {
                return Err(invalid());
            };
            let symbol = reference.symbol();
            let (src, env) = self.resolver.source(symbol.module()).ok_or_else(invalid)?;
            let target = env.symbols().get(symbol).ok_or_else(invalid)?;
            let p = Reader(src);
            let decl = self.resolver.declaration(symbol)?;
            let formals = match (formula, target.kind(), p.kind(decl)?, p.nodes(decl)?) {
                (true, SymbolKind::Predicate, K::PredicateDefinition, parts) => {
                    let pattern = parts
                        .iter()
                        .find(|&&n| p.kind(n) == Ok(&K::PredicatePattern))
                        .ok_or_else(invalid)?;
                    let [head, args @ ..] = p.nodes(*pattern)? else {
                        return Err(invalid());
                    };
                    if p.text(*head)? != self.refs[&id].site().spelling() {
                        return Err(invalid());
                    }
                    p.predicate_list(args)?
                }
                (
                    false,
                    SymbolKind::Functor,
                    K::FunctorDefinition,
                    [_, _, _, pattern, _, ty, ..],
                ) => {
                    set(&p, *ty)?;
                    let parts = p.children(*pattern, &K::FunctorPattern)?;
                    if p.text(*parts.first().ok_or_else(invalid)?)?
                        != self.refs[&id].site().spelling()
                    {
                        return Err(invalid());
                    }
                    match parts.as_slice() {
                        [_] => vec![],
                        [_, _, args @ .., _] => p.separated(args)?,
                        _ => return Err(invalid()),
                    }
                }
                _ => return Err(invalid()),
            };
            if formals.len() != operands.len() {
                return Err(invalid());
            }
            let mut names = BTreeSet::new();
            for f in formals {
                let name = p.identifier(f)?;
                if !names.insert(name) {
                    return Err(invalid());
                }
                let ty = self
                    .resolver
                    .binding_type(src.module(), decl, name)?
                    .ok_or_else(invalid)?;
                set(&p, ty)?;
            }
            todo.extend(operands.iter().map(|&arg| (arg, false)));
            self.out.uses.insert(
                id,
                Use {
                    site: self.refs[&id].site().clone(),
                    target,
                    definition_hash: src.source_context().ok_or_else(invalid)?.source_hash,
                    definition_range: p.range(decl)?,
                    operands,
                },
            );
        }
        Ok(())
    }
}
