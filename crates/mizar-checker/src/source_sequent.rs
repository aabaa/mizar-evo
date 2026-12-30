//! Checked source semantics for local sequents and module references.

use crate::{
    source_structure_semantics::SourceStructureSemanticsOutput, type_checker::FormulaKind,
};
use mizar_resolve::{
    env::{DefinitionKind, SymbolEntry, SymbolEnv, SymbolKind},
    imports::PublishedImportView,
    resolved_ast::{
        BuiltinId, ModuleId, NameRefTable, NameResolution, RecoveryState, ReferenceSite,
        ResolvedNodeId as Id, SurfaceResolvedArena, SymbolId,
    },
    symbols::{TypeAlias, source_type_aliases},
};
use mizar_session::{SourceAnchor, SourceRange};
use mizar_syntax::{
    SurfaceFormulaConnective, SurfaceNodeKind as K, SurfaceQuantifierKind, SurfaceTokenKind,
};
use std::collections::{BTreeMap, BTreeSet};

type Formula = (FormulaKind, SourceRange, Vec<usize>, Vec<usize>);

/// Immutable checked semantics; construction checks the complete bounded source.
#[derive(Debug)]
pub struct SourceSequentCheck<'a> {
    source: &'a SurfaceResolvedArena,
    context: SequentContext<'a>,
    theorem: SymbolId,
    theorem_range: SourceRange,
    goal: usize,
    citation: Option<SourceRange>,
}

#[derive(Debug)]
struct SequentContext<'a> {
    source: &'a SurfaceResolvedArena,
    predicate: SymbolId,
    label: Id,
    head: Id,
    range: SourceRange,
    root: usize,
    definiens: usize,
    membership: BuiltinId,
    parameters: Vec<usize>,
    bindings: Vec<(String, BuiltinId, SourceRange)>,
    terms: Vec<(SourceRange, usize)>,
    formulas: Vec<Formula>,
}

impl SourceSequentCheck<'_> {
    pub const fn source(&self) -> &SurfaceResolvedArena {
        self.source
    }
    pub const fn definition_source(&self) -> &SurfaceResolvedArena {
        self.context.source
    }
    pub fn symbols(&self) -> (&SymbolId, &SymbolId) {
        (&self.context.predicate, &self.theorem)
    }
    pub const fn ranges(&self) -> (SourceRange, SourceRange) {
        (self.context.range, self.theorem_range)
    }
    pub const fn roots(&self) -> (usize, usize) {
        (self.context.root, self.goal)
    }
    pub const fn definiens(&self) -> usize {
        self.context.definiens
    }
    pub const fn cited(&self) -> bool {
        self.citation.is_some()
    }
    pub const fn citation(&self) -> Option<SourceRange> {
        self.citation
    }
    pub const fn membership(&self) -> &BuiltinId {
        &self.context.membership
    }
    pub fn parameters(&self) -> &[usize] {
        &self.context.parameters
    }
    pub fn bindings(&self) -> impl Iterator<Item = (usize, &str, &BuiltinId, SourceRange)> {
        self.context
            .bindings
            .iter()
            .enumerate()
            .map(|(id, (name, ty, range))| (id, name.as_str(), ty, *range))
    }
    pub fn terms(&self) -> impl Iterator<Item = (usize, SourceRange, usize)> {
        self.context
            .terms
            .iter()
            .enumerate()
            .map(|(id, (range, binding))| (id, *range, *binding))
    }
    pub fn formulas(
        &self,
    ) -> impl Iterator<Item = (usize, FormulaKind, SourceRange, &[usize], &[usize])> {
        self.context
            .formulas
            .iter()
            .enumerate()
            .map(|(id, (kind, range, children, args))| {
                (id, *kind, *range, children.as_slice(), args.as_slice())
            })
    }
}

impl SequentContext<'_> {
    fn formula(
        &mut self,
        kind: FormulaKind,
        range: SourceRange,
        children: Vec<usize>,
        args: Vec<usize>,
    ) -> usize {
        let id = self.formulas.len();
        self.formulas.push((kind, range, children, args));
        id
    }
    fn term(&mut self, range: SourceRange, binding: usize) -> usize {
        let id = self.terms.len();
        self.terms.push((range, binding));
        id
    }
}

fn invalid() -> String {
    "subset.source.unsupported_or_inconsistent".to_owned()
}

struct Reader<'a>(&'a SurfaceResolvedArena);
impl Reader<'_> {
    fn kind(&self, id: Id) -> Result<&K, String> {
        self.0
            .arena()
            .node(id)
            .map(|node| node.kind())
            .ok_or_else(invalid)
    }
    fn children(&self, id: Id, kind: &K) -> Result<Vec<Id>, String> {
        let node = self.0.arena().node(id).ok_or_else(invalid)?;
        if node.kind() != kind {
            return Err(invalid());
        }
        Ok(node.children().to_vec())
    }
    fn parts<const N: usize>(&self, id: Id, kind: &K) -> Result<[Id; N], String> {
        self.children(id, kind)?.try_into().map_err(|_| invalid())
    }
    fn only(&self, id: Id, kind: &K) -> Result<Id, String> {
        Ok(self.parts::<1>(id, kind)?[0])
    }
    fn range(&self, id: Id) -> Result<SourceRange, String> {
        match self
            .0
            .arena()
            .node(id)
            .ok_or_else(invalid)?
            .origin()
            .anchor()
        {
            SourceAnchor::Range(range)
                if range.source_id == self.0.source_id() && range.start < range.end =>
            {
                Ok(*range)
            }
            _ => Err(invalid()),
        }
    }
    fn text(&self, id: Id) -> Result<&str, String> {
        match self.kind(id)? {
            K::Token(token) => Ok(token.text.as_ref()),
            _ => Err(invalid()),
        }
    }
    fn identifier(&self, id: Id) -> Result<&str, String> {
        match self.kind(id)? {
            K::Token(token) if token.kind == SurfaceTokenKind::Identifier => {
                Ok(token.text.as_ref())
            }
            _ => Err(invalid()),
        }
    }
    fn tokens(&self, pairs: &[(Id, &str)]) -> Result<(), String> {
        for (id, expected) in pairs {
            let kind = if expected.chars().all(char::is_alphabetic) {
                SurfaceTokenKind::ReservedWord
            } else {
                SurfaceTokenKind::ReservedSymbol
            };
            if !matches!(self.kind(*id)?, K::Token(token) if token.kind == kind && token.text.as_ref() == *expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    }
    fn binders(
        &self,
        check: &mut SequentContext<'_>,
        segment: Id,
        kind: &K,
        separator: &str,
        expected_type: &str,
    ) -> Result<Vec<usize>, String> {
        let children = self.children(segment, kind)?;
        let (ty, prefix) = children.split_last().ok_or_else(invalid)?;
        let (keyword, names) = prefix.split_last().ok_or_else(invalid)?;
        self.tokens(&[(*keyword, separator)])?;
        let type_token = self.only(self.only(*ty, &K::TypeExpression)?, &K::TypeHead)?;
        self.tokens(&[(type_token, expected_type)])?;
        let ty = BuiltinId::language_core(expected_type)?;
        if names.is_empty() || names.len() % 2 != 1 {
            return Err(invalid());
        }
        let mut result = Vec::new();
        for (ordinal, token) in names.iter().copied().enumerate() {
            if ordinal % 2 == 1 {
                self.tokens(&[(token, ",")])?;
                continue;
            }
            let name = self.identifier(token)?;
            if result
                .iter()
                .any(|id: &usize| check.bindings[*id].0 == name)
            {
                return Err(invalid());
            }
            let id = check.bindings.len();
            check
                .bindings
                .push((name.to_owned(), ty.clone(), self.range(token)?));
            result.push(id);
        }
        Ok(result)
    }
    fn term(
        &self,
        check: &mut SequentContext<'_>,
        id: Id,
        scope: &BTreeMap<String, usize>,
    ) -> Result<usize, String> {
        let name = self.only(self.only(id, &K::TermExpression)?, &K::TermReference)?;
        let binding = *scope.get(self.identifier(name)?).ok_or_else(invalid)?;
        Ok(check.term(self.range(id)?, binding))
    }
    fn atom(
        &self,
        check: &mut SequentContext<'_>,
        id: Id,
        scope: &BTreeMap<String, usize>,
        head: &str,
        membership: bool,
    ) -> Result<usize, String> {
        let (left, operator, right) = if membership {
            let [left, operator, right] = self.parts(id, &K::BuiltinPredicateApplication)?;
            self.tokens(&[(operator, "in")])?;
            (left, operator, right)
        } else {
            let segment = self.only(id, &K::PredicateApplication)?;
            let [left, operator, right] = self.parts(segment, &K::PredicateSegment)?;
            let token = self.only(
                self.only(self.only(operator, &K::PredicateHead)?, &K::QualifiedSymbol)?,
                &K::PathSegment,
            )?;
            if self.text(token)? != head
                || !matches!(self.kind(token)?, K::Token(token) if token.kind == SurfaceTokenKind::UserSymbol)
            {
                return Err(invalid());
            }
            (left, operator, right)
        };
        let _ = operator;
        let left = self.term(check, left, scope)?;
        let right = self.term(check, right, scope)?;
        let set = BuiltinId::language_core("set")?;
        if check.bindings[check.terms[right].1].1 != set
            || (!membership && check.bindings[check.terms[left].1].1 != set)
        {
            return Err(invalid());
        }
        // object × set admits static set-to-object widening only, never its reverse.
        Ok(check.formula(
            if membership {
                FormulaKind::Membership
            } else {
                FormulaKind::PredicateApplication
            },
            self.range(id)?,
            vec![],
            vec![left, right],
        ))
    }
    fn condition(
        &self,
        check: &mut SequentContext<'_>,
        id: Id,
        scope: &BTreeMap<String, usize>,
        head: &str,
    ) -> Result<usize, String> {
        if let K::BinaryFormula(operator) = self.kind(id)? {
            if operator.connective != SurfaceFormulaConnective::And || operator.repeated {
                return Err(invalid());
            }
            let [left, and, right] = self.parts(id, self.kind(id)?)?;
            self.tokens(&[(and, "&")])?;
            let left = self.atom(check, left, scope, head, false)?;
            let right = self.atom(check, right, scope, head, false)?;
            Ok(check.formula(
                FormulaKind::Conjunction,
                self.range(id)?,
                vec![left, right],
                vec![],
            ))
        } else {
            self.atom(check, id, scope, head, false)
        }
    }
    fn quantify(
        &self,
        check: &mut SequentContext<'_>,
        binders: &[usize],
        body: usize,
        range: SourceRange,
    ) -> usize {
        let mut guards = Vec::new();
        for binding in binders {
            let term = check.term(check.bindings[*binding].2, *binding);
            guards.push(check.formula(
                FormulaKind::TypeAssertion,
                check.bindings[*binding].2,
                vec![],
                vec![term],
            ));
        }
        let guard = if guards.len() == 1 {
            guards[0]
        } else {
            check.formula(FormulaKind::Conjunction, range, guards, vec![])
        };
        let body = check.formula(FormulaKind::Implication, range, vec![guard, body], vec![]);
        check.formula(FormulaKind::Quantified, range, vec![body], binders.to_vec())
    }
}

// Resolve the written head at the use site. The normalized RHS and its
// formal domains refer exclusively to tokens in the declaring module.
struct ModuleTypes<'a> {
    view: &'a PublishedImportView,
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    aliases: BTreeMap<ModuleId, BTreeMap<String, Vec<TypeAlias>>>,
}

impl ModuleTypes<'_> {
    fn expand(&self, r: &Reader<'_>, ty: Id) -> Result<BuiltinId, String> {
        let children = match r.kind(ty)? {
            K::TypeExpression => r.children(r.only(ty, &K::TypeExpression)?, &K::TypeHead)?,
            K::TermExpression => {
                let name = r
                    .only(ty, &K::TermExpression)
                    .and_then(|reference| r.only(reference, &K::TermReference))
                    .map_err(|_| "checker.alias.role")?;
                r.identifier(name).map_err(|_| "checker.alias.role")?;
                vec![name]
            }
            _ => return Err("checker.alias.role".into()),
        };
        let (path, args) = match children.as_slice() {
            [path @ .., last] if r.kind(*last)? == &K::TypeArguments => {
                let args = r.children(*last, &K::TypeArguments)?;
                let [open, args @ .., close] = args.as_slice() else {
                    return Err(invalid());
                };
                r.tokens(&[(*open, "["), (*close, "]")])?;
                (path, args.iter().step_by(2).copied().collect::<Vec<_>>())
            }
            path => (path, vec![]),
        };
        let module = r.0.module();
        let (qualifier, name) = match path {
            [token] if matches!(r.text(*token)?, "object" | "set") => {
                let name = r.text(*token)?;
                r.tokens(&[(*token, name)])?;
                return BuiltinId::language_core(name);
            }
            [token] => (None, r.identifier(*token)?),
            [q, dot, token] => {
                r.tokens(&[(*dot, ".")])?;
                let q = r.identifier(*q)?;
                if self.resolver.alias_binding_type(module, ty, q)?.is_some() {
                    return Err("checker.alias.hidden-qualifier".into());
                }
                (Some(q), r.identifier(*token)?)
            }
            _ => return Err(invalid()),
        };
        let mut candidates = BTreeMap::new();
        if qualifier.is_none() {
            if self
                .resolver
                .alias_binding_type(module, ty, name)?
                .is_some()
            {
                return Err("checker.alias.role".into());
            }
            let site = r.range(ty)?;
            if let Some(alias) = self.aliases[module]
                .get(name)
                .and_then(|bindings| bindings.iter().rev().find(|a| a.visible_at(site)))
            {
                candidates.insert(module, alias);
            }
        }
        if candidates.is_empty() && module == self.view.module() {
            for (binding, identity, row, _) in self.view.visible_symbols().ok_or_else(invalid)? {
                if qualifier.is_some_and(|q| binding.alias() != q)
                    || row.declaration_kind != "type-alias"
                    || row.fully_qualified_name.rsplit("::").next() != Some(name)
                {
                    continue;
                }
                let module = ModuleId::new(
                    mizar_session::PackageId::new(&identity.package_id),
                    mizar_session::ModulePath::new(&identity.module_path),
                );
                let (owner, aliases) = self.aliases.get_key_value(&module).ok_or_else(invalid)?;
                let alias = aliases
                    .get(name)
                    .and_then(|bindings| bindings.iter().find(|a| a.public))
                    .ok_or_else(invalid)?;
                candidates.insert(owner, alias);
            }
        }
        let mut candidates = candidates.into_iter();
        let (owner, alias) = candidates.next().ok_or("checker.alias.unresolved")?;
        if candidates.next().is_some() {
            return Err("checker.alias.ambiguous".into());
        }
        if alias.formals.len() != args.len() {
            return Err("checker.alias.arity".into());
        }
        let original = Reader(self.resolver.source(owner).ok_or_else(invalid)?.0);
        let mut types = BTreeMap::new();
        for (&(binder, domain), arg) in alias.formals.iter().zip(args) {
            if let Some(domain) = domain {
                let value = r
                    .only(arg, &K::TermExpression)
                    .and_then(|term| r.only(term, &K::TermReference))
                    .map_err(|_| "checker.alias.role")?;
                let declared = self
                    .resolver
                    .alias_binding_type(module, arg, r.identifier(value)?)?
                    .ok_or("checker.alias.value")?;
                let actual = self.expand(r, declared)?;
                let expected = match types.get(&domain) {
                    Some(ty) => ty,
                    None => &BuiltinId::language_core(original.text(domain)?)?,
                };
                if &actual != expected
                    && !(actual == BuiltinId::language_core("set")?
                        && expected == &BuiltinId::language_core("object")?)
                {
                    return Err("checker.alias.domain".into());
                }
            } else {
                types.insert(binder, self.expand(r, arg)?);
            }
        }
        match types.remove(&alias.expansion) {
            Some(result) => Ok(result),
            None => BuiltinId::language_core(original.text(alias.expansion)?),
        }
    }
}

/// Checks bounded applications against the original declarations in a module graph.
/// This returns checked resolution occurrences, without admitting a proof or execution.
pub fn check_module_references(
    resolver: &mizar_resolve::imports::ModuleResolver,
) -> Result<NameRefTable, String> {
    check_references(resolver, resolver.imports(), None, &[], None)
}

fn check_references(
    resolver: &mizar_resolve::imports::ModuleResolver,
    view: &PublishedImportView,
    set_algorithm: Option<Id>,
    available: &[SymbolId],
    set_assertion: Option<(SourceRange, &[Id])>,
) -> Result<NameRefTable, String> {
    use crate::type_checker::TypeHeadInput::{BuiltinObject, BuiltinSet, Symbol};
    let unsupported = || "checker.unsupported-application".to_owned();
    let operand = || "checker.operand-type".to_owned();
    let check = || {
        let (source, _) = resolver.source(view.module()).ok_or_else(unsupported)?;
        let r = Reader(source);
        let (references, inferred) =
            resolver.references_and_selectors(view.module(), set_algorithm)?;
        let mut aliases = BTreeMap::new();
        for module in
            std::iter::once(view.module().clone()).chain(view.summaries().iter().map(|s| {
                ModuleId::new(
                    mizar_session::PackageId::new(&s.module.package_id),
                    mizar_session::ModulePath::new(&s.module.module_path),
                )
            }))
        {
            if let Some((original, _)) = resolver.source(&module) {
                aliases.insert(
                    module,
                    source_type_aliases(original).map_err(|reason| format!("checker.{reason}"))?,
                );
            }
        }
        let types = ModuleTypes {
            resolver,
            view,
            aliases,
        };
        let primitive = |r: &Reader<'_>, ty| match types.expand(r, ty)? {
            t if t == BuiltinId::language_core("set")? => Ok(BuiltinSet),
            t if t == BuiltinId::language_core("object")? => Ok(BuiltinObject),
            _ => Err(unsupported()),
        };
        let domain = |r: &Reader<'_>, ty| {
            if set_algorithm.is_none()
                && let Some(owner) = resolver.plain_structure(r.0.module(), ty)?
            {
                return Ok(Symbol(owner.clone()));
            }
            primitive(r, ty)
        };
        // Formation is required even if the body never reads the binder.
        for (_, segment) in source.arena().iter() {
            if set_algorithm.is_none()
                && segment.kind() == &K::QuantifierVariableSegment
                && let Some(&ty) = segment.children().last()
                && let Ok(head) = r.only(ty, &K::TypeExpression)
                && let Some(&name) = r.children(head, &K::TypeHead)?.first()
                && (r.identifier(name).is_ok()
                    || resolver.plain_structure(source.module(), ty)?.is_some())
            {
                domain(&r, ty)?;
            }
        }
        let comma_list = |r: &Reader<'_>, children: &[Id]| {
            if !children.is_empty() && children.len().is_multiple_of(2) {
                return Err(unsupported());
            }
            let mut values = Vec::new();
            for (index, id) in children.iter().copied().enumerate() {
                if index % 2 == 0 {
                    values.push(id);
                } else {
                    r.tokens(&[(id, ",")])?;
                }
            }
            Ok(values)
        };
        let bodies = source
            .arena()
            .iter()
            .filter(|(_, node)| node.kind() == &K::AlgorithmBody)
            .map(|(id, _)| r.range(id))
            .collect::<Result<Vec<_>, _>>()?;
        let clauses = source
            .arena()
            .iter()
            .filter(|(_, node)| {
                matches!(
                    node.kind(),
                    K::AssertStatement
                        | K::LoopInvariantClause
                        | K::LoopDecreasingClause
                        | K::ProofBlock
                        | K::JustificationClause
                        | K::TypeExpression
                )
            })
            .map(|(id, _)| r.range(id))
            .collect::<Result<Vec<_>, _>>()?;
        let mut results = BTreeMap::new();
        // An inferred receiver can hide a qualifier even in a bare return.
        let mut operands: Vec<_> = inferred.keys().map(|&id| (id, BuiltinObject)).collect();
        if let Some((_, terms)) = set_assertion {
            operands.extend(terms.iter().map(|&id| (id, BuiltinSet)));
        }
        for (_, reference) in references.iter() {
            if reference.recovery() != RecoveryState::Normal {
                return Err(unsupported());
            }
            let site = reference.site().node();
            let prefix = r.kind(site)? == &K::PredicateSegment
                && matches!(r.nodes(site)?, [head, ..] if r.kind(*head)? == &K::PredicateHead);
            let actuals = match r.kind(site)? {
                K::PredicateSegment if prefix => r.predicate_list(&r.nodes(site)?[1..])?,
                K::PredicateSegment | K::BuiltinPredicateApplication => {
                    let [left, _, right] = r.parts(site, r.kind(site)?)?;
                    vec![left, right]
                }
                K::TermReference => vec![],
                K::SelectorAccess if r.nodes(site)?.len() == 3 => vec![],
                K::ApplicationTerm | K::SelectorAccess => {
                    let children = r.children(site, r.kind(site)?)?;
                    let offset = if r.kind(site)? == &K::SelectorAccess {
                        3
                    } else {
                        1
                    };
                    let [open, args @ .., close] =
                        children.get(offset..).ok_or_else(unsupported)?
                    else {
                        return Err(unsupported());
                    };
                    r.tokens(&[(*open, "("), (*close, ")")])?;
                    comma_list(&r, args)?
                }
                K::Reference | K::QualifiedReference => vec![],
                _ => return Err(unsupported()),
            };
            let expected = match reference.resolution() {
                NameResolution::ResolvedBuiltin(builtin)
                    if builtin.builtin() == &BuiltinId::language_core("in")?
                        && matches!(
                            r.kind(site)?,
                            K::PredicateSegment | K::BuiltinPredicateApplication
                        ) =>
                {
                    vec![BuiltinObject, BuiltinSet]
                }
                NameResolution::Resolved(target) => {
                    let (original, symbols) = resolver
                        .source(target.symbol().module())
                        .ok_or_else(unsupported)?;
                    let symbol = symbols
                        .symbols()
                        .get(target.symbol())
                        .ok_or_else(unsupported)?;
                    let declaration = resolver.declaration(target.symbol())?;
                    let p = &Reader(original);
                    if matches!(r.kind(site)?, K::Reference | K::QualifiedReference) {
                        if !matches!(
                            (symbol.kind(), p.kind(declaration)?),
                            (SymbolKind::Predicate, K::PredicateDefinition)
                                | (SymbolKind::Functor, K::FunctorDefinition)
                                | (SymbolKind::Mode, K::ModeDefinition)
                                | (SymbolKind::Attribute, K::AttributeDefinition)
                                | (SymbolKind::Theorem, K::TheoremItem)
                                | (SymbolKind::Lemma, K::LemmaItem)
                        ) {
                            return Err(unsupported());
                        }
                        continue;
                    }
                    let mut structure_domains = true;
                    let formals = match (symbol.kind(), r.kind(site)?) {
                        (
                            SymbolKind::Functor,
                            K::TermReference | K::ApplicationTerm | K::SelectorAccess,
                        ) => {
                            let [keyword, label, colon, pattern, arrow, result, ..] =
                                p.nodes(declaration)?
                            else {
                                return Err(unsupported());
                            };
                            if p.kind(declaration)? != &K::FunctorDefinition
                                || p.kind(*pattern)? != &K::FunctorPattern
                            {
                                return Err(unsupported());
                            }
                            p.tokens(&[(*keyword, "func"), (*colon, ":"), (*arrow, "->")])?;
                            p.identifier(*label)?;
                            let [head, tail @ ..] = p.nodes(*pattern)? else {
                                return Err(unsupported());
                            };
                            if p.text(*head)? != reference.site().spelling() {
                                return Err(unsupported());
                            }
                            let ty = primitive(p, *result)?;
                            if set_algorithm.is_some() && ty != BuiltinSet {
                                return Err(operand());
                            }
                            results.insert(site, ty);
                            match tail {
                                [] if actuals.is_empty() => vec![],
                                [open, args @ .., close] if !args.is_empty() => {
                                    p.tokens(&[(*open, "("), (*close, ")")])?;
                                    comma_list(p, args)?
                                }
                                _ => return Err(unsupported()),
                            }
                        }
                        (SymbolKind::Predicate, K::PredicateSegment) => {
                            let children = p.children(declaration, &K::PredicateDefinition)?;
                            let pattern = children
                                .into_iter()
                                .find(|id| {
                                    p.kind(*id).is_ok_and(|kind| kind == &K::PredicatePattern)
                                })
                                .ok_or_else(unsupported)?;
                            match p.nodes(pattern)? {
                                [left, _, right] if !prefix => vec![*left, *right],
                                [head, args @ ..]
                                    if prefix
                                        && matches!(p.kind(*head)?, K::Token(t)
                                            if (t.kind == SurfaceTokenKind::Identifier || set_algorithm.is_none() && t.kind == SurfaceTokenKind::UserSymbol)
                                                && t.text.as_ref() == reference.site().spelling()) =>
                                {
                                    p.predicate_list(args)?
                                }
                                _ => return Err(unsupported()),
                            }
                        }
                        (SymbolKind::Algorithm, K::ApplicationTerm | K::SelectorAccess) => {
                            // A resolved declaration is not a linked callee. Calls
                            // supply values in executable bodies only, never clauses.
                            let call = r.range(site)?;
                            let contains_call = |span: &SourceRange| {
                                call.start >= span.start && call.end <= span.end
                            };
                            if !bodies.iter().any(contains_call)
                                || clauses.iter().any(contains_call)
                                || set_algorithm.is_some()
                                    && (!available.contains(target.symbol())
                                        || target.symbol().module() == view.module())
                            {
                                return Err(unsupported());
                            }
                            let children = p.children(declaration, &K::AlgorithmDefinition)?;
                            let header = if let [termination, rest @ ..] = children.as_slice()
                                && p.kind(*termination)? == &K::AlgorithmTerminationClause
                            {
                                let token = p.only(*termination, &K::AlgorithmTerminationClause)?;
                                p.tokens(&[(token, "terminating")])?;
                                rest
                            } else {
                                children.as_slice()
                            };
                            let [keyword, header @ ..] = header else {
                                return Err(unsupported());
                            };
                            p.tokens(&[(*keyword, "algorithm")])?;
                            let header = if let [label, colon, rest @ ..] = header
                                && p.text(*colon).is_ok_and(|text| text == ":")
                            {
                                p.identifier(*label)?;
                                p.tokens(&[(*colon, ":")])?;
                                rest
                            } else {
                                header
                            };
                            let [name, parameters, arrow, result, .., body, semi] = header else {
                                return Err(unsupported());
                            };
                            p.identifier(*name)?;
                            p.tokens(&[(*arrow, "->"), (*semi, ";")])?;
                            let ty = domain(p, *result)?;
                            if set_algorithm.is_some() && ty != BuiltinSet {
                                return Err(operand());
                            }
                            structure_domains = matches!(ty, Symbol(_))
                                || p.only(*result, &K::TypeExpression)
                                    .and_then(|head| p.only(head, &K::TypeHead))
                                    .and_then(|token| p.text(token))
                                    == Ok("set");
                            results.insert(site, ty);
                            if p.kind(*body)? != &K::AlgorithmBody {
                                return Err(unsupported());
                            }
                            let parameters = p.children(*parameters, &K::AlgorithmParameters)?;
                            let [open, names @ .., close] = parameters.as_slice() else {
                                return Err(unsupported());
                            };
                            p.tokens(&[(*open, "("), (*close, ")")])?;
                            comma_list(p, names)?
                        }
                        _ => return Err(unsupported()),
                    };
                    let mut names = Vec::new();
                    let mut types = Vec::new();
                    for formal in formals {
                        let name = p.identifier(formal)?;
                        if names.contains(&name) {
                            return Err(unsupported());
                        }
                        names.push(name);
                        let ty = resolver
                            .binding_type(original.module(), declaration, name)?
                            .ok_or_else(unsupported)?;
                        types.push(if structure_domains {
                            domain(p, ty)?
                        } else {
                            primitive(p, ty)?
                        });
                    }
                    types
                }
                _ => return Err(unsupported()),
            };
            if actuals.len() != expected.len() {
                return Err("checker.arity".to_owned());
            }
            // The isolated assertion profile only abstracts plain set values.
            if set_assertion.is_some_and(|(span, _)| {
                let at = reference.site().range();
                span.start <= at.start && at.end <= span.end
            }) && !matches!(reference.resolution(), NameResolution::ResolvedBuiltin(_))
                && (expected.iter().any(|ty| *ty != BuiltinSet)
                    || results.get(&site).is_some_and(|ty| *ty != BuiltinSet))
            {
                return Err(operand());
            }
            operands.extend(actuals.into_iter().zip(expected));
        }
        // References are in source order. An outer use precedes the headers
        // of its nested operands, so compare only after checking every head.
        operands.reverse();
        while let Some((actual, expected)) = operands.pop() {
            let hidden = inferred.get(&actual);
            // Follow inferred local copies only towards earlier initializers.
            let mut term = r.only(actual, &K::TermExpression)?;
            let mut fields = Vec::new();
            let mut actual = loop {
                if let Some(ty) = results.get(&term) {
                    break ty.clone();
                }
                if r.kind(term)? == &K::ItTerm && set_algorithm.is_none() {
                    r.tokens(&[(r.only(term, &K::ItTerm)?, "it")])?;
                    let ty = resolver
                        .binding_type(source.module(), term, "it")?
                        .ok_or_else(operand)?;
                    let token = r.only(r.only(ty, &K::TypeExpression)?, &K::TypeHead)?;
                    if !matches!(r.text(token)?, "object" | "set") {
                        return Err(unsupported());
                    }
                    break primitive(&r, ty)?;
                }
                if r.kind(term)? == &K::SetEnumeration && set_algorithm.is_none() {
                    let [open, elements @ .., close] = r.nodes(term)? else {
                        return Err(unsupported());
                    };
                    r.tokens(&[(*open, "{"), (*close, "}")])?;
                    // Enqueue a shared initializer's element checks only once.
                    results.insert(term, BuiltinSet);
                    operands.extend(
                        comma_list(&r, elements)?
                            .into_iter()
                            .rev()
                            .map(|id| (id, BuiltinObject)),
                    );
                    break BuiltinSet;
                }
                let name = match (r.kind(term)?, r.nodes(term)?) {
                    (K::SelectorAccess, [base, dot, name]) if set_algorithm.is_none() => {
                        r.tokens(&[(*dot, ".")])?;
                        fields.push(r.identifier(*name)?);
                        term = *base;
                        continue;
                    }
                    (K::TermReference, [path])
                        if set_algorithm.is_none() && r.kind(*path)? == &K::QualifiedSymbol =>
                    {
                        let (field, receiver) = r.symbol_name(*path)?;
                        fields.push(field);
                        receiver.ok_or_else(operand)?
                    }
                    _ => r.identifier(r.only(term, &K::TermReference)?)?,
                };
                let binding = resolver
                    .binding(source.module(), term, name)?
                    .ok_or_else(operand)?;
                if r.kind(binding)? != &K::VariableBinding {
                    break domain(&r, binding)?;
                }
                if set_algorithm.is_some() {
                    // The body pass checks every initializer before exposing it.
                    break BuiltinSet;
                }
                let [_, assign, init] = r.parts(binding, &K::VariableBinding)?;
                r.tokens(&[(assign, ":=")])?;
                if r.range(init)?.end > r.range(term)?.start {
                    return Err(operand());
                }
                term = r.only(init, &K::TermExpression)?;
            };
            // Follow selectors from the inferred base outwards. Each field's
            // type is resolved in the declaring module, even across a facade.
            for field in fields.into_iter().rev() {
                let Symbol(owner) = &actual else {
                    if let Some(name) = hidden {
                        return Err(format!("name.hidden-qualifier: {name}"));
                    }
                    return Err(operand());
                };
                let p = Reader(resolver.source(owner.module()).ok_or_else(unsupported)?.0);
                let mut found = None;
                for &id in p.nodes(resolver.declaration(owner)?)? {
                    if p.kind(id)? == &K::StructureField {
                        let [_, key, _, ty, _] = p.parts(id, &K::StructureField)?;
                        if p.identifier(key)? == field && found.replace(ty).is_some() {
                            return Err(operand());
                        }
                    }
                }
                actual = domain(&p, found.ok_or_else(operand)?)?;
                if !matches!(actual, BuiltinSet | Symbol(_)) {
                    return Err(operand());
                }
            }
            if actual != expected && expected != BuiltinObject {
                return Err(operand());
            }
        }
        Ok(references)
    };
    check().map_err(|error| {
        if error == "alias.uninstantiated" {
            format!("checker.{error}")
        } else if error == invalid() {
            unsupported()
        } else {
            error
        }
    })
}

pub mod prefix;

/// A single mathematical term in a loaded Algorithm body. The site is scoped
/// to the entry source. The declaration is scoped to the original provider.
/// This view supplies no domain proof, executable binding or Core input.
#[derive(Debug)]
pub struct NullarySetUse<'a> {
    pub algorithm: &'a SymbolId,
    pub source_hash: mizar_session::Hash,
    pub site: ReferenceSite,
    pub target: &'a SymbolEntry,
    pub definition_hash: mizar_session::Hash,
    pub definition_range: SourceRange,
    pub result: BuiltinId,
}

/// Inspect a resolved, argument-free functor with an explicit set result.
/// Select by declaration and node in this snapshot, never by text or range.
/// Other terms, including lexical reads, are outside this query.
pub fn inspect_nullary_set_use<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    snapshot: mizar_session::BuildSnapshotId,
    algorithm: &SymbolId,
    occurrence: Id,
) -> Result<NullarySetUse<'a>, String> {
    resolver.current_interface(snapshot).ok_or_else(invalid)?;
    let (source, env) = resolver.source(resolver.entry()).ok_or_else(invalid)?;
    let owner = env.symbols().get(algorithm).ok_or_else(invalid)?;
    let r = Reader(source);
    let block = resolver.declaration(owner.symbol())?;
    let [.., body, _] = r.nodes(block)? else {
        return Err(invalid());
    };
    if owner.kind() != SymbolKind::Algorithm
        || r.kind(block)? != &K::AlgorithmDefinition
        || r.kind(*body)? != &K::AlgorithmBody
        || !matches!(
            (r.kind(occurrence)?, r.nodes(occurrence)?),
            (K::TermReference, [_]) | (K::SelectorAccess, [_, _, _])
        )
    {
        return Err(invalid());
    }
    let mut pending = vec![*body];
    loop {
        let id = pending.pop().ok_or_else(invalid)?;
        if id == occurrence {
            break;
        }
        pending.extend_from_slice(r.nodes(id)?);
    }
    let refs = check_module_references(resolver)?;
    let (_, reference) = refs
        .iter()
        .find(|(_, entry)| entry.site().node() == occurrence)
        .ok_or_else(invalid)?;
    let NameResolution::Resolved(resolved) = reference.resolution() else {
        return Err(invalid());
    };
    let symbol = resolved.symbol();
    let (original, symbols) = resolver.source(symbol.module()).ok_or_else(invalid)?;
    let target = symbols.symbols().get(symbol).ok_or_else(invalid)?;
    let p = Reader(original);
    let declaration = resolver.declaration(symbol)?;
    let [_, _, _, pattern, _, result, ..] = p.nodes(declaration)? else {
        return Err(invalid());
    };
    if target.kind() != SymbolKind::Functor || p.kind(declaration)? != &K::FunctorDefinition {
        return Err(invalid());
    }
    p.only(*pattern, &K::FunctorPattern)?;
    let head = p.only(*result, &K::TypeExpression)?;
    let ty = p.text(p.only(head, &K::TypeHead)?)?;
    if ty != "set" {
        return Err(invalid());
    }
    Ok(NullarySetUse {
        algorithm: owner.symbol(),
        source_hash: source.source_context().ok_or_else(invalid)?.source_hash,
        site: reference.site().clone(),
        target,
        definition_hash: original.source_context().ok_or_else(invalid)?.source_hash,
        definition_range: p.range(declaration)?,
        result: BuiltinId::language_core(ty)?,
    })
}

/// Check the entry's set Algorithm independently of later theorem obligations.
/// The typed children identify lexical binders and ordered operands. No
/// mathematical application here selects an executable implementation.
pub fn check_module_set_algorithm(
    resolver: &mizar_resolve::imports::ModuleResolver,
) -> Result<
    (
        crate::typed_ast::TypedArena,
        BTreeMap<crate::typed_ast::TypedNodeId, SymbolId>,
    ),
    String,
> {
    check_linked_set_algorithm(resolver, &[], false)
}

/// Check executable calls by original symbol. Complete-module consumers
/// cannot skip trailing proof items as a selected comparison can.
pub fn check_linked_set_algorithm(
    resolver: &mizar_resolve::imports::ModuleResolver,
    available: &[SymbolId],
    complete: bool,
) -> Result<
    (
        crate::typed_ast::TypedArena,
        BTreeMap<crate::typed_ast::TypedNodeId, SymbolId>,
    ),
    String,
> {
    let unsupported = || "algorithms.unsupported_source_types".to_owned();
    let (source, symbols) = resolver.source(resolver.entry()).ok_or_else(unsupported)?;
    let r = Reader(source);
    let items = r.nodes(source_items(source, symbols)?)?;
    let imports = items
        .iter()
        .take_while(|&&id| r.kind(id) == Ok(&K::ImportItem))
        .count();
    let (record, rest) = match &items[imports..] {
        [decl, rest @ ..]
            if matches!(r.nodes(*decl)?, [_, owner, _, _]
            if r.kind(*decl)? == &K::DefinitionBlockItem && r.kind(*owner)? == &K::StructureDefinition) =>
        {
            (Some(r.nodes(*decl)?[1]), rest)
        }
        rest => (None, rest),
    };
    let [block, following @ ..] = rest else {
        return Err(unsupported());
    };
    if !following
        .iter()
        .all(|&id| matches!(r.kind(id), Ok(K::TheoremItem | K::LemmaItem)))
    {
        return Err(unsupported());
    }
    if complete && !following.is_empty() {
        return Err(unsupported());
    }
    check_set_block(
        resolver,
        available,
        *block,
        record,
        !following.is_empty(),
        None,
    )
}

type SetBlock = (
    crate::typed_ast::TypedArena,
    BTreeMap<crate::typed_ast::TypedNodeId, SymbolId>,
);

/// Split a complete module at its first public Algorithm block. The caller
/// must separately replay the mathematical prefix when present. No selected
/// comparison can stand in for checking the entire suffix.
pub fn check_set_module(
    resolver: &mizar_resolve::imports::ModuleResolver,
    available: &[SymbolId],
) -> Result<(bool, Vec<SetBlock>), String> {
    let unsupported = || "algorithms.unsupported_source_types".to_owned();
    let (source, symbols) = resolver.source(resolver.entry()).ok_or_else(unsupported)?;
    let r = Reader(source);
    let items = r.nodes(source_items(source, symbols)?)?;
    let mut prior = available.to_vec();
    let mut checked = Vec::new();
    let mut record = None;
    let mut math = false;
    for &block in items {
        if checked.is_empty()
            && !matches!(r.nodes(block)?, [_, .., decl, _, _] if r.kind(block)? == &K::DefinitionBlockItem && r.kind(*decl)? == &K::AlgorithmDefinition)
        {
            if r.kind(block)? != &K::ImportItem {
                math = true;
                if let [_, decl, _, _] = r.nodes(block)?
                    && r.kind(block)? == &K::DefinitionBlockItem
                    && r.kind(*decl)? == &K::StructureDefinition
                {
                    record = Some(*decl);
                }
            }
            continue;
        }
        if r.kind(block)? != &K::DefinitionBlockItem {
            return Err(unsupported());
        }
        let (typed, origins) = check_set_block(
            resolver,
            &prior,
            block,
            record,
            false,
            Some((resolver.entry(), &check_module_references(resolver)?)),
        )?;
        prior.push(origins[&typed.root().ok_or_else(unsupported)?].clone());
        checked.push((typed, origins));
    }
    if checked.is_empty() {
        return Err(unsupported());
    }
    Ok((math, checked))
}

fn check_set_block(
    resolver: &mizar_resolve::imports::ModuleResolver,
    available: &[SymbolId],
    block: Id,
    record: Option<Id>,
    following: bool,
    staged_input: Option<(&ModuleId, &NameRefTable)>,
) -> Result<SetBlock, String> {
    use crate::typed_ast::{TypedArenaBuilder, TypedNode, TypedNodeId, TypingState};
    let unsupported = || "algorithms.unsupported_source_types".to_owned();
    let staged = staged_input.is_some();
    let module = staged_input.map_or(resolver.entry(), |(owner, _)| owner);
    let (source, symbols) = resolver.source(module).ok_or_else(unsupported)?;
    let r = Reader(source);
    let parts = r.children(block, &K::DefinitionBlockItem)?;
    let [_, parameters @ .., algorithm, _, _] = parts.as_slice() else {
        return Err(unsupported());
    };
    let algorithm = *algorithm;
    if r.kind(algorithm)? != &K::AlgorithmDefinition {
        return Err(unsupported());
    }
    let [kw, name, params, arrow, result, clauses @ .., body, semi] = r.nodes(algorithm)? else {
        return Err(unsupported());
    };
    r.tokens(&[(*kw, "algorithm"), (*arrow, "->"), (*semi, ";")])?;
    let args = r.children(*params, &K::AlgorithmParameters)?;
    let mut inputs = Vec::new();
    let mut names = BTreeSet::new();
    for &parameter in parameters {
        let [kw, segment, semi] = r.parts(parameter, &K::DefinitionParameter)?;
        r.tokens(&[(kw, "let"), (semi, ";")])?;
        let [binders @ .., be, ty] = r.nodes(segment)? else {
            return Err(unsupported());
        };
        if r.kind(segment)? != &K::QualifiedVariableSegment || binders.len().is_multiple_of(2) {
            return Err(unsupported());
        }
        r.tokens(&[(*be, "be")])?;
        for (i, &binder) in binders.iter().enumerate() {
            if i % 2 == 1 {
                r.tokens(&[(binder, ",")])?;
                continue;
            }
            let name = r.identifier(binder)?;
            if name == "result" || !names.insert(name) {
                return Err(unsupported());
            }
            inputs.push((binder, *ty));
        }
    }
    if (!staged && inputs.len() > 1) || args.len() != 2 + (inputs.len() * 2).saturating_sub(1) {
        return Err(unsupported());
    }
    for (i, &(binder, _)) in inputs.iter().enumerate() {
        if r.identifier(binder)? != r.identifier(args[2 * i + 1])? {
            return Err(unsupported());
        }
    }
    let ty = inputs.first().map(|&(_, ty)| ty);
    let [_, list, _] = r.parts(*body, &K::AlgorithmBody)?;
    let entry = declaration_at(symbols, r.range(algorithm)?)?;
    let assertions = r
        .nodes(list)?
        .iter()
        .copied()
        .filter(|&id| r.kind(id) == Ok(&K::AssertStatement))
        .map(|id| r.range(id))
        .collect::<Result<Vec<_>, _>>()?;
    let is_set = |id| {
        r.only(id, &K::TypeExpression)
            .and_then(|head| r.only(head, &K::TypeHead))
            .and_then(|t| r.text(t))
            == Ok("set")
    };
    if entry.kind() != SymbolKind::Algorithm
        || entry.primary_spelling() != r.identifier(*name)?
        || entry.visibility() != mizar_resolve::env::Visibility::Public
        || inputs.iter().skip(1).any(|&(_, ty)| !is_set(ty))
    {
        return Err(unsupported());
    }
    let owner = ty
        .filter(|&id| !is_set(id))
        .map(|id| {
            resolver
                .plain_structure(source.module(), id)?
                .ok_or_else(unsupported)
        })
        .transpose()?;
    let returns_record = !is_set(*result);
    if returns_record
        && (!staged
            || owner.is_none()
            || resolver.plain_structure(source.module(), *result)? != owner)
        || owner.is_some() && inputs.len() != 1
        || !staged && record.is_some() && owner.is_none()
    {
        return Err(unsupported());
    }
    if owner.is_some() {
        let [stmt] = r.nodes(list)? else {
            return Err(unsupported());
        };
        if !clauses.is_empty() || following || r.kind(*stmt)? != &K::ReturnStatement {
            return Err(unsupported());
        }
        let [_, expr, _] = r.parts(*stmt, &K::ReturnStatement)?;
        let term = r.only(expr, &K::TermExpression)?;
        match (record, r.kind(term)?, r.nodes(term)?) {
            (Some(_), K::SelectorAccess, [_, _, _]) if !returns_record => {}
            (Some(_), K::TermReference, [_]) if returns_record => {}
            (None, K::ApplicationTerm | K::SelectorAccess, [.., open, arg, close])
                if r.kind(*arg)? == &K::TermExpression =>
            {
                r.tokens(&[(*open, "("), (*close, ")")])?;
                r.only(r.only(*arg, &K::TermExpression)?, &K::TermReference)?;
            }
            _ => return Err(unsupported()),
        }
    }
    let references = if let Some((_, references)) = staged_input {
        references
    } else if owner.is_some() {
        &check_module_references(resolver)?
    } else {
        &check_references(
            resolver,
            resolver.imports(),
            Some(algorithm),
            available,
            None,
        )?
    };
    let targets = references
        .iter()
        .map(|(_, e)| (e.site().node(), e.resolution()))
        .collect::<BTreeMap<_, _>>();
    let mut arena = TypedArenaBuilder::new();
    let mut push = |id, kind: &str, children| {
        arena
            .push(
                TypedNode::new(kind, SourceAnchor::Range(r.range(id)?))
                    .with_resolved_node(id)
                    .with_typing(TypingState::Successful)
                    .with_children(children),
            )
            .map_err(|_| unsupported())
    };
    let mut nodes = BTreeMap::<Id, TypedNodeId>::new();
    let mut children = Vec::new();
    let mut origins = BTreeMap::new();
    let mut selectors = BTreeMap::new();
    for &(binder, _) in &inputs {
        let mut fields = Vec::new();
        if let Some(decl) = record.filter(|_| owner.is_some()) {
            let owner = owner.ok_or_else(unsupported)?;
            if owner.module() != source.module() || resolver.declaration(owner)? != decl {
                return Err(unsupported());
            }
            let [_, _, _, members @ .., _, _] = r.nodes(decl)? else {
                return Err(unsupported());
            };
            for &field in members {
                let [_, key, _, domain, _] = r.parts(field, &K::StructureField)?;
                let selector = declaration_at(symbols, r.range(field)?)?;
                if !is_set(domain)
                    || selector.kind() != SymbolKind::Selector
                    || selectors
                        .insert(r.identifier(key)?, selector.symbol())
                        .is_some()
                {
                    return Err(unsupported());
                }
                let slot = push(field, "field", vec![])?;
                origins.insert(slot, selector.symbol().clone());
                fields.push(slot);
            }
        }
        let input = push(binder, "parameter", fields)?;
        if let Some(symbol) = owner {
            origins.insert(input, symbol.clone());
        }
        nodes.insert(binder, input);
        children.push(input);
    }
    let output = push(*result, "result", vec![])?;
    nodes.insert(*result, output);
    let mut mutable = BTreeSet::new();
    if returns_record {
        origins.insert(output, owner.ok_or_else(unsupported)?.clone());
    }
    let mut post = false;
    let span = r.range(algorithm)?;
    // Frontend nodes are in child-before-parent order. Keep each occurrence,
    // including both branches and the operands of specification-only calls.
    for (id, node) in source.arena().iter() {
        let SourceAnchor::Range(range) = node.origin().anchor() else {
            return Err(unsupported());
        };
        if range.start < span.start || range.end > span.end {
            continue;
        }
        let get = |id: &Id| nodes.get(id).copied().ok_or_else(unsupported);
        let value = |expr: &Id| {
            if r.kind(*expr)? != &K::TermExpression {
                return Err(unsupported());
            }
            get(expr)
        };
        let binding = |token| {
            let name = r.identifier(token)?;
            let site = resolver
                .binding(source.module(), id, name)?
                .ok_or_else(unsupported)?;
            // Grouped parameters share the type node returned by binding().
            Ok::<_, String>(
                inputs
                    .iter()
                    .find(|&&(binder, ty)| ty == site && r.identifier(binder) == Ok(name))
                    .map_or(site, |&(binder, _)| binder),
            )
        };
        let mut origin = None;
        let (kind, children) = match (node.kind(), node.children()) {
            (K::TermExpression, [term])
                if owner.is_some()
                    && matches!(r.nodes(*term)?, [_, _, _])
                    && r.kind(*term)? == &K::SelectorAccess =>
            {
                let [base, dot, key] = r.parts(*term, &K::SelectorAccess)?;
                r.tokens(&[(dot, ".")])?;
                let input = binding(r.only(base, &K::TermReference)?)?;
                if input != inputs[0].0 || targets.contains_key(term) {
                    return Err(unsupported());
                }
                origin =
                    Some((*selectors.get(r.identifier(key)?).ok_or_else(unsupported)?).clone());
                ("select", vec![get(&input)?])
            }
            (K::TermExpression, [term]) => match targets.get(term) {
                Some(NameResolution::Resolved(target)) => {
                    if let Some(owner) = owner {
                        let callee = target.symbol();
                        let p = Reader(resolver.source(callee.module()).ok_or_else(unsupported)?.0);
                        let decl = resolver.declaration(callee)?;
                        let [_, _, _, _, result, ..] = p.nodes(decl)? else {
                            return Err(unsupported());
                        };
                        if record.is_some()
                            || !available.contains(callee)
                            || callee.module() == source.module()
                            || p.kind(decl)? != &K::AlgorithmDefinition
                            || if returns_record {
                                resolver.plain_structure(callee.module(), *result)? != Some(owner)
                            } else {
                                p.only(*result, &K::TypeExpression)
                                    .and_then(|head| p.only(head, &K::TypeHead))
                                    .and_then(|token| p.text(token))
                                    != Ok("set")
                            }
                            || owner.module() == source.module()
                        {
                            return Err(unsupported());
                        }
                    }
                    if staged {
                        let kind = resolver
                            .source(target.symbol().module())
                            .and_then(|(_, env)| env.symbols().get(target.symbol()))
                            .ok_or_else(unsupported)?
                            .kind();
                        // Mathematical terms in an assertion never supply executable values.
                        if assertions
                            .iter()
                            .any(|a| a.start <= range.start && range.end <= a.end)
                        {
                            if kind != SymbolKind::Functor {
                                return Err(unsupported());
                            }
                        } else if kind != SymbolKind::Algorithm
                            || !available.contains(target.symbol())
                        {
                            return Err(unsupported());
                        }
                    }
                    origin = Some(target.symbol().clone());
                    let args = r
                        .nodes(*term)?
                        .iter()
                        .filter(|&&i| r.kind(i) == Ok(&K::TermExpression))
                        .map(get)
                        .collect::<Result<_, _>>()?;
                    ("apply", args)
                }
                None => (
                    "read",
                    vec![get(&binding(r.only(*term, &K::TermReference)?)?)?],
                ),
                _ => return Err(unsupported()),
            },
            (K::BuiltinPredicateApplication, [left, op, right]) => {
                let op = match r.text(*op)? {
                    "=" => "equal",
                    "<>" => "unequal",
                    "in" if matches!(
                        targets.get(&id),
                        Some(NameResolution::ResolvedBuiltin(_))
                    ) =>
                    {
                        "member"
                    }
                    _ => return Err(unsupported()),
                };
                (op, vec![get(left)?, get(right)?])
            }
            (K::PredicateSegment, [head, args @ ..]) if r.kind(*head)? == &K::PredicateHead => {
                let Some(NameResolution::Resolved(target)) = targets.get(&id) else {
                    return Err(unsupported());
                };
                origin = Some(target.symbol().clone());
                (
                    "predicate",
                    r.predicate_list(args)?
                        .iter()
                        .map(get)
                        .collect::<Result<_, _>>()?,
                )
            }
            (K::PrefixFormula(_), [op, child]) if r.text(*op)? == "not" => {
                ("not", vec![get(child)?])
            }
            (K::BinaryFormula(op), [left, _, right]) if !op.repeated => {
                let op = match op.connective {
                    SurfaceFormulaConnective::And => "and",
                    SurfaceFormulaConnective::Or => "or",
                    SurfaceFormulaConnective::Iff => "iff",
                    _ => return Err(unsupported()),
                };
                (op, vec![get(left)?, get(right)?])
            }
            (K::ParenthesizedFormula, [_, child, _])
            | (K::FormulaExpression | K::PredicateApplication, [child]) => {
                nodes.insert(id, get(child)?);
                continue;
            }
            (K::AlgorithmRequiresClause, [_, expr]) if !post => ("requires", vec![get(expr)?]),
            (K::AlgorithmEnsuresClause, [_, expr]) => {
                post = true;
                ("ensures", vec![get(expr)?])
            }
            (K::VariableDeclaration, [kw, local, _]) if r.kind(*local)? == &K::VariableBinding => {
                let [name, assign, expr] = r.parts(*local, &K::VariableBinding)?;
                let name = r.identifier(name)?;
                if !names.insert(name) || name == "result" {
                    return Err(unsupported());
                }
                r.tokens(&[(assign, ":=")])?;
                let kind = match r.text(*kw)? {
                    "var" => {
                        mutable.insert(*local);
                        "local:var"
                    }
                    "const" => "local:const",
                    _ => return Err(unsupported()),
                };
                let decl = push(id, kind, vec![value(&expr)?])?;
                nodes.insert(*local, decl);
                nodes.insert(id, decl);
                continue;
            }
            (K::AssignmentStatement, [place, assign, expr, _]) => {
                let dest = binding(r.only(*place, &K::Lvalue)?)?;
                if !mutable.contains(&dest) {
                    return Err(unsupported());
                }
                r.tokens(&[(*assign, ":=")])?;
                ("assign", vec![get(&dest)?, value(expr)?])
            }
            (K::AssertStatement, [_, expr, by @ .., _])
                if by.is_empty()
                    || matches!(by, [clause] if r.kind(*clause)? == &K::JustificationClause) =>
            {
                ("assert", vec![get(expr)?])
            }
            (K::ReturnStatement, [_, expr, _]) => ("return", vec![value(expr)?]),
            (K::IfStatement, [_, condition, _, branch, _, _]) => {
                if staged && r.nodes(*branch)?.len() != 1 {
                    return Err(unsupported());
                }
                ("if", vec![get(condition)?, get(branch)?])
            }
            (K::WhileStatement, [_, condition, _, clauses @ .., branch, _, _]) if staged => {
                // A nested list is either a single return or a nonempty
                // sequence of assignments. Only the latter is a loop body.
                if !matches!(r.nodes(*branch)?, [first, ..] if r.kind(*first)? == &K::AssignmentStatement)
                {
                    return Err(unsupported());
                }
                let mut children = vec![get(condition)?];
                for &clause in clauses {
                    let [keyword, expr, semi] = r
                        .parts(clause, &K::LoopInvariantClause)
                        .map_err(|_| unsupported())?;
                    r.tokens(&[(keyword, "invariant"), (semi, ";")])?;
                    children.push(get(&expr)?);
                }
                children.push(get(branch)?);
                ("while", children)
            }
            (K::AlgorithmStatementList, steps)
                if staged
                    && id != list
                    && !steps.is_empty()
                    && steps
                        .iter()
                        .all(|&s| r.kind(s) == Ok(&K::AssignmentStatement)) =>
            {
                ("body", steps.iter().map(get).collect::<Result<_, _>>()?)
            }
            (K::AlgorithmStatementList, statements) => {
                let (last, before) = statements.split_last().ok_or_else(unsupported)?;
                if r.kind(*last)? != &K::ReturnStatement
                    || (id != list && !before.is_empty())
                    || before.iter().any(|&i| {
                        !matches!(
                            r.kind(i),
                            Ok(K::VariableDeclaration
                                | K::AssignmentStatement
                                | K::AssertStatement
                                | K::IfStatement
                                | K::WhileStatement)
                        )
                    })
                {
                    return Err(unsupported());
                }
                (
                    "body",
                    statements.iter().map(get).collect::<Result<_, _>>()?,
                )
            }
            _ => continue,
        };
        let site = push(id, kind, children)?;
        if let Some(target) = origin {
            origins.insert(site, target);
        }
        nodes.insert(id, site);
    }
    children.push(output);
    for id in clauses.iter().chain([&list]) {
        children.push(*nodes.get(id).ok_or_else(unsupported)?);
    }
    let root = push(algorithm, "algorithm", children)?;
    origins.insert(root, entry.symbol().clone());
    Ok((
        arena.finish(Some(root)).map_err(|_| unsupported())?,
        origins,
    ))
}

fn source_items(source: &SurfaceResolvedArena, symbols: &SymbolEnv) -> Result<Id, String> {
    let context = source.source_context().ok_or_else(invalid)?;
    if context.edition.as_str() != "2026"
        || context.source_id != source.source_id()
        || &context.package_id != source.module().package()
        || &context.module_path != source.module().path()
        || source.module().path().as_str() == "core"
    {
        return Err(invalid());
    }
    mizar_resolve::symbols::validate_source_symbol_env(source, symbols)?;
    if source
        .arena()
        .iter()
        .any(|(_, node)| node.recovery() != RecoveryState::Normal)
    {
        return Err(invalid());
    }
    let r = Reader(source);
    let units = source
        .arena()
        .node(source.arena().root())
        .ok_or_else(invalid)?
        .children()
        .iter()
        .copied()
        .filter(|id| !matches!(r.kind(*id), Ok(K::Token(_))))
        .collect::<Vec<_>>();
    let [unit] = units.as_slice() else {
        return Err(invalid());
    };
    r.only(*unit, &K::CompilationUnit)
}

/// Checks a complete local subset source after edition-bound Frontend intake.
pub fn check_source_sequent<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<SourceSequentCheck<'a>, String> {
    let list = source_items(source, symbols)?;
    let r = Reader(source);
    let [block, theorem] = r.parts(list, &K::ItemList)?;
    if r.range(block)?.end > r.range(theorem)?.start {
        return Err(invalid());
    }
    let context = predicate_context(source, symbols, block)?;
    check_theorem(source, symbols, theorem, context)
}

/// Check the sole exported equivalence with no theorem or imported premise.
pub fn check_predicate_contract(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<(), String> {
    standalone_predicate(source, symbols).map(|_| ())
}

fn standalone_predicate<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<SequentContext<'a>, String> {
    let block = Reader(source).only(source_items(source, symbols)?, &K::ItemList)?;
    if symbols.symbols().iter().count() != 1 || symbols.definitions().iter().count() != 1 {
        return Err(invalid());
    }
    predicate_context(source, symbols, block)
}

/// Check a single importing theorem against the original public predicate.
pub fn check_imported_source_sequent(
    resolver: &mizar_resolve::imports::ModuleResolver,
) -> Result<SourceSequentCheck<'_>, String> {
    let references = check_module_references(resolver)?;
    let (source, symbols) = resolver.source(resolver.entry()).ok_or_else(invalid)?;
    let r = Reader(source);
    let [import, theorem] = r.parts(source_items(source, symbols)?, &K::ItemList)?;
    if r.kind(import)? != &K::ImportItem {
        return Err(invalid());
    }
    let (_, first) = references.iter().next().ok_or_else(invalid)?;
    let NameResolution::Resolved(target) = first.resolution() else {
        return Err(invalid());
    };
    let (original, declarations) = resolver
        .source(target.symbol().module())
        .ok_or_else(invalid)?;
    let context = standalone_predicate(original, declarations)?;
    if references.iter().any(|(_, entry)| {
        !matches!(entry.resolution(), NameResolution::Resolved(found) if found.symbol() == &context.predicate)
    }) {
        return Err("subset.import.foreign_reference".into());
    }
    let check = check_theorem(source, symbols, theorem, context)?;
    if !check.cited() {
        return Err("subset.import.missing_citation".into());
    }
    Ok(check)
}

fn predicate_context<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &SymbolEnv,
    block: Id,
) -> Result<SequentContext<'a>, String> {
    let r = Reader(source);
    let [definition_kw, parameter, definition, end, semi] =
        r.parts(block, &K::DefinitionBlockItem)?;
    r.tokens(&[(definition_kw, "definition"), (end, "end"), (semi, ";")])?;
    let [let_kw, segment, semi] = r.parts(parameter, &K::DefinitionParameter)?;
    r.tokens(&[(let_kw, "let"), (semi, ";")])?;
    let [pred, label, colon, pattern, means, body, semi] =
        r.parts(definition, &K::PredicateDefinition)?;
    r.tokens(&[(pred, "pred"), (colon, ":"), (means, "means"), (semi, ";")])?;
    r.identifier(label)?;
    let [left, head, right] = r.parts(pattern, &K::PredicatePattern)?;
    let head_text = r.text(head)?;
    if head_text != "c="
        || !matches!(r.kind(head)?, K::Token(token) if token.kind == SurfaceTokenKind::UserSymbol)
    {
        return Err(invalid());
    }
    let definition_range = r.range(definition)?;
    let predicate = symbols
        .symbols()
        .iter()
        .find(|entry| {
            entry.kind() == SymbolKind::Predicate
                && entry.origin().anchor() == &SourceAnchor::Range(definition_range)
        })
        .ok_or_else(invalid)?;
    let declared = symbols
        .definitions()
        .by_symbol(predicate.symbol())
        .ok_or_else(invalid)?;
    if predicate.visibility() != mizar_resolve::env::Visibility::Public
        || declared.kind() != DefinitionKind::Predicate
        || declared.conflict().is_some()
        || !predicate.relations().is_empty()
    {
        return Err(invalid());
    }
    let mut checked = SequentContext {
        source,
        predicate: predicate.symbol().clone(),
        label,
        head,
        range: definition_range,
        root: 0,
        definiens: 0,
        membership: BuiltinId::language_core("in")?,
        parameters: vec![],
        bindings: vec![],
        terms: vec![],
        formulas: vec![],
    };
    let parameters = r.binders(
        &mut checked,
        segment,
        &K::QualifiedVariableSegment,
        "be",
        "set",
    )?;
    let [a, b] = parameters.as_slice() else {
        return Err(invalid());
    };
    if checked.bindings[*a].0 != r.identifier(left)?
        || checked.bindings[*b].0 != r.identifier(right)?
    {
        return Err(invalid());
    }
    checked.parameters = parameters.clone();
    let mut scope = parameters
        .iter()
        .map(|id| (checked.bindings[*id].0.clone(), *id))
        .collect::<BTreeMap<_, _>>();
    let quantified = r.only(r.only(body, &K::FormulaDefiniens)?, &K::FormulaExpression)?;
    let [for_kw, segment, st, premise, holds, conclusion] = r.parts(
        quantified,
        &K::QuantifiedFormula(SurfaceQuantifierKind::Universal),
    )?;
    r.tokens(&[(for_kw, "for"), (st, "st"), (holds, "holds")])?;
    let inner = r.binders(
        &mut checked,
        segment,
        &K::QuantifierVariableSegment,
        "being",
        "object",
    )?;
    let [x] = inner.as_slice() else {
        return Err(invalid());
    };
    if scope.insert(checked.bindings[*x].0.clone(), *x).is_some() {
        return Err(invalid());
    }
    let premise = r.atom(&mut checked, premise, &scope, head_text, true)?;
    let conclusion = r.atom(&mut checked, conclusion, &scope, head_text, true)?;
    for (formula, expected) in [(premise, [*x, *a]), (conclusion, [*x, *b])] {
        if checked.formulas[formula]
            .3
            .iter()
            .map(|id| checked.terms[*id].1)
            .collect::<Vec<_>>()
            != expected
        {
            return Err(invalid());
        }
    }
    let implication = checked.formula(
        FormulaKind::Implication,
        r.range(quantified)?,
        vec![premise, conclusion],
        vec![],
    );
    let definiens = r.quantify(&mut checked, &inner, implication, r.range(quantified)?);
    checked.definiens = definiens;
    let left_term = checked.term(r.range(left)?, *a);
    let right_term = checked.term(r.range(right)?, *b);
    let application = checked.formula(
        FormulaKind::PredicateApplication,
        r.range(pattern)?,
        vec![],
        vec![left_term, right_term],
    );
    let equivalence = checked.formula(
        FormulaKind::Biconditional,
        r.range(definition)?,
        vec![application, definiens],
        vec![],
    );
    checked.root = r.quantify(&mut checked, &parameters, equivalence, r.range(definition)?);
    Ok(checked)
}

fn check_theorem<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &SymbolEnv,
    theorem: Id,
    mut checked: SequentContext<'a>,
) -> Result<SourceSequentCheck<'a>, String> {
    let r = Reader(source);
    let theorem_range = r.range(theorem)?;
    let count = if source.module() == checked.source.module() {
        2
    } else {
        1
    };
    if symbols.symbols().iter().count() != count || symbols.definitions().iter().count() != count {
        return Err(invalid());
    }
    let theorem_symbol = symbols
        .symbols()
        .iter()
        .find(|entry| {
            entry.kind() == SymbolKind::Theorem
                && entry.origin().anchor() == &SourceAnchor::Range(theorem_range)
        })
        .ok_or_else(invalid)?;
    let theorem_children = r.children(theorem, &K::TheoremItem)?;
    let (theorem_kw, theorem_label, colon, formula, justification, semi) =
        match theorem_children.as_slice() {
            [kw, label, colon, formula, justification, semi] => {
                (*kw, *label, *colon, *formula, Some(*justification), *semi)
            }
            [kw, label, colon, formula, semi] => (*kw, *label, *colon, *formula, None, *semi),
            _ => return Err(invalid()),
        };
    r.tokens(&[(theorem_kw, "theorem"), (colon, ":"), (semi, ";")])?;
    r.identifier(theorem_label)?;
    let quantified = r.only(formula, &K::FormulaExpression)?;
    let [for_kw, segment, st, premise, holds, conclusion] = r.parts(
        quantified,
        &K::QuantifiedFormula(SurfaceQuantifierKind::Universal),
    )?;
    r.tokens(&[(for_kw, "for"), (st, "st"), (holds, "holds")])?;
    let binders = r.binders(
        &mut checked,
        segment,
        &K::QuantifierVariableSegment,
        "being",
        "set",
    )?;
    if binders.len() != 3 {
        return Err(invalid());
    }
    let scope = binders
        .iter()
        .map(|id| (checked.bindings[*id].0.clone(), *id))
        .collect();
    let original = Reader(checked.source);
    let head_text = original.text(checked.head)?;
    let premise = r.condition(&mut checked, premise, &scope, head_text)?;
    let conclusion = r.atom(&mut checked, conclusion, &scope, head_text, false)?;
    let implication = checked.formula(
        FormulaKind::Implication,
        r.range(quantified)?,
        vec![premise, conclusion],
        vec![],
    );
    let goal = r.quantify(&mut checked, &binders, implication, r.range(quantified)?);
    let citation = if let Some(justification) = justification {
        let [by, list] = r.parts(justification, &K::JustificationClause)?;
        r.tokens(&[(by, "by")])?;
        let reference = r.only(r.only(list, &K::ReferenceList)?, &K::Reference)?;
        if r.identifier(reference)? != original.identifier(checked.label)? {
            return Err(invalid());
        }
        Some(r.range(reference)?)
    } else {
        None
    };
    Ok(SourceSequentCheck {
        source,
        context: checked,
        theorem: theorem_symbol.symbol().clone(),
        theorem_range,
        goal,
        citation,
    })
}

/// Scoped first-order terms and formulas of the local definition sequence.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum DefinitionExpr {
    Var(usize),
    It,
    EmptySet,
    Enumeration(BTreeSet<Self>),
    App(usize, Vec<Self>),
    /// Earlier Structure slot, ordered indices and declaration-ordered fields.
    Constructor(usize, Vec<Self>, Vec<Self>),
    /// Structure slot, ordered indices, member position and receiver.
    Select(usize, Vec<Self>, usize, Box<Self>),
    True,
    Eq(Box<Self>, Box<Self>),
    Member(Box<Self>, Box<Self>),
    Not(Box<Self>),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
    Implies(Box<Self>, Box<Self>),
    Iff(Box<Self>, Box<Self>),
    All(usize, Box<Self>),
    Exists(usize, Box<Self>),
}

/// Checked roles with distinct native proof obligations. No resolver
/// candidate, export or registration metadata crosses the Kernel boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefinitionRole {
    Predicate,
    Functor,
    Attribute,
    Mode,
    Redefinition,
    Registration,
    Theorem,
    /// Local program-point goal. Never a declaration or a citation target.
    Assertion,
    Structure,
}

/// Scoped instructions for replay against the original, unsimplified goal.
/// Assumptions and proved claims occupy successive local slots.
#[derive(Debug)]
#[non_exhaustive]
pub enum DefinitionStep {
    Let,
    Assume,
    Take(DefinitionExpr),
    Claim(DefinitionExpr, Vec<Self>),
    Thus {
        citations: Vec<usize>,
        facts: Vec<usize>,
    },
}

/// One declaration, registration or theorem in source order.
#[derive(Debug)]
pub struct DefinitionItem {
    pub symbol: SymbolId,
    pub kind: DefinitionRole,
    pub parameters: Vec<DefinitionExpr>,
    pub assumption: DefinitionExpr,
    pub result_guard: DefinitionExpr,
    pub cases: Vec<(DefinitionExpr, DefinitionExpr)>,
    pub equals: bool,
    pub original: Option<DefinitionExpr>,
    pub citations: Vec<usize>,
    pub properties: Vec<String>,
    /// Explicit existence and uniqueness steps, in that order, on this owner only.
    pub correctness: [Option<Vec<DefinitionStep>>; 2],
}

impl DefinitionItem {
    // Match the source proof skeleton. Kernel independently reconstructs
    // the obligations from the original declaration before replay.
    fn candidate(&self, slot: usize) -> Result<DefinitionExpr, String> {
        use DefinitionExpr::*;
        fn bind(e: &mut DefinitionExpr, slot: usize) {
            let visit = |e: &mut DefinitionExpr| bind(e, slot);
            match e {
                It => *e = Var(slot),
                Var(_) | True | EmptySet => {}
                Enumeration(xs) => {
                    *xs = std::mem::take(xs)
                        .into_iter()
                        .map(|mut x| {
                            visit(&mut x);
                            x
                        })
                        .collect();
                }
                App(_, xs) => xs.iter_mut().for_each(visit),
                Constructor(_, xs, ys) => xs.iter_mut().chain(ys).for_each(visit),
                Select(_, xs, _, base) => {
                    xs.iter_mut().for_each(visit);
                    visit(base);
                }
                Eq(a, b) | Member(a, b) | And(a, b) | Or(a, b) | Implies(a, b) | Iff(a, b) => {
                    visit(a);
                    visit(b);
                }
                Not(a) | All(_, a) | Exists(_, a) => visit(a),
            }
        }
        let mut p = self
            .cases
            .iter()
            .map(|(guard, body)| {
                if *guard == True {
                    body.clone()
                } else {
                    Implies(guard.clone().into(), body.clone().into())
                }
            })
            .reduce(|a, b| And(a.into(), b.into()))
            .ok_or_else(invalid)?;
        if self.result_guard != True {
            p = And(self.result_guard.clone().into(), p.into());
        }
        bind(&mut p, slot);
        Ok(p)
    }
}

type AssertionCitation<'a> = (ReferenceSite, &'a SymbolEntry, usize);

/// Opaque edition-bound candidate. No fact is active before Kernel checking.
#[derive(Debug)]
pub struct DefinitionSequence<'a> {
    assertion: Option<(Vec<AssertionCitation<'a>>, DefinitionExpr)>,
    imported_registrations: BTreeMap<ModuleId, BTreeSet<SymbolId>>,
    source: &'a SurfaceResolvedArena,
    items: Vec<DefinitionItem>,
    proofs: BTreeMap<usize, Vec<DefinitionStep>>,
    structures: BTreeMap<SymbolId, SourceStructureSemanticsOutput>,
    views: Vec<SetView>,
    cluster_subjects: BTreeMap<usize, E>,
}

#[derive(Debug)]
struct SetView {
    module: ModuleId,
    prefix: usize,
    range: SourceRange,
    subject: E,
    baseline: E,
    target: E,
    non_sets: BTreeSet<usize>,
}

impl SetView {
    // Mutate only a candidate substitution. A failed match discards it.
    fn matches(&self, pattern: &E, actual: &E, slots: &mut [Option<E>]) -> bool {
        match (pattern, actual) {
            (E::Var(i), _) => {
                if matches!(actual, E::Var(v) if self.non_sets.contains(v)) {
                    return false;
                }
                slots[*i].get_or_insert_with(|| actual.clone()) == actual
            }
            (E::App(i, args), E::App(j, terms)) => {
                i == j
                    && args.len() == terms.len()
                    && args
                        .iter()
                        .zip(terms)
                        .all(|(p, t)| self.matches(p, t, slots))
            }
            _ => false,
        }
    }
}

impl DefinitionSequence<'_> {
    /// First slot and additional site obligation for inspection. Proof requires
    /// the complete, nonempty list from `assertion_citations`.
    pub fn assertion(&self) -> Option<(usize, &DefinitionExpr)> {
        self.assertion
            .as_ref()
            .map(|(uses, goal)| (uses[0].2, goal))
    }

    /// Source occurrences in order, their original declarations and replay slots.
    pub fn assertion_citations(&self) -> &[AssertionCitation<'_>] {
        self.assertion.as_ref().map_or(&[], |(uses, _)| uses)
    }

    pub const fn source(&self) -> &SurfaceResolvedArena {
        self.source
    }
    pub fn items(&self) -> &[DefinitionItem] {
        &self.items
    }

    /// Explicit theorem block at a declaration slot. The slot immediately
    /// after the prefix holds the selected checkpoint's local steps, if any.
    pub fn proof(&self, index: usize) -> Option<&[DefinitionStep]> {
        self.proofs.get(&index).map(Vec::as_slice)
    }

    /// Scope only. Callers still require the checked prefix and exact evidence.
    pub fn imports_registration(&self, module: &ModuleId, symbol: &SymbolId) -> bool {
        self.imported_registrations
            .get(module)
            .is_some_and(|visible| visible.contains(symbol))
    }

    /// Check pending same-value views against the registrations of this sequence.
    /// Only Proof can admit the sequence. No facts escape this check.
    pub fn check_registration_views(
        &self,
        database: &crate::registration_resolution::RegistrationDatabase,
    ) -> Result<(), String> {
        use crate::cluster_trace::{
            ClusterClosureStatus, ClusterFactFingerprint, ClusterFactInput, ClusterReplayStatus,
            ClusterRuleDraft, ClusterRuleInput, ClusterRuleKind, ClusterTraceBuilder,
            ClusterTraversalConfig,
        };

        let active = database
            .activated()
            .iter()
            .filter_map(|a| Some((a.source().symbol()?, a)))
            .collect::<BTreeMap<_, _>>();
        for view in &self.views {
            // Keep structural keys until the trace boundary. A Mode key records
            // the exact declared guard and can never be a rule conclusion.
            let episode = format!("{:?}:set:{:?}", view.range, view.subject);
            let actuals = match &view.subject {
                E::App(_, args) => Some(args.as_slice()),
                _ => None,
            };
            let keys = |mut guard: &E, pattern: &E, args: Option<&[E]>| {
                let mut facts = vec![];
                loop {
                    let (p, rest) = match guard {
                        E::True => break,
                        E::And(a, b) => (b.as_ref(), Some(a.as_ref())),
                        p => (p, None),
                    };
                    let (negative, atom) = match p {
                        E::Not(atom) => (true, atom.as_ref()),
                        _ => (false, p),
                    };
                    let E::App(i, terms) = atom else {
                        return Err(invalid());
                    };
                    let (subject, prefix) = terms.split_last().ok_or_else(invalid)?;
                    let attr = &self.items[*i];
                    if subject != pattern
                        || !matches!(attr.kind, S::Attribute | S::Mode)
                        || attr.assumption != E::True
                        || attr.parameters.iter().any(|g| *g != E::True)
                    {
                        return Err(invalid());
                    }
                    let mut loci = Vec::new();
                    for term in prefix {
                        let E::Var(v) = term else {
                            return Err(invalid());
                        };
                        loci.push(match args {
                            Some(args) => args.get(*v).ok_or_else(invalid)?.clone(),
                            None => term.clone(),
                        });
                    }
                    facts.push((negative, *i, loci));
                    let Some(next) = rest else { break };
                    guard = next;
                }
                Ok(facts)
            };
            let base = if actuals.is_some() {
                &E::It
            } else {
                &view.subject
            };
            let fingerprint = |(negative, i, loci): &(bool, usize, Vec<E>)| {
                ClusterFactFingerprint::new(format!("{episode}:{negative}:{i}:{loci:?}"))
            };
            let mut known = keys(&view.baseline, base, actuals)?
                .into_iter()
                .collect::<BTreeSet<_>>();
            let seeds = known
                .iter()
                .map(&fingerprint)
                .map(|fact| {
                    ClusterFactInput::new(
                        fact.clone(),
                        episode.clone(),
                        fact.as_str(),
                        episode.clone(),
                        view.range,
                    )
                })
                .collect::<Vec<_>>();
            // Bound both the live substitutions per join and the total matching
            // work across rounds. Saturation of either limit cannot certify a view.
            let limits = ClusterTraversalConfig::default();
            let mut budget = limits.max_generated_facts * limits.max_cluster_depth;
            loop {
                let mut rules = Vec::new();
                let mut instances = BTreeMap::new();
                let mut outputs = BTreeSet::new();
                let mut dependent = false;
                // Only source clusters with coherence have subjects. An existential
                // registration or an ordinary theorem can never supply a rule.
                for (&index, pattern) in self.cluster_subjects.range(..view.prefix) {
                    let item = &self.items[index];
                    let Some(active) = active.get(&item.symbol) else {
                        continue;
                    };
                    if item.symbol.module() != &view.module
                        && (!self.imports_registration(&view.module, &item.symbol)
                            || active.source().visibility()
                                != mizar_resolve::env::Visibility::Public)
                    {
                        continue;
                    }
                    if active.pattern().as_str() != format!("{item:?}") {
                        return Err("checker.registration.replay".into());
                    }
                    let mut slots = vec![None; item.parameters.len()];
                    let (kind, law) = match (pattern, &item.cases[0].1) {
                        (E::Var(i), E::All(j, law)) if i == j => {
                            (ClusterRuleKind::Conditional, law.as_ref())
                        }
                        (E::App(..), law) if view.matches(pattern, &view.subject, &mut slots) => {
                            (ClusterRuleKind::Functorial, law)
                        }
                        _ => continue,
                    };
                    let E::Implies(guard, result) = law else {
                        return Err(invalid());
                    };
                    let SourceAnchor::Range(range) = active.source().origin().anchor() else {
                        return Err(invalid());
                    };
                    // Only an existing premise may supply a remaining locus. Join
                    // shared slots by structural identity, never by logical equality.
                    let mut bindings = vec![slots];
                    for (sign, head, args) in keys(guard, pattern, None)? {
                        // The trace builder checks every grounded premise, even
                        // when it supplies no new binding.
                        if bindings.iter().all(|b| b.iter().all(Option::is_some)) {
                            break;
                        }
                        if args.is_empty() {
                            continue;
                        }
                        dependent = true;
                        let mut next = Vec::new();
                        for (negative, i, actuals) in &known {
                            if (*negative, *i) != (sign, head) || args.len() != actuals.len() {
                                continue;
                            }
                            for binding in &bindings {
                                budget = budget
                                    .checked_sub(1)
                                    .ok_or("checker.registration.incomplete")?;
                                let mut candidate = binding.clone();
                                if args
                                    .iter()
                                    .zip(actuals)
                                    .all(|(p, t)| view.matches(p, t, &mut candidate))
                                {
                                    if next.len() == limits.max_generated_facts {
                                        return Err("checker.registration.incomplete".into());
                                    }
                                    next.push(candidate);
                                }
                            }
                        }
                        bindings = next;
                    }
                    for binding in bindings {
                        let Some(args) = binding.into_iter().collect::<Option<Vec<_>>>() else {
                            continue;
                        };
                        let mut premises = keys(guard, pattern, Some(&args))?
                            .iter()
                            .map(&fingerprint)
                            .collect::<Vec<_>>();
                        premises.sort();
                        premises.dedup();
                        for key in keys(result, pattern, Some(&args))? {
                            let fact = fingerprint(&key);
                            outputs.insert(key);
                            // Freeze the first complete ordered substitution for this support.
                            instances
                                .entry((active.id(), fact.clone(), premises.clone()))
                                .or_insert((index, args.clone(), rules.len()));
                            rules.push(
                                ClusterRuleInput::new(ClusterRuleDraft {
                                    registration: active.id(),
                                    kind,
                                    trigger: active.trigger().clone(),
                                    source_type: episode.clone().into(),
                                    generated_attribute: fact.as_str().into(),
                                    generated_type: episode.clone().into(),
                                    generated_fact: fact,
                                    rule_fingerprint: active.pattern().as_str().into(),
                                    source_range: *range,
                                })
                                .with_antecedents(premises.iter().cloned()),
                            );
                        }
                    }
                }
                let closure = ClusterTraceBuilder::default().close(
                    database,
                    view.range.source_id,
                    view.module.clone(),
                    seeds.clone(),
                    rules.iter().cloned(),
                );
                if closure.status() != ClusterClosureStatus::Complete
                    || !closure.diagnostics().is_empty()
                {
                    return Err("checker.registration.incomplete".into());
                }
                for step in closure.trace().steps() {
                    let crate::cluster_trace::ResolutionTraceStep::Cluster(step) = step else {
                        return Err("checker.registration.replay".into());
                    };
                    let (index, args, rule) = instances
                        .get(&(
                            step.applied_cluster(),
                            step.generated_fact().clone(),
                            step.antecedents().to_vec(),
                        ))
                        .ok_or("checker.registration.replay")?;
                    step.check_instance(&rules[*rule])?;
                    let pattern = &self.cluster_subjects[index];
                    let mut slots = args.iter().cloned().map(Some).collect::<Vec<_>>();
                    let law = match (pattern, &self.items[*index].cases[0].1) {
                        (E::Var(i), E::All(j, law)) if i == j => law.as_ref(),
                        (E::App(..), law) if view.matches(pattern, &view.subject, &mut slots) => {
                            law
                        }
                        _ => return Err("checker.registration.replay".into()),
                    };
                    let E::Implies(guard, result) = law else {
                        return Err(invalid());
                    };
                    let expected = keys(guard, pattern, Some(args))?
                        .iter()
                        .map(&fingerprint)
                        .collect::<BTreeSet<_>>();
                    if !expected.iter().eq(step.antecedents())
                        || !keys(result, pattern, Some(args))?
                            .iter()
                            .map(&fingerprint)
                            .any(|fact| &fact == step.generated_fact())
                    {
                        return Err("checker.registration.replay".into());
                    }
                }
                let replay = closure.trace().replay(database, seeds.clone());
                if replay.status() != ClusterReplayStatus::Valid
                    || replay.replayed_facts() != closure.closure_facts()
                {
                    return Err("checker.registration.replay".into());
                }
                // New dependent instances may use only replayed facts. Rebuild
                // from the original seeds so depths and first support are preserved.
                if dependent {
                    let before = known.len();
                    known.extend(
                        outputs
                            .into_iter()
                            .filter(|key| replay.replayed_facts().contains(&fingerprint(key))),
                    );
                    if known.len() != before {
                        continue;
                    }
                }
                if !keys(&view.target, &view.subject, None)?
                    .iter()
                    .all(|key| replay.replayed_facts().contains(&fingerprint(key)))
                {
                    return Err("checker.registration.unsupported_view".into());
                }
                break;
            }
        }
        Ok(())
    }

    /// Local declaration last, after its transitive field dependencies.
    pub fn structure(&self, symbol: &SymbolId) -> Option<&SourceStructureSemanticsOutput> {
        self.structures.get(symbol)
    }
}

use DefinitionExpr as E;
use DefinitionRole as S;

impl SourceStructureSemanticsOutput {
    /// Instantiate a stored field at the supplied tuple or a guarded receiver.
    /// A set field has no Structure instance. No guard is discharged here.
    pub fn local_field_instance(
        &self,
        items: &[DefinitionItem],
        indices: &[E],
        field: usize,
        receiver: &E,
    ) -> Result<Option<(usize, Vec<E>)>, String> {
        use crate::{
            source_structure_semantics::SourceStructureType as T,
            type_checker::NormalizedTypeArgument as A,
        };
        let owner = self.structures().last().ok_or_else(invalid)?;
        let ty = owner.members().get(field).ok_or_else(invalid)?.ty();
        if ty == &T::Set {
            return Ok(None);
        }
        let T::Normalized {
            symbol: Some(target),
            application,
        } = ty
        else {
            return Err(invalid());
        };
        let slot = |symbol| {
            items
                .iter()
                .position(|item| &item.symbol == symbol)
                .ok_or_else(invalid)
        };
        let index = slot(owner.symbol())?;
        let target = slot(target)?;
        let row = self
            .normalized_types()
            .get(*application)
            .ok_or_else(invalid)?;
        let mut actuals = Vec::new();
        for arg in &row.args {
            actuals.push(match arg {
                A::Value { .. } => {
                    let i = owner
                        .normalized_formals()
                        .iter()
                        .position(|(_, _, a)| a == arg)
                        .ok_or_else(invalid)?;
                    indices.get(i).ok_or_else(invalid)?.clone()
                }
                A::Field {
                    owner: id,
                    selector,
                    ..
                } if id == owner.symbol() => {
                    let i = owner.members()[..field]
                        .iter()
                        .position(|m| m.symbol() == selector)
                        .ok_or_else(invalid)?;
                    match receiver {
                        E::Constructor(_, _, values) => values.get(i).ok_or_else(invalid)?.clone(),
                        _ => E::Select(index, indices.to_vec(), i, receiver.clone().into()),
                    }
                }
                _ => return Err(invalid()),
            });
        }
        Ok(Some((target, actuals)))
    }
}

// Object and set have distinct static types even when both guards hold.
#[derive(Clone, PartialEq, Eq)]
enum Radix {
    Object,
    Set,
    Structure(usize, Vec<E>),
}

// Compare the complete uniqueness antecedent after structural equality failed.
// The two candidate copies can share IDs, but each binder owns just its body.
fn uniqueness_alpha(
    left: &E,
    right: &E,
    quantified: &BTreeMap<usize, (Radix, bool)>,
    pairs: &mut Vec<(usize, usize)>,
) -> bool {
    use DefinitionExpr::*;
    let mut same = |a: &E, b: &E| uniqueness_alpha(a, b, quantified, pairs);
    match (left, right) {
        (Var(x), Var(y)) => {
            let a = pairs.iter().rposition(|(v, _)| v == x);
            let b = pairs.iter().rposition(|(_, v)| v == y);
            a == b && (a.is_some() || x == y)
        }
        (All(x, a), All(y, b)) | (Exists(x, a), Exists(y, b)) => {
            if !matches!(quantified.get(x), Some((Radix::Set, true)))
                || !matches!(quantified.get(y), Some((Radix::Set, true)))
                || pairs.iter().any(|(u, v)| u == x || v == y)
            {
                return false;
            }
            pairs.push((*x, *y));
            let matched = uniqueness_alpha(a, b, quantified, pairs);
            pairs.pop();
            matched
        }
        (And(a, b), And(c, d))
        | (Or(a, b), Or(c, d))
        | (Implies(a, b), Implies(c, d))
        | (Eq(a, b), Eq(c, d)) => same(a, c) && same(b, d),
        (Not(a), Not(b)) => same(a, b),
        (App(i, a), App(j, b)) => {
            i == j && a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same(x, y))
        }
        _ => false,
    }
}

// Slots are local to one original declaration. Both directions travel with
// the root when import replay masks and restores its visible names.
struct PredicateOrder {
    owner: SymbolId,
    source: mizar_session::SourceId,
    written_to_declared: Vec<usize>,
    declared_to_written: Vec<usize>,
}

#[derive(Default)]
struct Root {
    infix: bool,
    label: String,
    head: String,
    domains: Vec<Radix>,
    order: Option<Box<PredicateOrder>>,
}

struct Definitions<'a, 'loc> {
    imports: Option<&'a mizar_resolve::imports::PublishedImportView>,
    aliases: BTreeMap<SymbolId, BTreeSet<String>>,
    r: Reader<'a>,
    items: Vec<DefinitionItem>,
    proofs: BTreeMap<usize, Vec<DefinitionStep>>,
    roots: Vec<Root>,
    pending: Option<(S, String)>,
    scope: Vec<(String, usize, Radix, E)>,
    // Logical True erases the distinction between set and object.
    quantified: BTreeMap<usize, (Radix, bool)>,
    views: Vec<SetView>,
    cluster_subjects: BTreeMap<usize, E>,
    structures: BTreeMap<SymbolId, SourceStructureSemanticsOutput>,
    result: bool,
    // Only interface comparison retains static binders after their scopes close.
    header: Option<Vec<String>>,
    location: Option<&'loc mut ReplayLocation<'a>>,
    comparison: Option<&'a mizar_resolve::imports::ModuleResolver>,
    compare_structure_formals: bool,
}

fn declaration_at(symbols: &SymbolEnv, range: SourceRange) -> Result<&SymbolEntry, String> {
    symbols
        .symbols()
        .iter()
        .find(|entry| entry.origin().anchor() == &SourceAnchor::Range(range))
        .ok_or_else(invalid)
}

impl Reader<'_> {
    fn nodes(&self, id: Id) -> Result<&[Id], String> {
        Ok(self.0.arena().node(id).ok_or_else(invalid)?.children())
    }

    fn local_name(&self, id: Id) -> Result<&str, String> {
        self.text(self.only(self.only(id, &K::QualifiedSymbol)?, &K::PathSegment)?)
    }

    fn symbol_name(&self, id: Id) -> Result<(&str, Option<&str>), String> {
        if let [path, dot, head] = self.nodes(id)?
            && self.kind(id)? == &K::QualifiedSymbol
        {
            self.tokens(&[(*dot, ".")])?;
            return Ok((
                self.text(self.only(*head, &K::PathSegment)?)?,
                Some(self.identifier(self.only(*path, &K::PathSegment)?)?),
            ));
        }
        Ok((self.local_name(id)?, None))
    }

    fn separated(&self, ids: &[Id]) -> Result<Vec<Id>, String> {
        if ids.len() % 2 != 1 {
            return Err(invalid());
        }
        for comma in ids.iter().skip(1).step_by(2) {
            self.tokens(&[(*comma, ",")])?;
        }
        Ok(ids.iter().step_by(2).copied().collect())
    }

    fn predicate_list(&self, ids: &[Id]) -> Result<Vec<Id>, String> {
        let terms = match ids {
            [open, terms @ .., close] if matches!(self.kind(*open)?, K::Token(_)) => {
                self.tokens(&[(*open, "("), (*close, ")")])?;
                terms
            }
            _ => ids,
        };
        let mut args = self.separated(terms)?;
        for arg in &mut args {
            // In P(t) and P (t), u the parentheses belong to the term.
            if self.kind(*arg)? == &K::TermExpression {
                let node = self.only(*arg, &K::TermExpression)?;
                if self.kind(node)? == &K::ParenthesizedTerm {
                    let [open, term, close] = self.parts(node, &K::ParenthesizedTerm)?;
                    self.tokens(&[(open, "("), (close, ")")])?;
                    *arg = term;
                }
            }
        }
        Ok(args)
    }

    fn checkpoint(
        &self,
        id: Id,
        slot: &impl Fn(Id, S) -> Result<usize, String>,
        variable: &mut impl FnMut(Id, Id, Option<Id>) -> Result<E, String>,
    ) -> Result<E, String> {
        let mut read = |child| self.checkpoint(child, slot, variable);
        match (self.kind(id)?, self.nodes(id)?) {
            (K::FormulaExpression | K::TermExpression, [child])
            | (K::ParenthesizedFormula | K::ParenthesizedTerm, [_, child, _]) => read(*child),
            (K::BinaryFormula(op), [a, _, b]) if !op.repeated => {
                let make = match op.connective {
                    SurfaceFormulaConnective::And => E::And,
                    SurfaceFormulaConnective::Or => E::Or,
                    SurfaceFormulaConnective::Implies => E::Implies,
                    SurfaceFormulaConnective::Iff => E::Iff,
                };
                Ok(make(read(*a)?.into(), read(*b)?.into()))
            }
            (K::QuantifiedFormula(q), [_, parts @ ..]) => {
                let all = *q == SurfaceQuantifierKind::Universal;
                let last = parts
                    .iter()
                    .rposition(|&id| self.kind(id) == Ok(&K::QuantifierVariableSegment))
                    .ok_or_else(invalid)?;
                let (segments, tail) = parts.split_at(last + 1);
                let mut body = match tail {
                    [op, body] if self.text(*op)? == if all { "holds" } else { "st" } => {
                        read(*body)?
                    }
                    [st, guard, holds, body] if all => {
                        self.tokens(&[(*st, "st"), (*holds, "holds")])?;
                        E::Implies(read(*guard)?.into(), read(*body)?.into())
                    }
                    _ => return Err(invalid()),
                };
                // The resolver checks use sites, but an unused binder can also collide.
                let mut seen = BTreeSet::new();
                for segment in self.separated(segments)?.into_iter().rev() {
                    let parts = self.children(segment, &K::QuantifierVariableSegment)?;
                    let [names @ .., be, ty] = parts.as_slice() else {
                        return Err(invalid());
                    };
                    let set = self.only(self.only(*ty, &K::TypeExpression)?, &K::TypeHead)?;
                    self.tokens(&[(*be, "being"), (set, "set")])?;
                    for name in self.separated(names)?.into_iter().rev() {
                        if !seen.insert(self.identifier(name)?) {
                            return Err(invalid());
                        }
                        let E::Var(v) = variable(*ty, name, None)? else {
                            return Err(invalid());
                        };
                        body = if all {
                            E::All(v, body.into())
                        } else {
                            E::Exists(v, body.into())
                        };
                    }
                }
                Ok(body)
            }
            (K::PredicateApplication, [segment]) => {
                let [head, args @ ..] = self.nodes(*segment)? else {
                    return Err(invalid());
                };
                if self.kind(*head)? != &K::PredicateHead {
                    return Err(invalid());
                }
                Ok(E::App(
                    slot(*segment, S::Predicate)?,
                    self.predicate_list(args)?
                        .into_iter()
                        .map(read)
                        .collect::<Result<_, _>>()?,
                ))
            }
            (K::BuiltinPredicateApplication, [a, op, b]) => {
                let (a, b) = (read(*a)?.into(), read(*b)?.into());
                match self.text(*op)? {
                    "=" => Ok(E::Eq(a, b)),
                    "<>" => Ok(E::Not(E::Eq(a, b).into())),
                    "in" => Ok(E::Member(a, b)),
                    _ => Err(invalid()),
                }
            }
            (K::TermReference, [name]) if self.identifier(*name).is_ok() => {
                variable(id, *name, None)
            }
            (K::SelectorAccess, [base, dot, field]) => {
                self.tokens(&[(*dot, ".")])?;
                variable(*base, self.only(*base, &K::TermReference)?, Some(*field))
            }
            (K::TermReference, [_]) => Ok(E::App(slot(id, S::Functor)?, vec![])),
            (K::ApplicationTerm, [_, open, args @ .., close]) => {
                self.tokens(&[(*open, "("), (*close, ")")])?;
                Ok(E::App(
                    slot(id, S::Functor)?,
                    self.separated(args)?
                        .into_iter()
                        .map(read)
                        .collect::<Result<_, _>>()?,
                ))
            }
            _ => Err(invalid()),
        }
    }

    fn prefix(&self, id: Id) -> Result<Vec<Id>, String> {
        let parts = self.children(id, &K::ParameterPrefix)?;
        match parts.as_slice() {
            [x, dash] if self.text(*dash)? == "-" => Ok(vec![*x]),
            [open, xs @ .., close, dash] => {
                self.tokens(&[(*open, "("), (*close, ")"), (*dash, "-")])?;
                self.separated(xs)
            }
            _ => Err(invalid()),
        }
    }
}

impl<'a> Definitions<'a, '_> {
    fn new(source: &'a SurfaceResolvedArena) -> Self {
        Self {
            r: Reader(source),
            items: vec![],
            proofs: BTreeMap::new(),
            roots: vec![],
            pending: None,
            scope: vec![],
            quantified: BTreeMap::new(),
            views: vec![],
            cluster_subjects: BTreeMap::new(),
            imports: None,
            aliases: BTreeMap::new(),
            structures: BTreeMap::new(),
            result: false,
            header: None,
            location: None,
            comparison: None,
            compare_structure_formals: false,
        }
    }

    // Only committed syntax and terminal refusals, never lookup probes.
    fn site(&mut self, stage: &'static str, id: Id) {
        if let Some(location) = &mut self.location {
            location.stage = stage;
            location.range = self.r.range(id).ok();
        }
    }

    fn binding(&self, name: &str) -> Option<(E, Radix)> {
        self.scope
            .iter()
            .rev()
            .find(|(n, _, _, _)| n == name)
            .map(|(_, v, ty, _)| (E::Var(*v), ty.clone()))
    }

    fn bound(&self, id: Id) -> Result<(E, Radix), String> {
        self.binding(self.r.identifier(id)?)
            .ok_or_else(|| "checker.definition.unknown".into())
    }

    fn root(
        &self,
        kind: S,
        name: &str,
        arity: Option<usize>,
        qualifier: Option<&str>,
    ) -> Result<Option<usize>, String> {
        let mut matches = self.roots.iter().enumerate().filter(|(i, r)| {
            r.head == name
                && self.items[*i].kind == kind
                && arity.is_none_or(|n| r.domains.len() == n)
                && qualifier.is_none_or(|q| {
                    self.aliases
                        .get(&self.items[*i].symbol)
                        .is_some_and(|aliases| aliases.contains(q))
                })
        });
        let index = matches.next().map(|(i, _)| i);
        if matches.next().is_some() {
            return Err("checker.definition.ambiguous".into());
        }
        Ok(index)
    }

    fn application(
        &self,
        kind: S,
        (name, qualifier): (&str, Option<&str>),
        args: Vec<(E, Radix)>,
    ) -> Result<E, String> {
        if qualifier.is_some_and(|q| self.binding(q).is_some()) {
            return Err("checker.definition.hidden_qualifier".into());
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|(k, n)| *k == kind && n == name)
        {
            return Err("checker.definition.circular".into());
        }
        let index = self
            .root(kind, name, Some(args.len()), qualifier)?
            .ok_or("checker.definition.unknown")?;
        let root = &self.roots[index];
        let args = if kind == S::Predicate
            && let Some(graph) = self.comparison
        {
            let owner = &self.items[index].symbol;
            let source = graph.source(owner.module()).ok_or_else(invalid)?.0;
            let order = root.order.as_ref().ok_or("checker.definition.loci")?;
            if &order.owner != owner
                || order.source != source.source_id()
                || order.declared_to_written.len() != args.len()
                || order.written_to_declared.len() != args.len()
            {
                return Err("checker.definition.loci".into());
            }
            // Move each typed operand once. Equal terms at different written
            // positions are independent occurrences.
            let mut written: Vec<_> = args.into_iter().map(Some).collect();
            let mut declared = Vec::with_capacity(written.len());
            for (d, &w) in order.declared_to_written.iter().enumerate() {
                if order.written_to_declared.get(w) != Some(&d) {
                    return Err("checker.definition.loci".into());
                }
                declared.push(written[w].take().ok_or("checker.definition.loci")?);
            }
            declared
        } else {
            args
        };
        for ((_, actual), required) in args.iter().zip(&root.domains) {
            let matches = match (required, actual) {
                (Radix::Object, _) => true,
                (Radix::Structure(i, formals), Radix::Structure(j, indices)) => {
                    // Actuals are now in binding order. Specialize the earlier set parameters
                    // before comparing instances, even when their guards simplify.
                    i == j && formals.len() == indices.len()
                        && formals.iter().zip(indices).all(|(formal, index)| {
                            matches!(formal, E::Var(v) if args.get(*v).is_some_and(|(arg, _)| arg == index))
                        })
                }
                _ => actual == required,
            };
            if !matches {
                return Err("checker.definition.operand_type".into());
            }
        }
        Ok(E::App(
            index,
            args.into_iter().map(|(arg, _)| arg).collect(),
        ))
    }

    // A Structure exposes all its set indices in brackets. Modes use `of`.
    fn type_arguments(
        &mut self,
        params: &[Id],
        structure: Option<usize>,
    ) -> Result<Vec<(E, Radix)>, String> {
        let r = Reader(self.r.0);
        let terms = match params {
            [] => vec![],
            [id] => {
                let parts = r.children(*id, &K::TypeArguments)?;
                let terms = match (structure, parts.as_slice()) {
                    (Some(_), [open, terms @ .., close]) => {
                        r.tokens(&[(*open, "["), (*close, "]")])?;
                        terms
                    }
                    (None, [of, terms @ ..]) => {
                        r.tokens(&[(*of, "of")])?;
                        terms
                    }
                    _ => return Err(invalid()),
                };
                r.separated(terms)?
            }
            _ => return Err(invalid()),
        };
        if let Some(i) = structure
            && terms.len() != self.items[i].parameters.len()
        {
            return Err(invalid());
        }
        terms
            .into_iter()
            .map(|term| {
                // A bare identifier in brackets can have a type-shaped parse.
                let arg = if structure.is_some() && r.kind(term)? == &K::TypeExpression {
                    let head = r.only(r.only(term, &K::TypeExpression)?, &K::TypeHead)?;
                    let name = r.local_name(head)?;
                    match self.binding(name) {
                        Some(binding) => binding,
                        None => self.functor((name, None), vec![])?,
                    }
                } else {
                    self.term(term)?
                };
                if structure.is_some() && arg.1 != Radix::Set {
                    return Err("checker.definition.operand_type".into());
                }
                Ok(arg)
            })
            .collect()
    }

    fn term(&mut self, id: Id) -> Result<(E, Radix), String> {
        let r = Reader(self.r.0);
        let node = if r.kind(id)? == &K::TermExpression {
            r.only(id, &K::TermExpression)?
        } else {
            id // The base of a qua expression has no TermExpression wrapper.
        };
        match r.kind(node)? {
            K::QuaExpression => {
                let [base, qua, ty] = r.parts(node, &K::QuaExpression)?;
                r.tokens(&[(qua, "qua")])?;
                let (subject, radix) = self.term(base)?;
                let (target, target_radix) = self.guard(ty, subject.clone())?;
                if radix != Radix::Set || target_radix != Radix::Set {
                    return Err("checker.definition.operand_type".into());
                }
                let baseline = match &subject {
                    E::Var(v) => self
                        .scope
                        .iter()
                        .find(|(_, i, _, _)| v == i)
                        .ok_or_else(invalid)?
                        .3
                        .clone(),
                    E::App(i, _) => self.items[*i].result_guard.clone(),
                    _ => return Err(invalid()),
                };
                // Same-value only. Static evidence never becomes a theorem premise.
                self.views.push(SetView {
                    module: r.0.module().clone(),
                    prefix: self.items.len(),
                    range: r.range(node)?,
                    subject: subject.clone(),
                    baseline,
                    target,
                    non_sets: self
                        .scope
                        .iter()
                        .filter_map(|(_, i, radix, _)| (*radix != Radix::Set).then_some(*i))
                        .collect(),
                });
                Ok((subject, Radix::Set))
            }
            K::ItTerm if self.result => Ok((E::It, Radix::Set)),
            K::SetEnumeration => {
                let [open, terms @ .., close] = r.nodes(node)? else {
                    return Err(invalid());
                };
                r.tokens(&[(*open, "{"), (*close, "}")])?;
                if terms.is_empty() {
                    return Ok((E::EmptySet, Radix::Set));
                }
                let mut elements = BTreeSet::new();
                for term in r.separated(terms)? {
                    elements.insert(self.term(term)?.0);
                }
                Ok((E::Enumeration(elements), Radix::Set))
            }
            K::StructureConstructor => {
                let [head, next, tail @ .., close] = r.nodes(node)? else {
                    return Err(invalid());
                };
                let (params, open, args) = if r.kind(*next)? == &K::TypeArguments {
                    let (open, args) = tail.split_first().ok_or_else(invalid)?;
                    (std::slice::from_ref(next), open, args)
                } else {
                    (&[][..], next, tail)
                };
                r.tokens(&[(*open, "("), (*close, ")")])?;
                let name = r.local_name(*head)?;
                if self.binding(name).is_some() {
                    return Err(invalid());
                }
                let owner = self
                    .root(S::Structure, name, None, None)?
                    .ok_or("checker.definition.unknown")?;
                let indices = self
                    .type_arguments(params, Some(owner))?
                    .into_iter()
                    .map(|(e, _)| e)
                    .collect::<Vec<_>>();
                let mut values = BTreeMap::new();
                for arg in r.separated(args)? {
                    let [field, colon, value] = r.parts(arg, &K::FieldArgument)?;
                    r.tokens(&[(colon, ":")])?;
                    let value = self.term(value)?;
                    if values.insert(r.identifier(field)?, value).is_some() {
                        return Err(invalid());
                    }
                }
                let layout = &self.structures[&self.items[owner].symbol];
                let structure = layout.structures().last().ok_or_else(invalid)?;
                let (fields, types): (Vec<_>, Vec<_>) = structure
                    .members()
                    .iter()
                    .map(|m| values.remove(m.spelling()).ok_or_else(invalid))
                    .collect::<Result<_, _>>()?;
                let tuple = E::Constructor(owner, indices.clone(), fields);
                for (field, actual) in types.into_iter().enumerate() {
                    let expected = layout
                        .local_field_instance(&self.items, &indices, field, &tuple)?
                        .map_or(Radix::Set, |(i, args)| Radix::Structure(i, args));
                    if actual != expected {
                        return Err("checker.definition.operand_type".into());
                    }
                }
                if !values.is_empty() {
                    return Err(invalid());
                }
                Ok((tuple, Radix::Structure(owner, indices)))
            }
            K::SelectorAccess => {
                let [base, dot, field] = r.parts(node, &K::SelectorAccess)?;
                r.tokens(&[(dot, ".")])?;
                let receiver =
                    if matches!(r.kind(base)?, K::StructureConstructor | K::SelectorAccess) {
                        self.term(base)?
                    } else {
                        self.bound(r.only(base, &K::TermReference)?)?
                    };
                let (receiver, Radix::Structure(owner, indices)) = receiver else {
                    // Chaining remains unsupported after a set-valued selection.
                    if r.kind(base)? == &K::SelectorAccess {
                        return Err(invalid());
                    }
                    return Err("checker.definition.operand_type".into());
                };
                let name = r.identifier(field)?;
                let layout = &self.structures[&self.items[owner].symbol];
                let member = layout
                    .structures()
                    .last()
                    .ok_or_else(invalid)?
                    .members()
                    .iter()
                    .position(|m| m.spelling() == name)
                    .ok_or("checker.definition.unknown")?;
                let ty = layout
                    .local_field_instance(&self.items, &indices, member, &receiver)?
                    .map_or(Radix::Set, |(i, args)| Radix::Structure(i, args));
                Ok((E::Select(owner, indices, member, receiver.into()), ty))
            }
            K::TermReference => {
                let name = r.only(node, &K::TermReference)?;
                let head = if matches!(r.kind(name)?, K::Token(_)) {
                    let name = r.text(name)?;
                    if let Some(binding) = self.binding(name) {
                        return Ok(binding);
                    }
                    (name, None)
                } else {
                    r.symbol_name(name)?
                };
                self.functor(head, vec![])
            }
            K::ApplicationTerm => {
                let [head, open, terms @ .., close] = r.nodes(node)? else {
                    return Err(invalid());
                };
                r.tokens(&[(*open, "("), (*close, ")")])?;
                let name = r.only(*head, &K::TermReference)?;
                let name = if matches!(r.kind(name)?, K::Token(_)) {
                    (r.text(name)?, None)
                } else {
                    r.symbol_name(name)?
                };
                let args = r
                    .separated(terms)?
                    .into_iter()
                    .map(|t| self.term(t))
                    .collect::<Result<_, _>>()?;
                self.functor(name, args)
            }
            _ => Err(invalid()),
        }
        .inspect_err(|_| self.site("term", node))
    }

    fn functor(
        &self,
        head: (&str, Option<&str>),
        args: Vec<(E, Radix)>,
    ) -> Result<(E, Radix), String> {
        let term = self.application(S::Functor, head, args)?;
        let E::App(i, _) = &term else {
            return Err(invalid());
        };
        let radix = match &self.items[*i].result_guard {
            E::App(owner, _) if self.items[*owner].kind == S::Structure => {
                Radix::Structure(*owner, vec![])
            }
            _ => Radix::Set,
        };
        Ok((term, radix))
    }

    fn attribute(&self, id: Id, subject: (E, Radix)) -> Result<E, String> {
        let parts = self.r.children(id, &K::AttributeRef)?;
        let negative = parts
            .first()
            .is_some_and(|id| self.r.text(*id) == Ok("non"));
        let (head, params) = match &parts[usize::from(negative)..] {
            [head] => (*head, vec![]),
            [prefix, head] => (*head, self.r.prefix(*prefix)?),
            _ => return Err(invalid()),
        };
        let mut args = params
            .into_iter()
            .map(|n| self.bound(n))
            .collect::<Result<Vec<_>, _>>()?;
        args.push(subject);
        let fact = self.application(S::Attribute, self.r.symbol_name(head)?, args)?;
        Ok(if negative { E::Not(fact.into()) } else { fact })
    }

    fn guard(&mut self, ty: Id, subject: E) -> Result<(E, Radix), String> {
        let r = Reader(self.r.0);
        let parts = r.children(ty, &K::TypeExpression)?;
        let (base, attributes) = match parts.as_slice() {
            [base] => (*base, vec![]),
            [chain, base] => (*base, r.children(*chain, &K::AttributeChain)?),
            _ => return Err(invalid()),
        };
        let parts = r.children(base, &K::TypeHead)?;
        let (head, params) = parts.split_first().ok_or_else(invalid)?;
        let (guard, radix) = if let K::Token(_) = r.kind(*head)? {
            let name = r.text(*head)?;
            if !matches!(name, "object" | "set") || !params.is_empty() {
                return Err(invalid());
            }
            r.tokens(&[(*head, name)])?;
            BuiltinId::language_core(name)?;
            (
                E::True,
                if name == "set" {
                    Radix::Set
                } else {
                    Radix::Object
                },
            )
        } else {
            let (name, qualifier) = r.symbol_name(*head)?;
            if qualifier.is_none()
                && let Some(owner) = self.root(S::Structure, name, None, None)?
            {
                if params.is_empty() && self.root(S::Mode, name, Some(0), None)?.is_some() {
                    return Err("checker.definition.ambiguous".into());
                }
                if !attributes.is_empty() || self.binding(name).is_some() {
                    return Err(invalid());
                }
                let mut args = self
                    .type_arguments(params, Some(owner))?
                    .into_iter()
                    .map(|(e, _)| e)
                    .collect::<Vec<_>>();
                let radix = Radix::Structure(owner, args.clone());
                args.push(subject);
                return Ok((E::App(owner, args), radix));
            }
            let args = self.type_arguments(params, None)?;
            // Modes in the bounded profile have set radix. Their subject is
            // the final logical argument, outside the parameter interface.
            let E::App(i, mut actuals) = self.application(S::Mode, (name, qualifier), args)? else {
                unreachable!()
            };
            actuals.push(subject.clone());
            (E::App(i, actuals), Radix::Set)
        };
        Ok((
            self.attributes(guard, &attributes, &subject, radix.clone())?,
            radix,
        ))
    }

    fn attributes(
        &self,
        mut guard: E,
        attributes: &[Id],
        subject: &E,
        radix: Radix,
    ) -> Result<E, String> {
        for &attr in attributes {
            let fact = self.attribute(attr, (subject.clone(), radix.clone()))?;
            guard = if guard == E::True {
                fact
            } else {
                E::And(guard.into(), fact.into())
            };
        }
        Ok(guard)
    }

    fn bind(
        &mut self,
        segment: Id,
        scope_start: usize,
        formal: bool,
        domain: &mut impl FnMut(Id) -> Result<Option<Radix>, String>,
    ) -> Result<Vec<(usize, E)>, String> {
        let kind = if formal {
            K::QualifiedVariableSegment
        } else {
            K::QuantifierVariableSegment
        };
        let parts = self.r.children(segment, &kind)?;
        let [names @ .., be, ty] = parts.as_slice() else {
            return Err(invalid());
        };
        self.r
            .tokens(&[(*be, if formal { "be" } else { "being" })])?;
        let mut guards = vec![];
        for id in self.r.separated(names)? {
            let name = self.r.identifier(id)?.to_owned();
            if self.scope[scope_start..].iter().any(|(n, ..)| n == &name) {
                return Err(invalid());
            }
            let v = if formal {
                self.scope.len()
            } else {
                self.r.0.arena().len() + id.index()
            };
            let (guard, radix) = match domain(*ty)? {
                Some(radix) => (E::True, radix),
                None => self.guard(*ty, E::Var(v))?,
            };
            if let Some(header) = &mut self.header {
                let domain = match radix {
                    Radix::Set => "set",
                    Radix::Object => "object",
                    Radix::Structure(..) => return Err(invalid()),
                };
                header.push(if formal {
                    format!("let:{domain}")
                } else {
                    domain.to_owned()
                });
            }
            if formal
                && let Radix::Structure(_, indices) = &radix
                && !indices.iter().all(|e| matches!(e, E::Var(_)))
            {
                return Err(invalid());
            }
            if !formal {
                self.quantified.insert(v, (radix.clone(), guard == E::True));
            }
            self.scope.push((name, v, radix, guard.clone()));
            guards.push((v, guard));
        }
        Ok(guards)
    }

    fn predicate(
        &self,
        name: &str,
        qualified: bool,
        a: (E, Radix),
        b: (E, Radix),
    ) -> Result<E, String> {
        if qualified && self.binding("core").is_some() {
            return Err("checker.definition.hidden_qualifier".into());
        }
        if name == "in" {
            if !qualified
                && self
                    .roots
                    .iter()
                    .zip(&self.items)
                    .any(|(r, item)| r.head == "in" && item.kind == S::Predicate)
            {
                return Err("checker.definition.ambiguous".into());
            }
            if b.1 != Radix::Set {
                return Err("checker.definition.operand_type".into());
            }
            BuiltinId::language_core("in")?;
            return Ok(E::Member(a.0.into(), b.0.into()));
        }
        if qualified {
            return Err("checker.refinement.target".into());
        }
        self.predicate_call((name, None), vec![a, b], true)
    }

    fn predicate_call(
        &self,
        head: (&str, Option<&str>),
        args: Vec<(E, Radix)>,
        infix: bool,
    ) -> Result<E, String> {
        let app = self.application(S::Predicate, head, args)?;
        if matches!(app, E::App(i, _) if self.roots[i].infix != infix) {
            return Err("checker.definition.unknown".into());
        }
        Ok(app)
    }

    fn formula(&mut self, id: Id) -> Result<E, String> {
        self.formula_with_domains(id, &mut |_| Ok(None))
    }

    fn formula_with_domains(
        &mut self,
        id: Id,
        domain: &mut impl FnMut(Id) -> Result<Option<Radix>, String>,
    ) -> Result<E, String> {
        let r = Reader(self.r.0);
        let parts = r.nodes(id)?.to_vec();
        match (r.kind(id)?, parts.as_slice()) {
            (K::FormulaExpression, [child]) | (K::ParenthesizedFormula, [_, child, _]) => {
                return self.formula_with_domains(*child, domain);
            }
            (K::PrefixFormula(_), [op, p]) if r.text(*op)? == "not" => {
                Ok(E::Not(self.formula_with_domains(*p, domain)?.into()))
            }
            (K::BinaryFormula(op), [a, _, b]) if !op.repeated => {
                let make = match op.connective {
                    SurfaceFormulaConnective::And => E::And,
                    SurfaceFormulaConnective::Or => E::Or,
                    SurfaceFormulaConnective::Implies => E::Implies,
                    SurfaceFormulaConnective::Iff => E::Iff,
                };
                Ok(make(
                    self.formula_with_domains(*a, domain)?.into(),
                    self.formula_with_domains(*b, domain)?.into(),
                ))
            }
            (K::BuiltinPredicateApplication, [a, op, b]) => {
                let (a, b) = (self.term(*a)?, self.term(*b)?);
                match r.text(*op)? {
                    "=" => Ok(E::Eq(a.0.into(), b.0.into())),
                    "<>" => Ok(E::Not(E::Eq(a.0.into(), b.0.into()).into())),
                    "in" => self.predicate("in", false, a, b),
                    _ => Err(invalid()),
                }
            }
            (K::PredicateApplication, [segment]) => {
                let (a, head, b) = match r.children(*segment, &K::PredicateSegment)?.as_slice() {
                    [head, args @ ..] if r.kind(*head)? == &K::PredicateHead => {
                        let name = r.symbol_name(r.only(*head, &K::PredicateHead)?)?;
                        let actuals = r
                            .predicate_list(args)?
                            .into_iter()
                            .map(|arg| self.term(arg))
                            .collect::<Result<_, _>>()?;
                        return self
                            .predicate_call(name, actuals, false)
                            .inspect_err(|_| self.site("formula", id));
                    }
                    [a, head, b] => (*a, *head, *b),
                    _ => return Err(invalid()),
                };
                let head = r.children(head, &K::PredicateHead)?;
                let (name, qualified) = match head.as_slice() {
                    [h] if self.header.is_some() && r.nodes(*h)?.len() > 1 => {
                        let name = r.symbol_name(*h)?;
                        let args = vec![self.term(a)?, self.term(b)?];
                        return self
                            .predicate_call(name, args, true)
                            .inspect_err(|_| self.site("formula", id));
                    }
                    [h] => (r.local_name(*h)?, false),
                    [path, dot, h]
                        if r.text(*dot)? == "."
                            && r.text(
                                r.only(r.only(*path, &K::NamespacePath)?, &K::PathSegment)?,
                            )? == "core" =>
                    {
                        (r.text(*h)?, true)
                    }
                    _ => return Err(invalid()),
                };
                let (a, b) = (self.term(a)?, self.term(b)?);
                self.predicate(name, qualified, a, b)
            }
            (K::IsAssertion, [t, is, chain]) if r.text(*is)? == "is" => {
                let subject = self.term(*t)?;
                self.attribute(r.only(*chain, &K::AttributeTestChain)?, subject)
            }
            (K::QuantifiedFormula(q), [_, parts @ ..]) => {
                let all = *q == SurfaceQuantifierKind::Universal;
                let last = parts
                    .iter()
                    .rposition(|&id| r.kind(id) == Ok(&K::QuantifierVariableSegment))
                    .ok_or_else(invalid)?;
                let (segments, tail) = parts.split_at(last + 1);
                let start = self.scope.len();
                let mut vars = Vec::new();
                for segment in r.separated(segments)? {
                    vars.extend(self.bind(segment, start, false, domain)?);
                }
                let mut body = match tail {
                    [op, body] if self.r.text(*op)? == if all { "holds" } else { "st" } => {
                        self.formula_with_domains(*body, domain)?
                    }
                    [st, p, holds, body]
                        if all && self.r.text(*st)? == "st" && self.r.text(*holds)? == "holds" =>
                    {
                        E::Implies(
                            self.formula_with_domains(*p, domain)?.into(),
                            self.formula_with_domains(*body, domain)?.into(),
                        )
                    }
                    _ => return Err(invalid()),
                };
                self.scope.truncate(start);
                for (v, guard) in vars.into_iter().rev() {
                    if guard != E::True {
                        body = if all {
                            E::Implies(guard.into(), body.into())
                        } else {
                            E::And(guard.into(), body.into())
                        };
                    }
                    body = if all {
                        E::All(v, body.into())
                    } else {
                        E::Exists(v, body.into())
                    };
                }
                Ok(body)
            }
            _ => Err(invalid()),
        }
        .inspect_err(|_| self.site("formula", id))
    }

    fn cases(
        &mut self,
        id: Id,
        functor: bool,
        result: Option<Radix>,
    ) -> Result<Vec<(E, E)>, String> {
        let (list, case) = if result.is_some() {
            (K::TermDefiniens, K::TermCase)
        } else {
            (K::FormulaDefiniens, K::FormulaCase)
        };
        let parts = self.r.children(id, &list)?;
        let mut bodies = vec![];
        let mut remaining = E::True;
        let value = |this: &mut Self, node| -> Result<E, String> {
            if let Some(expected) = &result {
                let (term, radix) = this.term(node)?;
                if &radix != expected {
                    return Err("checker.definition.result_type".into());
                }
                Ok(term)
            } else {
                this.result = functor;
                let body = this.formula(node)?;
                this.result = false;
                Ok(body)
            }
        };
        let last = match parts.as_slice() {
            [single] => *single,
            [branches @ .., otherwise, last] if self.r.text(*otherwise)? == "otherwise" => {
                let mut any = None;
                for branch in self.r.separated(branches)? {
                    let [rhs, kw, guard] = self.r.parts(branch, &case)?;
                    self.r.tokens(&[(kw, "if")])?;
                    let guard = self.formula(guard)?;
                    any = Some(match any {
                        None => guard.clone(),
                        Some(prev) => E::Or(Box::new(prev), guard.clone().into()),
                    });
                    bodies.push((guard, value(self, rhs)?));
                }
                remaining = E::Not(Box::new(any.ok_or_else(invalid)?));
                *last
            }
            _ => return Err(invalid()),
        };
        bodies.push((remaining, value(self, last)?));
        Ok(bodies)
    }

    fn citations(&self, id: Id, labels: &[String]) -> Result<(Vec<usize>, Vec<usize>), String> {
        let [by, list] = self.r.parts(id, &K::JustificationClause)?;
        self.r.tokens(&[(by, "by")])?;
        if self.r.kind(list)? == &K::ComputationJustification {
            return Err("checker.definition.executable".into());
        }
        let mut citations = vec![];
        let mut facts = vec![];
        for id in self
            .r
            .separated(&self.r.children(list, &K::ReferenceList)?)?
        {
            let r = &self.r;
            let (name, qualifier) = if r.kind(id)? == &K::QualifiedReference {
                let [path, dot, label] = r.parts(id, &K::QualifiedReference)?;
                r.tokens(&[(dot, ".")])?;
                let alias =
                    r.identifier(r.only(r.only(path, &K::NamespacePath)?, &K::PathSegment)?)?;
                if self.binding(alias).is_some() {
                    return Err("checker.definition.hidden_qualifier".into());
                }
                (r.identifier(label)?, Some(alias))
            } else {
                let name = r.identifier(r.only(id, &K::Reference)?)?;
                if let Some(index) = labels.iter().position(|label| label == name) {
                    facts.push(index);
                    continue;
                }
                (name, None)
            };
            let citable = |i: usize| {
                matches!(
                    self.items[i].kind,
                    S::Predicate | S::Functor | S::Mode | S::Attribute
                ) || self.items[i].kind == S::Theorem && !self.cluster_subjects.contains_key(&i)
            };
            let local = qualifier.is_none()
                && self.roots.iter().zip(&self.items).any(|(root, item)| {
                    root.label == name && item.symbol.module() == self.r.0.module()
                });
            let mut matches = self.roots.iter().enumerate().filter(|(i, root)| {
                root.label == name
                    && (!local || self.items[*i].symbol.module() == self.r.0.module())
                    && qualifier.is_none_or(|q| {
                        let item = &self.items[*i];
                        citable(*i)
                            && self
                                .aliases
                                .get(&item.symbol)
                                .is_some_and(|aliases| aliases.contains(q))
                    })
            });
            let (index, _) = matches.next().ok_or("checker.definition.citation")?;
            if matches.next().is_some() {
                return Err("checker.definition.ambiguous".into());
            }
            // Public labels can compete even when their declarations (e.g.
            // theorems) do not contribute slots to the definition sequence.
            let item = &self.items[index];
            // A visible registration label resolves, but its coherence
            // check supplies no theorem premise, even in its own module.
            if self.cluster_subjects.contains_key(&index) {
                continue;
            }
            if citable(index) && self.aliases.contains_key(&item.symbol) {
                let view = self.imports.ok_or_else(invalid)?;
                let mut found = false;
                for (binding, summary) in view.visible_surfaces().ok_or_else(invalid)? {
                    if qualifier.is_some_and(|q| q != binding.alias()) {
                        continue;
                    }
                    for label in summary.exported_labels.iter().filter(|l| l.label == name) {
                        let module = item.symbol.module();
                        if summary.module.package_id != module.package().as_str()
                            || summary.module.module_path != module.path().as_str()
                            || label.origin_id != item.symbol.local().as_str()
                        {
                            return Err("checker.definition.ambiguous".into());
                        }
                        found = true;
                    }
                }
                if !found {
                    return Err("checker.definition.citation".into());
                }
            }
            citations.push(index);
        }
        Ok((citations, facts))
    }

    fn proof(
        &mut self,
        id: Id,
        mut goal: &E,
        mut uniqueness: bool,
        labels: &mut Vec<String>,
        has_take: &mut bool,
    ) -> Result<Vec<DefinitionStep>, String> {
        use DefinitionStep as Step;
        let r = Reader(self.r.0);
        let block = r.children(id, &K::ProofBlock)?;
        let [open, statements @ .., last, end] = block.as_slice() else {
            return Err(invalid());
        };
        r.tokens(&[(*open, "proof"), (*end, "end")])?;
        let start = (self.scope.len(), labels.len());
        let mut steps = vec![];
        for &statement in statements {
            let (semi, parts) = r.nodes(statement)?.split_last().ok_or_else(invalid)?;
            r.tokens(&[(*semi, ";")])?;
            match (r.kind(statement)?, parts) {
                (K::LetStatement, [kw, segment]) => {
                    r.tokens(&[(*kw, "let")])?;
                    let offset = self.scope.len();
                    self.bind(*segment, start.0, true, &mut |_| Ok(None))?;
                    for (_, slot, ty, guard) in &mut self.scope[offset..] {
                        let E::All(v, body) = goal else {
                            return Err(invalid());
                        };
                        if *guard != E::True
                            || !matches!(self.quantified.get(v), Some((required, true)) if required == ty)
                        {
                            return Err("checker.definition.operand_type".into());
                        }
                        *slot = *v;
                        goal = body;
                        steps.push(Step::Let);
                    }
                }
                (K::TakeStatement, [kw, witnesses @ ..]) => {
                    r.tokens(&[(*kw, "take")])?;
                    for witness in r.separated(witnesses)? {
                        let E::Exists(v, body) = goal else {
                            return Err(invalid());
                        };
                        let (term, ty) = self.term(r.only(witness, &K::Witness)?)?;
                        let (required, _) = self.quantified.get(v).ok_or_else(invalid)?;
                        if *required != Radix::Object && *required != ty {
                            return Err("checker.definition.operand_type".into());
                        }
                        steps.push(Step::Take(term));
                        *has_take = true;
                        goal = body;
                    }
                }
                (K::AssumptionStatement, [_, prop]) | (K::CompactStatement, [prop, _]) => {
                    let [label, colon, formula] = r.parts(*prop, &K::Proposition)?;
                    r.tokens(&[(colon, ":")])?;
                    let label = r.identifier(label)?.to_owned();
                    if labels.contains(&label) || self.roots.iter().any(|root| root.label == label)
                    {
                        return Err("checker.definition.duplicate_label".into());
                    }
                    let claim = self.formula(formula)?;
                    if r.kind(statement)? == &K::AssumptionStatement {
                        r.tokens(&[(parts[0], "assume")])?;
                        let E::Implies(p, body) = goal else {
                            return Err(invalid());
                        };
                        // Only the outer uniqueness block starts at ∀x,y. P(x) ∧ P(y) → x = y.
                        // Its first implication is reachable only after both checked lets.
                        if **p != claim
                            && (!uniqueness
                                || !uniqueness_alpha(p, &claim, &self.quantified, &mut vec![]))
                        {
                            return Err(invalid());
                        }
                        uniqueness = false;
                        steps.push(Step::Assume);
                        goal = body;
                    } else {
                        let proof = self.proof(parts[1], &claim, false, labels, has_take)?;
                        steps.push(Step::Claim(claim, proof));
                    }
                    labels.push(label);
                }
                _ => return Err(invalid()),
            }
        }
        let parts = r.children(*last, &K::ConclusionStatement)?;
        let [kw, prop, by @ .., semi] = parts.as_slice() else {
            return Err(invalid());
        };
        let thesis = r.only(r.only(*prop, &K::Proposition)?, &K::FormulaExpression)?;
        if !matches!(r.kind(thesis)?, K::FormulaConstant(_)) {
            return Err(invalid());
        }
        r.tokens(&[
            (*kw, "thus"),
            (r.only(thesis, r.kind(thesis)?)?, "thesis"),
            (*semi, ";"),
        ])?;
        let (citations, facts) = match by {
            [] => (vec![], vec![]),
            [by] => self.citations(*by, labels)?,
            _ => return Err(invalid()),
        };
        steps.push(Step::Thus { citations, facts });
        self.scope.truncate(start.0);
        labels.truncate(start.1);
        Ok(steps)
    }

    fn correctness(&mut self, id: Id, order: usize) -> Result<(), String> {
        // Reopen the declaration context, including the prefix used by qua views.
        let mut item = self.items.pop().ok_or_else(invalid)?;
        let root = self.roots.pop().ok_or_else(invalid)?;
        self.pending = Some((S::Functor, root.head.clone()));
        let header = self.header.take();
        let steps = if self.r.kind(id)? == &K::ProofBlock {
            // Formals occupy 0..n. Source quantifiers start above the arena.
            let x = item.parameters.len();
            self.quantified.insert(x, (Radix::Set, true));
            let goal = if order == 0 {
                E::Exists(x, item.candidate(x)?.into())
            } else {
                let y = x + 1;
                self.quantified.insert(y, (Radix::Set, true));
                let pair = E::And(item.candidate(x)?.into(), item.candidate(y)?.into());
                let equality = E::Eq(E::Var(x).into(), E::Var(y).into());
                let implication = E::Implies(pair.into(), equality.into());
                E::All(x, E::All(y, implication.into()).into())
            };
            self.proof(id, &goal, order == 1, &mut vec![], &mut false)?
        } else {
            let (citations, facts) = self.citations(id, &[])?;
            vec![DefinitionStep::Thus { citations, facts }]
        };
        self.header = header;
        self.pending = None;
        item.correctness[order] = Some(steps);
        self.items.push(item);
        self.roots.push(root);
        Ok(())
    }

    fn refinement(&self, head: &str, qualified: bool, coherence: Id) -> Result<E, String> {
        let parts = self.r.children(coherence, &K::CoherenceCondition)?;
        let target = match parts.as_slice() {
            [kw, semi] if self.r.text(*kw)? == "coherence" && self.r.text(*semi)? == ";" => None,
            [kw, with, name, semi]
                if self.r.text(*kw)? == "coherence"
                    && self.r.text(*with)? == "with"
                    && self.r.text(*semi)? == ";" =>
            {
                Some(self.r.identifier(*name)?)
            }
            _ => return Err("checker.refinement.target".into()),
        };
        let mut candidates = vec![];
        let mut weak = false;
        let mut consider = |label: &str, domains: &[Radix], expr: E| {
            if target.is_some_and(|t| t != label)
                || domains.len() != 2
                || domains
                    .iter()
                    .zip(&self.scope)
                    .any(|(s, (_, _, actual, _))| *s != Radix::Object && s != actual)
            {
                return;
            }
            if target.is_none()
                && !domains
                    .iter()
                    .zip(&self.scope)
                    .any(|(s, (_, _, actual, _))| s != actual)
            {
                weak = true;
            } else {
                candidates.push(expr);
            }
        };
        if qualified && self.binding("core").is_some() {
            return Err("checker.definition.hidden_qualifier".into());
        }
        if head == "in" {
            BuiltinId::language_core("in")?;
            consider(
                "TGMembership",
                &[Radix::Object, Radix::Set],
                E::Member(E::Var(0).into(), E::Var(1).into()),
            );
        } else if qualified {
            return Err("checker.refinement.target".into());
        }
        if !qualified {
            for (i, root) in self.roots.iter().enumerate() {
                if root.infix && root.head == head && self.items[i].kind == S::Predicate {
                    consider(
                        &root.label,
                        &root.domains,
                        E::App(i, vec![E::Var(0), E::Var(1)]),
                    );
                }
            }
        }
        match candidates.len() {
            1 => Ok(candidates.remove(0)),
            0 if weak => Err("checker.refinement.not_strict".into()),
            0 => Err("checker.refinement.target".into()),
            _ => Err("checker.refinement.ambiguous".into()),
        }
    }

    fn item(
        &mut self,
        id: Id,
        symbols: &SymbolEnv,
        parameters: &[E],
        assumption: &E,
    ) -> Result<(), String> {
        let r = Reader(self.r.0);
        let symbol = declaration_at(symbols, r.range(id)?)?;
        let kind = match symbol.kind() {
            SymbolKind::Predicate => S::Predicate,
            SymbolKind::Functor => S::Functor,
            SymbolKind::Attribute => S::Attribute,
            SymbolKind::Mode => S::Mode,
            SymbolKind::Redefinition => S::Redefinition,
            SymbolKind::Registration => S::Registration,
            SymbolKind::Theorem => S::Theorem,
            _ => return Err(invalid()),
        };
        if kind != S::Predicate
            && self
                .scope
                .iter()
                .any(|(_, _, t, _)| matches!(t, Radix::Structure(..)))
        {
            return Err(invalid());
        }
        let parts = r.nodes(id)?.to_vec();
        let [_, label, colon, rest @ ..] = (if kind == S::Redefinition {
            parts.get(1..).ok_or_else(invalid)?
        } else {
            &parts
        }) else {
            return Err(invalid());
        };
        r.tokens(&[(*colon, ":")])?;
        let label = r.identifier(*label)?.to_owned();
        if self
            .roots
            .iter()
            .zip(&self.items)
            .enumerate()
            .any(|(index, (root, prior))| {
                root.label == label
                    && (prior.kind != S::Theorem
                        || prior.symbol.module() == self.r.0.module()
                        || self.cluster_subjects.contains_key(&index))
            })
        {
            return Err("checker.definition.duplicate_label".into());
        }
        let mut item = DefinitionItem {
            symbol: symbol.symbol().clone(),
            kind,
            parameters: parameters.to_vec(),
            assumption: assumption.clone(),
            result_guard: E::True,
            cases: vec![],
            equals: false,
            original: None,
            citations: vec![],
            properties: vec![],
            correctness: [None, None],
        };
        let mut infix = false;
        let mut head = String::new();
        let mut loci = vec![];
        let mut qualified = false;
        let mut body = None;
        let mut result_ty = None;
        match (r.kind(id)?, kind, rest) {
            (K::FunctorDefinition, S::Functor, [pattern, arrow, ty, style, rhs, _]) => {
                let pattern = r.children(*pattern, &K::FunctorPattern)?;
                let name = match pattern.as_slice() {
                    [name] => *name,
                    [name, open, args @ .., close]
                        if r.text(*open)? == "(" && r.text(*close)? == ")" =>
                    {
                        loci = r.separated(args)?;
                        *name
                    }
                    _ => return Err(invalid()),
                };
                head = r.text(name)?.to_owned();
                r.tokens(&[(*arrow, "->")])?;
                result_ty = Some(*ty);
                item.equals = match r.text(*style)? {
                    "equals" => true,
                    "means" => false,
                    _ => return Err(invalid()),
                };
                body = Some(*rhs);
            }
            (K::AttributeDefinition, S::Attribute, [subject, is, pattern, means, rhs, _]) => {
                r.tokens(&[(*is, "is"), (*means, "means")])?;
                let pattern = r.children(*pattern, &K::AttributePattern)?;
                let name = match pattern.as_slice() {
                    [name] => *name,
                    [prefix, name] => {
                        loci = r.prefix(*prefix)?;
                        *name
                    }
                    _ => return Err(invalid()),
                };
                loci.push(*subject);
                head = r.text(name)?.to_owned();
                body = Some(*rhs);
            }
            (K::PredicateDefinition, S::Predicate, [pattern, means, rhs, _])
            | (K::PredicateRedefinition, S::Redefinition, [pattern, means, rhs, _, _]) => {
                r.tokens(&[(*means, "means")])?;
                let pattern = r.children(*pattern, &K::PredicatePattern)?;
                let (name, args) = match pattern.as_slice() {
                    [a, name, b] => {
                        infix = true;
                        (r.text(*name)?, vec![*a, *b])
                    }
                    [name, open, args @ .., close] if kind == S::Predicate => {
                        r.tokens(&[(*open, "("), (*close, ")")])?;
                        (r.identifier(*name)?, r.separated(args)?)
                    }
                    [a, path, dot, name, b]
                        if kind == S::Redefinition
                            && r.text(*path)? == "core"
                            && r.text(*dot)? == "." =>
                    {
                        qualified = true;
                        (r.text(*name)?, vec![*a, *b])
                    }
                    _ => return Err(invalid()),
                };
                loci = args;
                head = name.to_owned();
                body = Some(*rhs);
            }
            (K::ModeDefinition, S::Mode, [pattern, is, ty, _, suffix @ ..]) => {
                r.tokens(&[(*is, "is")])?;
                let pattern = r.children(*pattern, &K::ModePattern)?;
                let name = match pattern.as_slice() {
                    [name] => *name,
                    [name, of, args @ ..] if r.text(*of)? == "of" => {
                        loci = r.separated(args)?;
                        *name
                    }
                    _ => return Err(invalid()),
                };
                head = r.text(name)?.to_owned();
                if let [property] = suffix {
                    let [kw, semi] = r.parts(*property, &K::ModeProperty)?;
                    r.tokens(&[(kw, "sethood"), (semi, ";")])?;
                    item.properties.push("sethood".to_owned());
                } else if !suffix.is_empty() {
                    return Err(invalid());
                }
                result_ty = Some(*ty);
            }
            (
                form @ (K::ConditionalRegistration | K::FunctorialRegistration),
                S::Registration,
                [chain @ .., for_kw, ty, semi, proof],
            ) => {
                let [coherence, by, end] = r.parts(*proof, &K::CorrectnessCondition)?;
                r.tokens(&[
                    (*for_kw, "for"),
                    (*semi, ";"),
                    (coherence, "coherence"),
                    (end, ";"),
                ])?;
                item.citations = self.citations(by, &[])?.0;
                let arrow = chain
                    .iter()
                    .position(|id| r.text(*id) == Ok("->"))
                    .ok_or_else(invalid)?;
                let (left, right) = (&chain[..arrow], &chain[arrow + 1..]);
                if left.is_empty()
                    || right.is_empty()
                    || *assumption != E::True
                    || self
                        .scope
                        .iter()
                        .any(|(_, _, radix, g)| *radix != Radix::Set || *g != E::True)
                {
                    return Err(invalid());
                }
                let conditional = form == &K::ConditionalRegistration;
                let subject = if conditional {
                    E::Var(parameters.len())
                } else {
                    let [term] = left else { return Err(invalid()) };
                    let (app, radix) = self.term(*term)?;
                    if radix != Radix::Set || !matches!(app, E::App(..)) {
                        return Err(invalid());
                    }
                    let mut terms = vec![&app];
                    while let Some(term) = terms.pop() {
                        match term {
                            E::Var(_) => {}
                            E::App(i, args)
                                if self.roots[*i].domains.iter().all(|t| *t == Radix::Set)
                                    && self.items[*i].parameters.iter().all(|g| *g == E::True)
                                    && self.items[*i].assumption == E::True =>
                            {
                                terms.extend(args)
                            }
                            _ => return Err(invalid()),
                        }
                    }
                    app
                };
                let (guard, radix) = self.guard(*ty, subject.clone())?;
                if radix != Radix::Set {
                    return Err(invalid());
                }
                let premises = if conditional {
                    self.attributes(guard, left, &subject, Radix::Set)?
                } else {
                    guard
                };
                let conclusion = self.attributes(E::True, right, &subject, Radix::Set)?;
                self.cluster_subjects.insert(self.items.len(), subject);
                let implication = E::Implies(premises.into(), conclusion.into());
                // Use the existing theorem check in the old signature. A cluster
                // with coherence never goes through the existential witness rule.
                item.kind = S::Theorem;
                item.cases.push((
                    E::True,
                    if conditional {
                        E::All(parameters.len(), implication.into())
                    } else {
                        implication
                    },
                ));
            }
            (K::ExistentialRegistration, S::Registration, [ty, _, proof]) => {
                let [existence, by, semi] = r.parts(*proof, &K::CorrectnessCondition)?;
                r.tokens(&[(existence, "existence"), (semi, ";")])?;
                item.citations = self.citations(by, &[])?.0;
                result_ty = Some(*ty);
            }
            (K::TheoremItem, S::Theorem, [formula, tail @ ..]) => {
                let goal = self.formula(*formula)?;
                match tail {
                    [block, _] if r.kind(*block)? == &K::ProofBlock => {
                        // This profile covers explicit introduction, including inside a local claim.
                        let mut has_take = false;
                        let proof = self.proof(*block, &goal, false, &mut vec![], &mut has_take)?;
                        if !has_take {
                            return Err(invalid());
                        }
                        self.proofs.insert(self.items.len(), proof);
                    }
                    [by, _] => item.citations = self.citations(*by, &[])?.0,
                    [_] => {}
                    _ => return Err(invalid()),
                }
                item.cases.push((E::True, goal));
            }
            _ => return Err(invalid()),
        }
        if self.roots.iter().zip(&self.items).any(|(root, item)| {
            // A masked structure keeps its slot, but has no name to collide with.
            item.kind == S::Structure
                && !root.head.is_empty()
                && (root.head == head || root.head == label)
        }) {
            return Err(invalid());
        }
        let mut order = None;
        if let Some(graph) = self.comparison
            && kind == S::Predicate
        {
            if head == "in"
                || (!self.compare_structure_formals
                    && self
                        .scope
                        .iter()
                        .any(|(_, _, t, _)| matches!(t, Radix::Structure(..))))
            {
                return Err("unsupported definition context".into());
            }
            if symbol.symbol().module() != r.0.module()
                || symbol.origin().source_id() != r.0.source_id()
                || graph.declaration(symbol.symbol())? != id
                || parameters.len() != self.scope.len()
            {
                return Err("checker.definition.loci".into());
            }
            // bind assigned a distinct slot to each member of each let group.
            // Resolve spelling only in this block, before reading the body.
            let mut written_to_declared = Vec::with_capacity(loci.len());
            let mut declared_to_written = vec![None; parameters.len()];
            for (w, &locus) in loci.iter().enumerate() {
                let name = r.identifier(locus)?;
                if let Some((_, d, _, _)) = self.scope.iter().find(|(n, ..)| n == name)
                    && let Some(inverse) = declared_to_written.get_mut(*d)
                    && inverse.replace(w).is_none()
                {
                    written_to_declared.push(*d);
                } else {
                    self.site("locus", locus);
                    return Err("checker.definition.loci".into());
                }
            }
            order = Some(Box::new(PredicateOrder {
                owner: symbol.symbol().clone(),
                source: r.0.source_id(),
                written_to_declared,
                declared_to_written: declared_to_written
                    .into_iter()
                    .collect::<Option<_>>()
                    .ok_or("checker.definition.loci")?,
            }));
        } else if self.comparison.is_some() && kind == S::Redefinition {
            return Err("unsupported definition context".into());
        } else if !head.is_empty()
            && (loci.len() != self.scope.len()
                || loci.iter().zip(&self.scope).any(|(id, (name, _, _, _))| {
                    self.r.identifier(*id).ok() != Some(name.as_str())
                }))
        {
            return Err("checker.definition.loci".into());
        }
        if kind == S::Redefinition {
            item.original =
                Some(self.refinement(&head, qualified, *rest.last().ok_or_else(invalid)?)?);
        } else {
            self.pending = Some((kind, head.clone()));
        }
        let mut result = None;
        if let Some(ty) = result_ty {
            let (guard, radix) = self.guard(ty, E::It)?;
            let supported = match &radix {
                Radix::Set => true,
                Radix::Structure(owner, args) if item.equals && args.is_empty() => {
                    use crate::source_structure_semantics::SourceStructureType;
                    let layout = &self.structures[&self.items[*owner].symbol];
                    let structure = layout.structures().last().ok_or_else(invalid)?;
                    structure
                        .members()
                        .iter()
                        .all(|m| m.ty() == &SourceStructureType::Set)
                }
                _ => false,
            };
            if !supported {
                return Err("checker.definition.result_type".into());
            }
            if kind == S::Functor {
                result = item.equals.then_some(radix);
                item.result_guard = guard;
            } else {
                item.cases.push((E::True, guard));
            }
        }
        if let Some(rhs) = body {
            item.cases = self.cases(rhs, kind == S::Functor, result)?;
        }
        self.pending = None;
        if let Some(header) = &mut self.header {
            let role = match kind {
                S::Predicate if infix => "infix",
                S::Predicate => "predicate",
                S::Functor => "functor",
                S::Attribute => "attribute",
                S::Mode => "mode",
                _ => return Err("unsupported definition context".into()),
            };
            if (kind == S::Predicate && head == "in")
                || self
                    .roots
                    .iter()
                    .zip(&self.items)
                    .any(|(root, prior)| prior.kind == kind && root.head == head)
            {
                return Err("unsupported definition overload".into());
            }
            header.extend([role.into(), head.clone(), label.clone()]);
        }
        self.roots.push(Root {
            infix,
            label,
            head,
            domains: self.scope.iter().map(|(_, _, s, _)| s.clone()).collect(),
            order,
        });
        self.items.push(item);
        Ok(())
    }
}

/// Source correspondence only. A binder is its identifier range and its exact
/// plain Structure owner (`None` means builtin set). No body or guard is proved.
///
/// ```compile_fail,E0308
/// use mizar_checker::source_sequent::{DeclarationComparison, DefinitionSequence};
/// fn admit(row: DeclarationComparison<'_>) -> DefinitionSequence<'_> { row }
/// ```
/// ```compile_fail,E0599
/// use mizar_checker::source_sequent::DeclarationComparison;
/// fn cite(row: DeclarationComparison<'_>) { row.assertion_citations(); }
/// ```
#[derive(Debug)]
pub struct DeclarationComparison<'a> {
    pub predicate: &'a SymbolId,
    pub visibility: mizar_resolve::env::Visibility,
    pub range: SourceRange,
    pub binders: Vec<(SourceRange, Option<&'a SymbolId>)>,
    pub written_to_declared: Vec<usize>,
    pub calls: Vec<ComparedCall<'a>>,
}

#[derive(Debug)]
pub struct ComparedCall<'a> {
    pub caller: &'a SymbolId,
    pub range: SourceRange,
    /// In binder order, with the exact domains recorded on the corresponding binders.
    pub arguments: Vec<ComparedArgument<'a>>,
}

#[derive(Debug)]
pub struct ComparedArgument<'a> {
    pub range: SourceRange,
    /// The actual variable's declaration, or the receiver's for a projection.
    pub binding: SourceRange,
    /// Original Structure, member ordinal and field declaration.
    pub field: Option<(&'a SymbolId, usize, SourceRange)>,
}

impl Reader<'_> {
    // The arena root also lists tokens. Follow only the structural path to
    // the requested bytes, starting inside the formula for a call site.
    fn covering(&self, start: Id, at: SourceRange) -> impl Iterator<Item = Id> + '_ {
        std::iter::successors(Some(start), move |&node| {
            self.nodes(node).ok()?.iter().copied().find(|&child| {
                !matches!(self.kind(child), Ok(K::Token(_)))
                    && self.range(child).is_ok_and(|s| {
                        s.source_id == at.source_id && s.start <= at.start && at.end <= s.end
                    })
            })
        })
    }
}

// Validate even unused fields. A bare nested Structure is not a set field.
fn comparison_domain<'a>(
    graph: &'a mizar_resolve::imports::ModuleResolver,
    r: &Reader<'_>,
    ty: Id,
    site: &mut ReplayLocation<'a>,
) -> Result<Option<&'a SymbolId>, String> {
    let head = r.only(r.only(ty, &K::TypeExpression)?, &K::TypeHead)?;
    if r.tokens(&[(head, "set")]).is_ok() {
        BuiltinId::language_core("set")?;
        return Ok(None);
    }
    let owner = graph
        .plain_structure(r.0.module(), ty)?
        .ok_or_else(invalid)?;
    let layout = Reader(graph.source(owner.module()).ok_or_else(invalid)?.0);
    let id = graph.declaration(owner)?;
    let [_, _, _, fields @ .., _, _] = layout.nodes(id)? else {
        return Err(invalid());
    };
    if fields.is_empty() {
        return Err(invalid());
    }
    let mut names = BTreeSet::new();
    for &field in fields {
        let [_, name, _, domain, _] = layout.parts(field, &K::StructureField)?;
        let token = layout
            .only(domain, &K::TypeExpression)
            .and_then(|base| layout.only(base, &K::TypeHead));
        if !names.insert(layout.identifier(name)?)
            || token.and_then(|id| layout.tokens(&[(id, "set")])).is_err()
        {
            site.module = owner.module();
            site.range = Some(layout.range(domain)?);
            site.stage = "field";
            return Err("checker.definition.unsupported_field".into());
        }
    }
    Ok(Some(owner))
}

/// Inspect one original prefix predicate and exact application ranges in
/// predicate definientia or theorem statements. Never collect a proof sequence.
pub fn compare_predicate_declaration<'a>(
    graph: &'a mizar_resolve::imports::ModuleResolver,
    predicate: &'a SymbolId,
    calls: &[(&'a SymbolId, SourceRange)],
    report: impl FnOnce(&'a ModuleId, Option<&'a SymbolEntry>, &'static str, Option<SourceRange>),
) -> Result<DeclarationComparison<'a>, String> {
    let mut site = ReplayLocation {
        module: predicate.module(),
        stage: "declaration",
        range: None,
    };
    let result = (|| {
        let (source, env) = graph.source(predicate.module()).ok_or_else(invalid)?;
        let r = Reader(source);
        let id = graph.declaration(predicate)?;
        let range = r.range(id)?;
        site.range = Some(range);
        let entry = declaration_at(env, range)?;
        if entry.symbol() != predicate || entry.kind() != SymbolKind::Predicate {
            return Err(invalid());
        }
        let [_, _, _, pattern, _, _, _] = r.parts(id, &K::PredicateDefinition)?;
        let [name, open, loci @ .., close] = r.nodes(pattern)? else {
            return Err(invalid());
        };
        r.tokens(&[(*open, "("), (*close, ")")])?;
        let head = r.identifier(*name)?;
        let mut row = DeclarationComparison {
            predicate: entry.symbol(),
            visibility: entry.visibility(),
            range,
            binders: vec![],
            written_to_declared: vec![],
            calls: vec![],
        };
        if head == "in" {
            return Err(invalid());
        }
        let mut slots = BTreeMap::new();
        let block = r
            .covering(source.arena().root(), range)
            .find(|&node| r.kind(node) == Ok(&K::DefinitionBlockItem))
            .ok_or_else(invalid)?;
        let [_, items @ .., _, _] = r.nodes(block)? else {
            return Err(invalid());
        };
        let end = items
            .iter()
            .position(|&item| {
                item == id
                    || matches!(r.parts::<2>(item, &K::VisibleItem), Ok([_, inner]) if inner == id)
            })
            .ok_or_else(invalid)?;
        for &parameter in &items[..end] {
            site.range = Some(r.range(parameter)?);
            let [_, segment, _] = r.parts(parameter, &K::DefinitionParameter)?;
            let [names @ .., be, ty] = r.nodes(segment)? else {
                return Err(invalid());
            };
            r.tokens(&[(*be, "be")])?;
            site.range = Some(r.range(*ty)?);
            let domain = comparison_domain(graph, &r, *ty, &mut site)?;
            for token in r.separated(names)? {
                if slots
                    .insert(r.identifier(token)?, row.binders.len())
                    .is_some()
                {
                    return Err("checker.definition.loci".into());
                }
                row.binders.push((r.range(token)?, domain));
            }
        }
        site.stage = "locus";
        for token in r.separated(loci)? {
            site.range = Some(r.range(token)?);
            row.written_to_declared.push(
                slots
                    .remove(r.identifier(token)?)
                    .ok_or("checker.definition.loci")?,
            );
        }
        if !slots.is_empty() {
            site.range = Some(range);
            return Err("checker.definition.loci".into());
        }
        for &(caller, at) in calls {
            site = ReplayLocation {
                module: caller.module(),
                stage: "call",
                range: Some(at),
            };
            row.calls.push(compare_declaration_call(
                graph, &row, head, caller, at, &mut site,
            )?);
        }
        Ok(row)
    })();
    result.inspect_err(|_| report_location(graph, site, report))
}

fn compare_declaration_call<'a>(
    graph: &'a mizar_resolve::imports::ModuleResolver,
    row: &DeclarationComparison<'a>,
    head: &str,
    caller: &'a SymbolId,
    at: SourceRange,
    site: &mut ReplayLocation<'a>,
) -> Result<ComparedCall<'a>, String> {
    let module = caller.module();
    let (source, env) = graph.source(module).ok_or_else(invalid)?;
    let r = Reader(source);
    let id = graph.declaration(caller)?;
    let owner = declaration_at(env, r.range(id)?)?;
    if owner.symbol() != caller || at.source_id != source.source_id() {
        return Err(invalid());
    }
    // Only descend along the selected statement path. A proof may contain
    // another occurrence with exactly the same arguments.
    let formula = match (r.kind(id)?, r.nodes(id)?) {
        (K::TheoremItem, [_, _, _, formula, ..]) => *formula,
        (K::PredicateDefinition, [_, _, _, _, _, rhs, _]) => *rhs,
        _ => return Err(invalid()),
    };
    let node = r
        .covering(formula, at)
        .find(|&node| r.kind(node) == Ok(&K::PredicateApplication) && r.range(node) == Ok(at))
        .ok_or_else(invalid)?;
    let segment = r.only(node, &K::PredicateApplication)?;
    let [name, args @ ..] = r.nodes(segment)? else {
        return Err(invalid());
    };
    let (spelling, qualifier) = r.symbol_name(r.only(*name, &K::PredicateHead)?)?;
    if spelling != head
        || graph
            .binding(module, node, qualifier.unwrap_or(head))?
            .is_some()
    {
        return Err("checker.definition.unknown".into());
    }
    // Refuse competing roots rather than choosing an overload by the requested id.
    let mut found = false;
    if qualifier.is_none() {
        for local in env
            .symbols()
            .iter()
            .filter(|e| e.kind() == SymbolKind::Predicate)
        {
            let decl = graph.declaration(local.symbol())?;
            if r.range(decl)?.end > at.start {
                continue;
            }
            let [_, _, _, pattern, ..] = r.nodes(decl)? else {
                return Err(invalid());
            };
            let name = match r.nodes(*pattern)? {
                [_, op, _] => op,
                [op, ..] => op,
                _ => return Err(invalid()),
            };
            if r.text(*name)? == head {
                if local.symbol() != row.predicate {
                    return Err("checker.definition.ambiguous".into());
                }
                found = true;
            }
        }
    }
    let view = graph
        .import_views()
        .iter()
        .find(|v| v.module() == module)
        .ok_or_else(invalid)?;
    for (binding, origin, export, path) in view.visible_symbols().ok_or_else(invalid)? {
        if export.declaration_kind != "predicate"
            || path.last().is_none_or(|s| s != head)
            || qualifier.is_some_and(|q| binding.alias() != q)
        {
            continue;
        }
        let target = row.predicate.module();
        if path.len() != 2
            || origin.package_id != target.package().as_str()
            || origin.module_path != target.path().as_str()
            || export.origin_id != row.predicate.local().as_str()
            || row.visibility != mizar_resolve::env::Visibility::Public
        {
            return Err("checker.definition.ambiguous".into());
        }
        found = true;
    }
    if !found {
        return Err("checker.definition.unknown".into());
    }
    let args = r.predicate_list(args)?;
    if args.len() != row.binders.len() {
        return Err("checker.definition.arity".into());
    }
    let mut arguments = BTreeMap::new();
    for (arg, &slot) in args.into_iter().zip(&row.written_to_declared) {
        site.stage = "operand";
        site.range = Some(r.range(arg)?);
        let term = if r.kind(arg)? == &K::TermExpression {
            r.only(arg, &K::TermExpression)?
        } else {
            arg
        };
        let (base, selector) = match (r.kind(term)?, r.nodes(term)?) {
            (K::TermReference, _) => (term, None),
            (K::SelectorAccess, [base, _, field]) => (*base, Some(r.identifier(*field)?)),
            _ => return Err(invalid()),
        };
        let name = r.identifier(r.only(base, &K::TermReference)?)?;
        let ty = graph
            .binding_type(module, base, name)?
            .ok_or_else(invalid)?;
        let group = r
            .covering(source.arena().root(), r.range(ty)?)
            .find(|&id| {
                matches!(
                    r.kind(id),
                    Ok(K::QualifiedVariableSegment | K::QuantifierVariableSegment)
                )
            })
            .ok_or_else(invalid)?;
        let [names @ .., _, declared] = r.nodes(group)? else {
            return Err(invalid());
        };
        if *declared != ty {
            return Err(invalid());
        }
        let binding = r
            .separated(names)?
            .into_iter()
            .find(|&child| r.identifier(child) == Ok(name))
            .ok_or_else(invalid)?;
        let mut domain = comparison_domain(graph, &r, ty, site)?;
        let mut field = None;
        if let Some(key) = selector {
            let structure = domain.take().ok_or("checker.definition.operand_type")?;
            let layout = Reader(graph.source(structure.module()).ok_or_else(invalid)?.0);
            let decl = graph.declaration(structure)?;
            let (ordinal, &member) = layout
                .nodes(decl)?
                .iter()
                .filter(|&&child| layout.kind(child) == Ok(&K::StructureField))
                .enumerate()
                .find(|&(_, &child)| {
                    layout
                        .nodes(child)
                        .is_ok_and(|parts| layout.identifier(parts[1]) == Ok(key))
                })
                .ok_or("checker.definition.unknown")?;
            field = Some((structure, ordinal, layout.range(member)?));
        }
        if domain != row.binders[slot].1 {
            return Err("checker.definition.operand_type".into());
        }
        arguments.insert(
            slot,
            ComparedArgument {
                range: r.range(arg)?,
                binding: r.range(binding)?,
                field,
            },
        );
    }
    Ok(ComparedCall {
        caller: owner.symbol(),
        range: at,
        arguments: arguments.into_values().collect(),
    })
}

/// Compare a closed builtin statement using the entry's locked type aliases.
/// Neither the statement nor the ignored proof tail supplies an admitted fact.
pub fn check_public_statement(
    resolver: &mizar_resolve::imports::ModuleResolver,
    origin: &str,
) -> Result<(DefinitionExpr, Vec<String>), String> {
    let (source, symbols) = resolver.source(resolver.entry()).ok_or_else(invalid)?;
    let r = Reader(source);
    let mut aliases = BTreeMap::new();
    let mut statement = None;
    // Exclude declarations that could change builtin lookup on either side
    // of a forwarding edge. Alias actuals are checked in the caller's scope.
    for summary in std::iter::once(resolver.summary()).chain(resolver.imports().summaries()) {
        let module = ModuleId::new(
            mizar_session::PackageId::new(&summary.module.package_id),
            mizar_session::ModulePath::new(&summary.module.module_path),
        );
        let (original, env) = resolver.source(&module).ok_or_else(invalid)?;
        let reader = Reader(original);
        let list = source_items(original, env)?;
        for id in reader.children(list, &K::ItemList)? {
            let id = match reader.kind(id)? {
                K::ImportItem | K::ExportItem | K::TypeAliasDeclaration => continue,
                K::DefinitionBlockItem
                    if reader.nodes(id)?.iter().all(|&child| {
                        matches!(
                            reader.kind(child),
                            Ok(K::Token(_)
                                | K::DefinitionParameter
                                | K::TemplateParameter
                                | K::TypeAliasDeclaration)
                        )
                    }) =>
                {
                    continue;
                }
                K::VisibleItem => reader.parts::<2>(id, &K::VisibleItem)?[1],
                _ => id,
            };
            if reader.kind(id)? != &K::TheoremItem {
                return Err("unsupported theorem context".into());
            }
            if &module != resolver.entry() {
                continue;
            }
            let symbol = declaration_at(symbols, r.range(id)?)?;
            if symbol.symbol().local().as_str() == origin {
                let [_, _, _, formula, ..] = r.nodes(id)? else {
                    return Err(invalid());
                };
                if symbol.kind() != SymbolKind::Theorem
                    || symbol.visibility() != mizar_resolve::env::Visibility::Public
                    || statement.replace(*formula).is_some()
                {
                    return Err(invalid());
                }
            }
        }
        aliases.insert(module, source_type_aliases(original)?);
    }
    let types = ModuleTypes {
        resolver,
        view: resolver.imports(),
        aliases,
    };
    let formula = statement.ok_or_else(invalid)?;
    let mut checker = Definitions::new(source);
    // The logical guards are identical. Retain each static domain, even
    // when its variable does not occur in the body.
    checker.header = Some(Vec::new());
    let body = checker.formula_with_domains(formula, &mut |ty| {
        let builtin = types.expand(&r, ty)?;
        if builtin == BuiltinId::language_core("set")? {
            Ok(Some(Radix::Set))
        } else if builtin == BuiltinId::language_core("object")? {
            Ok(Some(Radix::Object))
        } else {
            Err(invalid())
        }
    })?;
    Ok((body, checker.header.ok_or_else(invalid)?))
}

struct ReplayLocation<'a> {
    module: &'a ModuleId,
    stage: &'static str,
    range: Option<SourceRange>,
}

/// Replay locked originals before their users. Application slots retain private
/// dependencies, but lookup sees only the current module's visible roots.
/// Return comparison data without granting access to proof evidence.
pub fn check_definition_interfaces(
    resolver: &mizar_resolve::imports::ModuleResolver,
) -> Result<Vec<(DefinitionItem, Vec<String>)>, String> {
    check_definition_interfaces_with_location(resolver, |_, _, _, _| {})
}

/// Same comparison and result. On final refusal report the original module,
/// enclosing symbol if known, stage and half-open loaded UTF-8 byte range.
/// An unavailable source has no range.
pub fn check_definition_interfaces_with_location<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    report: impl FnOnce(&'a ModuleId, Option<&'a SymbolEntry>, &'static str, Option<SourceRange>),
) -> Result<Vec<(DefinitionItem, Vec<String>)>, String> {
    let mut headers = Vec::new();
    let mut replay = ReplayLocation {
        module: resolver.entry(),
        stage: "interface",
        range: None,
    };
    let result = resolver
        .source(resolver.entry())
        .ok_or_else(invalid)
        .and_then(|(source, symbols)| {
            definitions(
                Definitions::new(source),
                symbols,
                Some(resolver),
                Some(&mut headers),
                Some(&mut replay),
                &[],
                BTreeSet::new(),
            )
        })
        .and_then(|sequence| {
            if headers.len() != sequence.items.len() {
                replay.stage = "interface";
                return Err(invalid());
            }
            Ok(sequence.items.into_iter().zip(headers).collect())
        });
    result.inspect_err(|_| report_location(resolver, replay, report))
}

fn report_location<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    replay: ReplayLocation<'a>,
    report: impl FnOnce(&'a ModuleId, Option<&'a SymbolEntry>, &'static str, Option<SourceRange>),
) {
    let Some((source, env)) = resolver.source(replay.module) else {
        return report(replay.module, None, replay.stage, None);
    };
    let Some(context) = source.source_context() else {
        return report(replay.module, None, replay.stage, None);
    };
    let text = &context.source_text;
    let range = replay
        .range
        .filter(|r| r.source_id == source.source_id() && text.get(r.start..r.end).is_some());
    let declaration = range.and_then(|r| {
        env.symbols()
            .iter()
            .filter_map(|entry| {
                let SourceAnchor::Range(owner) = entry.origin().anchor() else {
                    return None;
                };
                (owner.source_id == r.source_id && owner.start <= r.start && r.end <= owner.end)
                    .then(|| (owner.end - owner.start, entry))
            })
            .min_by_key(|(len, _)| *len)
            .map(|(_, entry)| entry)
    });
    let whole = SourceRange {
        source_id: source.source_id(),
        start: 0,
        end: text.len(),
    };
    report(
        replay.module,
        declaration,
        replay.stage,
        Some(range.unwrap_or(whole)),
    );
}

/// Replays every local declaration against the authenticated prelude and
/// resolved environment. Only earlier declarations enter the working signature.
pub fn check_source_definitions<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<DefinitionSequence<'a>, String> {
    definitions(
        Definitions::new(source),
        symbols,
        None,
        None,
        None,
        &[],
        BTreeSet::new(),
    )
}

/// Build one opaque candidate with a disjoint signature for each original.
/// This does not discharge any obligations or activate any registrations.
pub fn check_imported_definitions(
    resolver: &mizar_resolve::imports::ModuleResolver,
) -> Result<DefinitionSequence<'_>, String> {
    check_staged_definitions(resolver, &[])
}

/// Collect the same mathematical candidate for comparison. Report only a final
/// intake failure, with the source coordinates of [`check_definition_interfaces_with_location`].
pub fn check_imported_definitions_with_location<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    report: impl FnOnce(&'a ModuleId, Option<&'a SymbolEntry>, &'static str, Option<SourceRange>),
) -> Result<DefinitionSequence<'a>, String> {
    let mut replay = ReplayLocation {
        module: resolver.entry(),
        stage: "module",
        range: None,
    };
    staged_definitions(resolver, &[], Some(&mut replay))
        .inspect_err(|_| report_location(resolver, replay, report))
}

/// Opt in to comparing predicate patterns that permute the original let slots.
/// Only internal applications use declaration order. Report final intake
/// failures as in [`check_imported_definitions_with_location`].
pub fn check_comparative_predicates_with_location<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    report: impl FnOnce(&'a ModuleId, Option<&'a SymbolEntry>, &'static str, Option<SourceRange>),
) -> Result<DefinitionSequence<'a>, String> {
    compare_predicates(resolver, false, report)
}

/// As [`check_comparative_predicates_with_location`], also allowing plain
/// Structure parameters. Each actual must retain its declared Structure owner.
pub fn check_comparative_structure_predicates_with_location<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    report: impl FnOnce(&'a ModuleId, Option<&'a SymbolEntry>, &'static str, Option<SourceRange>),
) -> Result<DefinitionSequence<'a>, String> {
    compare_predicates(resolver, true, report)
}

fn compare_predicates<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    compare_structure_formals: bool,
    report: impl FnOnce(&'a ModuleId, Option<&'a SymbolEntry>, &'static str, Option<SourceRange>),
) -> Result<DefinitionSequence<'a>, String> {
    let mut replay = ReplayLocation {
        module: resolver.entry(),
        stage: "module",
        range: None,
    };
    resolver
        .source(resolver.entry())
        .ok_or_else(invalid)
        .and_then(|(source, symbols)| {
            let mut d = Definitions::new(source);
            d.comparison = Some(resolver);
            d.compare_structure_formals = compare_structure_formals;
            definitions(
                d,
                symbols,
                Some(resolver),
                None,
                Some(&mut replay),
                &[],
                BTreeSet::new(),
            )
        })
        .inspect_err(|_| report_location(resolver, replay, report))
}

/// Read only the mathematical component. Staged symbols identify separate
/// Algorithm blocks for which the driver must also check execution.
pub fn check_staged_definitions<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    algorithms: &[SymbolId],
) -> Result<DefinitionSequence<'a>, String> {
    staged_definitions(resolver, algorithms, None)
}

fn staged_definitions<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    algorithms: &[SymbolId],
    location: Option<&mut ReplayLocation<'a>>,
) -> Result<DefinitionSequence<'a>, String> {
    let (source, symbols) = resolver.source(resolver.entry()).ok_or_else(invalid)?;
    // Only staging the entry requires its executable Algorithm suffix.
    if !algorithms.is_empty()
        && source
            .arena()
            .iter()
            .any(|(_, node)| node.kind() == &K::AssertStatement)
    {
        check_set_module(resolver, algorithms)?;
    }
    definitions(
        Definitions::new(source),
        symbols,
        Some(resolver),
        None,
        location,
        algorithms,
        BTreeSet::new(),
    )
}

/// Propose one complete checkpoint, with any required local proof obligations.
/// Local facts are replayed at their original versions and never exported.
pub fn check_assertion_instance(
    resolver: &mizar_resolve::imports::ModuleResolver,
    site: Id,
) -> Result<DefinitionSequence<'_>, String> {
    let module = resolver.entry();
    let (source, _) = resolver.source(module).ok_or_else(invalid)?;
    let r = Reader(source);
    let span = r.range(site)?;
    if r.kind(site)? != &K::AssertStatement {
        return Err(invalid());
    }
    let mut body = None;
    let mut writes_end = span.start;
    for (id, node) in source.arena().iter() {
        if matches!(
            node.kind(),
            K::AlgorithmBody | K::WhileStatement | K::ForRangeStatement | K::ForCollectionStatement
        ) {
            let at = r.range(id)?;
            if at.start <= span.start && span.end <= at.end {
                if node.kind() == &K::AlgorithmBody {
                    body = Some(at);
                } else {
                    // A later write in an enclosing loop can reach the next visit.
                    writes_end = writes_end.max(at.end);
                }
            }
        }
    }
    let body = body.ok_or_else(invalid)?;
    let atom = |expr| {
        r.parts::<3>(
            r.only(expr, &K::FormulaExpression)?,
            &K::BuiltinPredicateApplication,
        )
    };
    let [assert, formula, proof @ .., semi] = r.nodes(site)? else {
        return Err(invalid());
    };
    r.tokens(&[(*assert, "assert"), (*semi, ";")])?;
    let mut root = r.only(*formula, &K::FormulaExpression)?;
    while r.kind(root)? == &K::ParenthesizedFormula {
        let [_, inner, _] = r.parts(root, &K::ParenthesizedFormula)?;
        root = r.only(inner, &K::FormulaExpression)?;
    }
    let quantified = matches!(r.kind(root)?, K::QuantifiedFormula(_));
    let named = r.kind(root)? == &K::PredicateApplication;
    let member = !quantified && !named && r.text(atom(*formula)?[1])? == "in";
    let binding =
        |node, token| {
            let name = r.identifier(token)?;
            let id = resolver.binding(module, node, name)?.ok_or_else(invalid)?;
            for (_, scope) in source.arena().iter().filter(|(_, n)| {
                matches!(n.kind(), K::ForRangeStatement | K::ForCollectionStatement)
            }) {
                let list = scope
                    .children()
                    .iter()
                    .find(|&&n| r.kind(n) == Ok(&K::AlgorithmStatementList))
                    .ok_or_else(invalid)?;
                let at = r.range(*list)?;
                let use_at = r.range(node)?;
                let shadows = scope
                    .children()
                    .get(1)
                    .is_some_and(|&n| r.identifier(n) == Ok(name))
                    || scope.children().windows(2).any(|pair| {
                        r.text(pair[0]) == Ok("processed") && r.identifier(pair[1]) == Ok(name)
                    });
                if shadows
                    && at.start <= use_at.start
                    && use_at.end <= at.end
                    && r.range(id)?.start < at.start
                {
                    // These loop binders are not represented by resolver.binding.
                    // Never substitute a same-named outer declaration for them.
                    return Err(invalid());
                }
            }
            Ok::<_, String>((id, name))
        };

    let checked_write = |stmt| {
        let [place, assign, rhs, end] = r.parts(stmt, &K::AssignmentStatement)?;
        r.tokens(&[(assign, ":="), (end, ";")])?;
        let token = r.only(place, &K::Lvalue)?;
        let key = binding(place, token)?;
        let declaration = source.arena().iter().find_map(|(id, node)| {
            let [kw, decl, _] = node.children() else {
                return None;
            };
            (node.kind() == &K::VariableDeclaration
                && *decl == key.0
                && r.tokens(&[(*kw, "var")]).is_ok())
            .then_some(id)
        });
        Ok::<_, String>((key, token, declaration.ok_or_else(invalid)?, rhs))
    };
    let siblings = source
        .arena()
        .iter()
        .filter(|(_, node)| node.kind() == &K::AlgorithmStatementList)
        .find_map(|(_, node)| {
            let list = node.children();
            list.iter().position(|&id| id == site).map(|i| &list[..i])
        })
        .ok_or_else(invalid)?;
    let capture = if proof.is_empty() && !member && !named && !quantified {
        let [left, op, right] = atom(*formula)?;
        let subject = r.only(left, &K::TermExpression)?;
        let (dest, _) = binding(subject, r.only(subject, &K::TermReference)?)?;
        let immutable = siblings.iter().any(|&stmt| {
            matches!(r.nodes(stmt), Ok([kw, decl, _]) if *decl == dest && r.text(*kw) == Ok("const"))
        });
        if immutable && r.text(op)? == "=" {
            Some(r.only(right, &K::TermExpression)?)
        } else {
            None
        }
    } else {
        None
    };
    let contextual = named || quantified || capture.is_some();
    let mut local = &siblings[..0];
    if contextual && !quantified {
        // Walk only the normal suffix of this list. Never cross a loop or
        // import a fact from inside a branch.
        for (i, &stmt) in siblings.iter().enumerate().rev() {
            match (r.kind(stmt)?, r.nodes(stmt)?) {
                (K::AssertStatement | K::AssignmentStatement, _) => {}
                (K::VariableDeclaration, [kw, _, _]) if r.text(*kw)? == "var" => {}
                (K::VariableDeclaration, [kw, _, _]) if r.text(*kw)? == "const" => {
                    local = &siblings[i..];
                    break;
                }
                (K::IfStatement, [_, _, _, body, _, _]) => {
                    if !matches!(r.nodes(*body)?, [write] if r.kind(*write)? == &K::AssignmentStatement)
                    {
                        break;
                    }
                }
                _ => break,
            }
            local = &siblings[i..];
        }
    }

    // The original transfer and membership rules inspect one write.
    // Intervening assertions cannot support either isolated rule.
    let mut start = local.first().copied().unwrap_or(site);
    let mut operands = Vec::new();
    let mut prior = None;
    let mut branch = None;
    let mut write = None;
    let by = if capture.is_some() {
        None
    } else if member || proof.is_empty() {
        let [left, _, right] = atom(*formula)?;
        let mut preceding = siblings
            .iter()
            .rev()
            .copied()
            .skip_while(|&id| r.kind(id) == Ok(&K::AssertStatement));
        start = preceding.next().ok_or_else(invalid)?;
        let assignment = if member && r.kind(start)? == &K::IfStatement {
            let [_, cond, _, body, _, _] = r.parts(start, &K::IfStatement)?;
            let [a, eq, b] = atom(cond)?;
            r.tokens(&[(eq, "=")])?;
            operands.extend([a, b]);
            branch = Some((a, b));
            r.only(body, &K::AlgorithmStatementList)?
        } else {
            start
        };
        let (dest, _, declaration, rhs) = checked_write(assignment)?;
        let subject = r.only(left, &K::TermExpression)?;
        if binding(subject, r.only(subject, &K::TermReference)?)? != dest {
            return Err(invalid());
        }
        let [_, init, default] = r.parts(dest.0, &K::VariableBinding)?;
        r.tokens(&[(init, ":=")])?;
        operands.extend([default, rhs, left, right]);
        write = Some((dest, rhs, default));
        if branch.is_some() {
            if preceding.next() != Some(declaration) {
                return Err(invalid());
            }
            for copy in [default, rhs] {
                let var = r.only(copy, &K::TermExpression)?;
                binding(var, r.only(var, &K::TermReference)?)?;
            }
        }
        if member {
            let [by] = proof else { return Err(invalid()) };
            Some(*by)
        } else {
            start = preceding.next().ok_or_else(invalid)?;
            let [keyword, expr, by, end] = r.parts(start, &K::AssertStatement)?;
            r.tokens(&[(keyword, "assert"), (end, ";")])?;
            let [a, rel, b] = atom(expr)?;
            operands.extend([a, b]);
            prior = Some((a, rel, b));
            Some(by)
        }
    } else {
        let [by] = proof else { return Err(invalid()) };
        Some(*by)
    };
    let citations = if let Some(by) = by {
        let [keyword, list] = r.parts(by, &K::JustificationClause)?;
        r.tokens(&[(keyword, "by")])?;
        if quantified {
            r.separated(&r.children(list, &K::ReferenceList)?)?
        } else {
            vec![r.only(list, &K::ReferenceList)?]
        }
    } else {
        vec![capture.ok_or_else(invalid)?]
    };
    let range = SourceRange {
        start: r.range(start)?.start,
        ..span
    };
    if contextual {
        for (id, node) in source.arena().iter() {
            if matches!(
                node.kind(),
                K::BuiltinPredicateApplication | K::VariableBinding | K::AssignmentStatement
            ) {
                let at = r.range(id)?;
                if quantified
                    && node.kind() == &K::AssignmentStatement
                    && body.start <= at.start
                    && at.end <= writes_end
                {
                    // Quantified goals abstract current values without assuming
                    // transitions. Validate each possible write in the owner.
                    let (dest, _, _, rhs) = checked_write(id)?;
                    let [_, init, value] = r.parts(dest.0, &K::VariableBinding)?;
                    r.tokens(&[(init, ":=")])?;
                    operands.extend([value, rhs]);
                }
                if at.start >= range.start && at.end <= range.end {
                    operands.extend(
                        node.children()
                            .iter()
                            .copied()
                            .filter(|&n| r.kind(n) == Ok(&K::TermExpression)),
                    );
                }
            }
        }
    }
    for (id, node) in source.arena().iter() {
        let at = r.range(id)?;
        if node.kind() == &K::TermReference
            && body.start <= at.start
            && at.end <= writes_end.max(span.end)
            && let [token] = node.children()
            && let Ok(name) = r.identifier(*token)
            && resolver.binding(module, id, name)?.is_some()
        {
            binding(id, *token)?;
        }
    }
    let references = check_references(
        resolver,
        resolver.imports(),
        None,
        &[],
        Some((range, &operands)),
    )?;
    let reference = |node| {
        let mut uses = references
            .iter()
            .filter(|(_, entry)| entry.site().node() == node);
        match (uses.next(), uses.next()) {
            (Some((_, entry)), None) => Ok(entry),
            _ => Err(invalid()),
        }
    };
    let target = |node| match reference(node)?.resolution() {
        NameResolution::Resolved(t) => Ok(t.symbol()),
        _ => Err(invalid()),
    };
    let mut uses = Vec::new();
    for citation in citations {
        let reference = reference(citation)?;
        let NameResolution::Resolved(target) = reference.resolution() else {
            return Err(invalid());
        };
        let law = target.symbol();
        let (_, env) = resolver.source(law.module()).ok_or_else(invalid)?;
        let entry = env.symbols().get(law).ok_or_else(invalid)?;
        if law.module() == module || entry.visibility() != mizar_resolve::env::Visibility::Public {
            return Err("checker.definition.citation".into());
        }
        let role = if member || capture.is_some() {
            S::Functor
        } else if quantified && entry.kind() == SymbolKind::Predicate {
            S::Predicate
        } else if explicit_theorem(resolver, law)? {
            S::Theorem
        } else {
            return Err("checker.definition.citation".into());
        };
        // Resolver lookup uses just the last segment. Keep the qualifier too.
        let site = if r.kind(citation)? == &K::QualifiedReference {
            let [path, dot, label] = r.parts(citation, &K::QualifiedReference)?;
            r.tokens(&[(dot, ".")])?;
            let alias = r.identifier(r.only(r.only(path, &K::NamespacePath)?, &K::PathSegment)?)?;
            ReferenceSite::new(
                citation,
                r.range(citation)?,
                format!("{alias}.{}", r.identifier(label)?),
            )
        } else {
            reference.site().clone()
        };
        uses.push((site, entry, role));
    }
    // Keep the sequence source stable across citation orders and aliases.
    let origin = uses
        .iter()
        .map(|(_, entry, _)| entry.symbol().module())
        .min()
        .ok_or_else(invalid)?;
    let (producer, env) = resolver.source(origin).ok_or_else(invalid)?;
    // Include the selected expressions and the same lexical prefix that can
    // contribute transitions and single-citation claims below.
    let mut dependencies = BTreeSet::new();
    for (_, entry) in references.iter() {
        let at = entry.site().range();
        if range.start <= at.start
            && at.end <= range.end
            && let NameResolution::Resolved(t) = entry.resolution()
            && t.symbol().module() != module
        {
            dependencies.insert(t.symbol().module().clone());
        }
    }
    // Mathematical dependencies may also publish Algorithms. Their bodies
    // provide neither terms nor facts to the selected obligation.
    let mut staged = vec![];
    if quantified {
        for view in resolver.import_views() {
            let (_, env) = resolver.source(view.module()).ok_or_else(invalid)?;
            staged.extend(
                env.symbols()
                    .iter()
                    .filter(|s| s.kind() == SymbolKind::Algorithm)
                    .map(|s| s.symbol().clone()),
            );
        }
    }
    let mut sequence = definitions(
        Definitions::new(producer),
        env,
        Some(resolver),
        None,
        None,
        &staged,
        dependencies,
    )?;
    let slot = |symbol: &SymbolId, kind| {
        sequence
            .items
            .iter()
            .position(|item| &item.symbol == symbol && item.kind == kind)
            .ok_or_else(invalid)
    };
    let citations = uses
        .into_iter()
        .map(|(site, entry, role)| Ok((site, entry, slot(entry.symbol(), role)?)))
        .collect::<Result<Vec<_>, String>>()?;

    if contextual {
        let application = |id, kind| slot(target(id)?, kind);
        // First reads use their own token. Declarations and writes use
        // disjoint statement nodes, even when the RHS reads the old value.
        let mut values = BTreeMap::new();
        let mut guards = vec![];
        let mut domains = BTreeSet::new();
        let mut steps = vec![];
        for &stmt in local.iter().chain([&site]) {
            let mut read = |expr| {
                r.checkpoint(expr, &application, &mut |node, token, field| {
                    let key = if r.kind(node)? == &K::TypeExpression {
                        (node, r.identifier(token)?)
                    } else {
                        binding(node, token)?
                    };
                    let value = E::Var(*values.entry(key).or_insert(token.index()));
                    if let Some(symbol) = resolver.plain_structure(module, key.0)? {
                        let owner = slot(symbol, S::Structure)?;
                        domains.insert(E::App(owner, vec![value.clone()]));
                        if let Some(field) = field {
                            let name = r.identifier(field)?;
                            let layout = sequence.structure(symbol).ok_or_else(invalid)?;
                            let members = layout.structures().last().ok_or_else(invalid)?.members();
                            let pos = members
                                .iter()
                                .position(|m| m.spelling() == name)
                                .ok_or_else(invalid)?;
                            return Ok(E::Select(owner, vec![], pos, value.into()));
                        }
                    } else if field.is_some() {
                        return Err(invalid());
                    }
                    Ok(value)
                })
            };
            if r.kind(stmt)? == &K::AssertStatement {
                if stmt == site {
                    let mut goal = read(*formula)?;
                    for premise in guards.into_iter().rev() {
                        goal = E::Implies(Box::new(premise), goal.into());
                    }
                    for domain in domains {
                        goal = E::Implies(domain.into(), goal.into());
                        steps.insert(0, DefinitionStep::Assume);
                    }
                    sequence.assertion = Some((citations, goal));
                    sequence.proofs.insert(sequence.items.len(), steps);
                    return Ok(sequence);
                }
                // Only a resolved single citation in the replayed prefix
                // can contribute an earlier claim. Skip unsupported proofs.
                if let [_, claim, by, _] = r.nodes(stmt)?
                    && let Ok([_, list]) = r.parts(*by, &K::JustificationClause)
                    && let Ok(label) = r.only(list, &K::ReferenceList)
                    && let Ok(symbol) = target(label)
                    && let Some(i) = sequence.items.iter().position(|row| &row.symbol == symbol)
                    && let Ok(p) = read(*claim)
                {
                    steps.push(DefinitionStep::Claim(
                        p,
                        vec![DefinitionStep::Thus {
                            citations: vec![i],
                            facts: vec![],
                        }],
                    ));
                }
                continue;
            }
            let fact = if r.kind(stmt)? == &K::VariableDeclaration {
                let [_, decl, _] = r.parts(stmt, &K::VariableDeclaration)?;
                let [name, init, rhs] = r.parts(decl, &K::VariableBinding)?;
                r.tokens(&[(init, ":=")])?;
                // An unavailable initializer leaves this new binding arbitrary.
                let Ok(value) = read(rhs) else { continue };
                values.insert((decl, r.identifier(name)?), decl.index());
                E::Eq(E::Var(decl.index()).into(), value.into())
            } else {
                let (assignment, condition) = if r.kind(stmt)? == &K::IfStatement {
                    let [_, cond, _, body, _, _] = r.parts(stmt, &K::IfStatement)?;
                    let guard = read(cond)?;
                    if !matches!(guard, E::Eq(..)) {
                        return Err(invalid());
                    }
                    (r.only(body, &K::AlgorithmStatementList)?, Some(guard))
                } else {
                    (stmt, None)
                };
                let (key, token, _, rhs) = checked_write(assignment)?;
                let value = read(rhs)?;
                let old = *values.entry(key).or_insert(token.index());
                values.insert(key, assignment.index());
                let new = E::Var(assignment.index());
                let written = E::Eq(new.clone().into(), value.into());
                if let Some(guard) = condition {
                    let kept = E::Eq(new.into(), E::Var(old).into());
                    E::Or(
                        E::And(guard.clone().into(), written.into()).into(),
                        E::And(E::Not(guard.into()).into(), kept.into()).into(),
                    )
                } else {
                    written
                }
            };
            guards.push(fact);
            steps.push(DefinitionStep::Assume);
        }
        return Err(invalid());
    }

    // Bind reads by lexical identity. RHS reads see the old value, even for
    // x := f(x). Replace only the destination in subsequent expressions.
    let mut bindings = BTreeMap::new();
    let mut term = |id, current: Option<&E>| {
        let head = r.only(id, &K::TermExpression)?;
        let mut variable = |var| {
            let key = binding(var, r.only(var, &K::TermReference)?)?;
            if let Some(value) = current
                && write.is_some_and(|(dest, ..)| dest == key)
            {
                return Ok::<_, String>(value.clone());
            }
            let next = bindings.len();
            Ok(E::Var(*bindings.entry(key).or_insert(next)))
        };
        let mut args = Vec::new();
        match (r.kind(head)?, r.nodes(head)?) {
            (K::TermReference, [name]) if write.is_some() && r.identifier(*name).is_ok() => {
                return variable(head);
            }
            (K::TermReference, [_]) => {}
            (K::ApplicationTerm, [_, open, terms @ .., close]) => {
                r.tokens(&[(*open, "("), (*close, ")")])?;
                for arg in r.separated(terms)? {
                    args.push(variable(r.only(arg, &K::TermExpression)?)?);
                }
            }
            _ => return Err(invalid()),
        }
        Ok(E::App(slot(target(head)?, S::Functor)?, args))
    };
    let compare = |a: E, op, b: E| {
        let eq = E::Eq(a.into(), b.into());
        match r.text(op)? {
            "=" => Ok(eq),
            "<>" => Ok(E::Not(eq.into())),
            _ => Err(invalid()),
        }
    };
    let goal = if let Some((_, rhs, default)) = write {
        let [_, op, right] = atom(*formula)?;
        if let Some((a, rel, b)) = prior {
            let before = compare(term(a, None)?, rel, term(b, None)?)?;
            let value = term(rhs, None)?;
            let after = compare(value.clone(), op, term(right, Some(&value))?)?;
            E::And(before.into(), after.into())
        } else {
            let predicate = r.only(*formula, &K::FormulaExpression)?;
            if !matches!(reference(predicate)?.resolution(), NameResolution::ResolvedBuiltin(b)
                if b.builtin() == &BuiltinId::language_core("in")?)
                || target(r.only(right, &K::TermExpression)?)? != citations[0].1.symbol()
            {
                return Err(invalid());
            }
            let initial = branch.map(|_| term(default, None)).transpose()?;
            let value = term(rhs, initial.as_ref())?;
            let set = term(right, Some(&value))?;
            let taken = E::Member(value.into(), set.into());
            if let (Some((a, b)), Some(initial)) = (branch, initial) {
                let guard = E::Eq(
                    term(a, Some(&initial))?.into(),
                    term(b, Some(&initial))?.into(),
                );
                let set = term(right, Some(&initial))?;
                let skipped = E::Member(initial.into(), set.into());
                E::And(
                    E::Implies(guard.clone().into(), taken.into()).into(),
                    E::Implies(E::Not(guard.into()).into(), skipped.into()).into(),
                )
            } else {
                taken
            }
        }
    } else {
        let [left, op, right] = atom(*formula)?;
        compare(term(left, None)?, op, term(right, None)?)?
    };
    sequence.assertion = Some((citations, goal));
    Ok(sequence)
}

fn explicit_theorem(
    resolver: &mizar_resolve::imports::ModuleResolver,
    symbol: &SymbolId,
) -> Result<bool, String> {
    let (source, env) = resolver.source(symbol.module()).ok_or_else(invalid)?;
    let entry = env.symbols().get(symbol).ok_or_else(invalid)?;
    let r = Reader(source);
    let id = resolver.declaration(symbol)?;
    Ok(entry.kind() == SymbolKind::Theorem
        && entry.visibility() == mizar_resolve::env::Visibility::Public
        && r.kind(id)? == &K::TheoremItem
        && matches!(r.nodes(id)?, [kw, _, _, _, proof, _]
            if r.text(*kw)? == "theorem" && matches!(r.kind(*proof)?, K::JustificationClause | K::ProofBlock)))
}

fn definitions<'a, 'loc>(
    mut d: Definitions<'a, 'loc>,
    symbols: &SymbolEnv,
    resolver: Option<&'a mizar_resolve::imports::ModuleResolver>,
    mut headers: Option<&mut Vec<Vec<String>>>,
    location: Option<&'loc mut ReplayLocation<'a>>,
    algorithms: &[SymbolId],
    mut originals: BTreeSet<ModuleId>,
) -> Result<DefinitionSequence<'a>, String> {
    let source = d.r.0;
    d.location = location;
    if headers.is_some() {
        d.header = Some(Vec::new());
    }
    let mut imported_registrations = BTreeMap::new();
    if let Some(resolver) = resolver {
        // Follow visible originals backwards. Ordinary imports of a producer
        // contribute to its own environment, never to its client's aliases.
        originals.insert(source.module().clone());
        let mut environments = BTreeMap::new();
        let mut seen = BTreeMap::new();
        for view in resolver.import_views().iter().rev() {
            // Authenticate directly imported registrations even when the
            // caller itself is outside the individual checkpoint's replay.
            let caller = view.module() == resolver.entry()
                && view.module() != source.module()
                && originals.len() > 1;
            if !originals.remove(view.module()) && !caller {
                continue;
            }
            // A call can be the only edge to a module with no mathematical
            // exports. Follow the original binding, never every visible callee.
            let references = if !caller && algorithms.iter().any(|a| a.module() == view.module()) {
                let references = check_references(resolver, view, None, &[], None)?;
                for (_, entry) in references.iter() {
                    if let NameResolution::Resolved(target) = entry.resolution()
                        && target.symbol().module() != view.module()
                        && algorithms.contains(target.symbol())
                    {
                        originals.insert(target.symbol().module().clone());
                    }
                }
                Some(references)
            } else {
                None
            };
            let mut aliases = BTreeMap::<_, BTreeSet<_>>::new();
            let mut registrations = BTreeSet::new();
            if let Some(replay) = &mut d.location {
                replay.module = view.module();
                replay.stage = "imports";
            }
            for (binding, owner, row, _) in view.visible_symbols().ok_or_else(invalid)? {
                if caller && row.declaration_kind != "registration" {
                    continue;
                }
                let module = ModuleId::new(
                    mizar_session::PackageId::new(&owner.package_id),
                    mizar_session::ModulePath::new(&owner.module_path),
                );
                match row.declaration_kind.as_str() {
                    "attribute" | "mode" | "functor" | "predicate" => {}
                    "registration" | "structure" if headers.is_none() => {}
                    // Mathematical modules and staged assertions both replay originals.
                    "theorem" if headers.is_none() => {}
                    _ if headers.is_some() => {
                        if let Some(replay) = &mut d.location
                            && let Some((original, env)) = resolver.source(&module)
                        {
                            replay.module = original.module();
                            if let Some(entry) = env
                                .symbols()
                                .iter()
                                .find(|e| e.symbol().local().as_str() == row.origin_id)
                                && let SourceAnchor::Range(range) = entry.origin().anchor()
                            {
                                replay.range = Some(*range);
                            }
                        }
                        return Err("unsupported definition context".into());
                    }
                    _ => continue,
                }
                if caller && !originals.contains(&module) {
                    continue;
                }
                let (_, env) = resolver.source(&module).ok_or_else(invalid)?;
                let mut entries = env
                    .symbols()
                    .iter()
                    .filter(|e| e.symbol().local().as_str() == row.origin_id);
                let entry = entries.next().ok_or_else(invalid)?;
                let symbol = entry.symbol();
                if entries.next().is_some()
                    || entry.visibility() != mizar_resolve::env::Visibility::Public
                    || !matches!(
                        (entry.kind(), row.declaration_kind.as_str()),
                        (SymbolKind::Registration, "registration")
                            | (SymbolKind::Predicate, "predicate")
                            | (SymbolKind::Attribute, "attribute")
                            | (SymbolKind::Mode, "mode")
                            | (SymbolKind::Functor, "functor")
                            | (SymbolKind::Structure, "structure")
                            | (SymbolKind::Theorem, "theorem")
                    )
                    || seen
                        .insert(symbol, (owner, row))
                        .is_some_and(|prior| prior != (owner, row))
                {
                    return Err("checker.registration.origin".into());
                }
                if caller {
                    continue;
                }
                // A header can compete for a name without contributing a proof.
                if entry.kind() == SymbolKind::Theorem && !explicit_theorem(resolver, symbol)? {
                    continue;
                }
                originals.insert(module);
                if entry.kind() == SymbolKind::Registration {
                    registrations.insert(symbol.clone());
                }
                aliases
                    .entry(symbol.clone())
                    .or_default()
                    .insert(binding.alias().to_owned());
            }
            if !caller {
                imported_registrations.insert(view.module().clone(), registrations);
                environments.insert(view.module(), (aliases, references));
            }
        }
        if !originals.is_empty() {
            return Err("checker.registration.origin".into());
        }

        // Keep stable indices in one Kernel prefix. Mask unrelated roots
        // (including citation labels) while reading each module.
        let mut prior = Vec::new();
        for view in resolver.import_views() {
            let module = view.module();
            let Some((aliases, references)) = environments.remove(module) else {
                continue;
            };
            if let Some(replay) = &mut d.location {
                replay.module = module;
                replay.stage = "module";
                replay.range = None;
            }
            let (original, env) = resolver.source(module).ok_or_else(invalid)?;
            d.r = Reader(original);
            d.imports = Some(view);
            d.aliases = aliases;
            let mut hidden = Vec::new();
            for (i, root) in d.roots.iter_mut().enumerate() {
                if !d.aliases.contains_key(&d.items[i].symbol) {
                    hidden.push((i, std::mem::take(root)));
                }
            }
            let start = d.items.len();
            let local = read_definitions(
                &mut d,
                env,
                imported_registrations.get(module),
                algorithms,
                references.as_ref().map(|refs| (resolver, refs)),
                &mut prior,
            )?;
            if let Some(headers) = &mut headers {
                headers.extend(local);
                // Labels distinguish interfaces but do not supply imported citations.
                for root in &mut d.roots[start..] {
                    root.label.clear();
                }
            }
            for (i, root) in hidden {
                d.roots[i] = root;
            }
            if module == source.module() {
                continue;
            }
            for entry in env.registrations().iter() {
                let symbol = entry.symbol().ok_or("checker.registration.origin")?;
                if seen.contains_key(symbol)
                    != (entry.visibility() == mizar_resolve::env::Visibility::Public)
                {
                    return Err("checker.registration.origin".into());
                }
            }
            if d.items[start..]
                .iter()
                .any(|item| item.kind == S::Registration && !seen.contains_key(&item.symbol))
            {
                return Err("checker.registration.origin".into());
            }
        }
    } else {
        read_definitions(&mut d, symbols, None, &[], None, &mut Vec::new())?;
    }
    if let Some(resolver) = resolver
        && let Some(item) = d
            .items
            .iter()
            .find(|item| item.kind == S::Structure && !item.parameters.is_empty())
    {
        // This check runs after all modules. The last reader may be a client.
        if let Some(replay) = &mut d.location
            && let Some((original, env)) = resolver.source(item.symbol.module())
        {
            replay.module = original.module();
            replay.stage = "structure";
            if let Some(entry) = env.symbols().get(&item.symbol)
                && let SourceAnchor::Range(range) = entry.origin().anchor()
            {
                replay.range = Some(*range);
            }
        }
        return Err(invalid());
    }
    Ok(DefinitionSequence {
        assertion: None,
        source,
        imported_registrations,
        items: d.items,
        proofs: d.proofs,
        views: d.views,
        cluster_subjects: d.cluster_subjects,
        structures: d.structures,
    })
}

// The declaring symbol includes the original package and module. A statement
// ordinal is the complete path for the supported (top-level only) fragment.
type AssertionSite<'a> = (usize, Id, Id, &'a [Id]);

fn check_assertion_rows(
    symbol: &SymbolId,
    expected: &[AssertionSite<'_>],
    emitted: &[(AssertionSite<'_>, Vec<usize>)],
    rows: &[DefinitionItem],
    arity: usize,
    facts: &[E],
) -> Result<(), String> {
    let unsupported = "algorithms.unsupported_source_types";
    if expected.len() != rows.len() || emitted.len() != rows.len() {
        return Err(unsupported.into());
    }
    // Check the actual closed goal against the original state at each site.
    // The initial facts are requirements. Each subsequent fact is one claim.
    let requirements = facts.len().checked_sub(rows.len()).ok_or(unsupported)?;
    for (i, row) in rows.iter().enumerate() {
        let (origin, citations) = &emitted[i];
        if expected[i] != *origin
            || &row.symbol != symbol
            || row.kind != S::Assertion
            || &row.citations != citations
        {
            return Err(unsupported.into());
        }
        let [(E::True, closed)] = row.cases.as_slice() else {
            return Err(unsupported.into());
        };
        let mut goal = closed;
        for binder in 0..arity {
            let E::All(index, inner) = goal else {
                return Err(unsupported.into());
            };
            if *index != binder {
                return Err(unsupported.into());
            }
            goal = inner;
        }
        for fact in &facts[..requirements + i] {
            let E::Implies(premise, inner) = goal else {
                return Err(unsupported.into());
            };
            if premise.as_ref() != fact {
                return Err(unsupported.into());
            }
            goal = inner;
        }
        if goal != &facts[requirements + i] {
            return Err(unsupported.into());
        }
    }
    Ok(())
}

fn read_definitions(
    d: &mut Definitions<'_, '_>,
    symbols: &SymbolEnv,
    imports: Option<&BTreeSet<SymbolId>>,
    algorithms: &[SymbolId],
    staged: Option<(&mizar_resolve::imports::ModuleResolver, &NameRefTable)>,
    prior: &mut Vec<SymbolId>,
) -> Result<Vec<Vec<String>>, String> {
    let mut headers = Vec::new();
    let source = d.r.0;
    let list = source_items(source, symbols).map_err(|_| "checker.definition.source")?;
    let r = Reader(source);
    let start = d.items.len();
    let mut prelude = d.imports.is_some();
    let mut record = None;
    let first_algorithm = prior.len();
    for id in r.children(list, &K::ItemList)? {
        if prelude && matches!(r.kind(id)?, K::ImportItem | K::ExportItem) {
            continue;
        }
        prelude = false;
        d.scope.clear();
        d.quantified.clear();
        d.site("item", id);
        if let Some(header) = &mut d.header {
            if r.kind(id)? != &K::DefinitionBlockItem {
                return Err("unsupported definition context".into());
            }
            header.clear();
        }
        let id = if imports.is_some() && r.kind(id)? == &K::VisibleItem {
            let [marker, child] = r.parts(id, &K::VisibleItem)?;
            r.tokens(&[(r.only(marker, &K::VisibilityMarker)?, "public")])?;
            if r.kind(child)? != &K::TheoremItem {
                return Err(invalid());
            }
            d.site("item", child);
            child
        } else {
            id
        };
        if r.kind(id)? == &K::TheoremItem {
            d.item(id, symbols, &[], &E::True)?;
            continue;
        }
        if !matches!(
            r.kind(id)?,
            K::DefinitionBlockItem | K::RegistrationBlockItem
        ) {
            return Err("checker.definition.context".into());
        }
        let [_, content @ .., _, _] = r.nodes(id)? else {
            return Err(invalid());
        };
        if let [parameters @ .., decl] = content
            && r.kind(id)? == &K::DefinitionBlockItem
            && r.kind(*decl)? == &K::AlgorithmDefinition
            && parameters
                .iter()
                .all(|&p| r.kind(p) == Ok(&K::DefinitionParameter))
            && !algorithms.is_empty()
            && algorithms.contains(declaration_at(symbols, r.range(*decl)?)?.symbol())
        {
            let symbol = declaration_at(symbols, r.range(*decl)?)?.symbol();
            let (resolver, references) = staged.ok_or_else(invalid)?;
            check_set_block(
                resolver,
                prior,
                id,
                record,
                false,
                Some((source.module(), references)),
            )?;
            prior.push(symbol.clone());
            let [_, _, _, _, _, clauses @ .., body, _] = r.nodes(*decl)? else {
                return Err(invalid());
            };
            let [_, list, _] = r.parts(*body, &K::AlgorithmBody)?;
            let statements = r.nodes(list)?;
            // Walk the entire tree independently of the straight-line replay.
            // Only a direct child of this body list has a supported path.
            let mut pending = vec![list];
            let mut expected = Vec::new();
            while let Some(parent) = pending.pop() {
                let children = r.nodes(parent)?;
                for (position, &child) in children.iter().enumerate() {
                    if r.kind(child)? == &K::AssertStatement {
                        if parent != list {
                            return Err("algorithms.unsupported_source_types".into());
                        }
                        let [kw, expr, proof @ .., end] = r.nodes(child)? else {
                            return Err(invalid());
                        };
                        r.tokens(&[(*kw, "assert"), (*end, ";")])?;
                        expected.push((position, child, *expr, proof));
                    }
                }
                pending.extend(children);
            }
            let Some(&(last, ..)) = expected.last() else {
                continue;
            };
            let start = d.items.len();
            let mut emitted = Vec::new();
            for &parameter in parameters {
                let [_, segment, _] = r.parts(parameter, &K::DefinitionParameter)?;
                d.bind(segment, 0, true, &mut |_| Ok(None))?;
            }
            if d.scope
                .iter()
                .any(|(_, _, ty, guard)| *ty != Radix::Set || *guard != E::True)
            {
                return Err(invalid());
            }
            let arity = d.scope.len();
            let mut facts = Vec::new();
            for &clause in clauses {
                if r.kind(clause)? == &K::AlgorithmRequiresClause {
                    let [_, expr] = r.parts(clause, &K::AlgorithmRequiresClause)?;
                    facts.push(d.formula(expr)?);
                }
            }
            // A copy names its current input value. Rebinding it must not
            // change the meaning of earlier assumptions or assertions.
            for (position, &statement) in statements[..=last].iter().enumerate() {
                match (r.kind(statement)?, r.nodes(statement)?) {
                    (K::VariableDeclaration, [_, local, _]) => {
                        let [name, _, value] = r.parts(*local, &K::VariableBinding)?;
                        let (E::Var(v), Radix::Set) = d.term(value)? else {
                            return Err(invalid());
                        };
                        d.scope
                            .push((r.identifier(name)?.to_owned(), v, Radix::Set, E::True));
                    }
                    (K::AssignmentStatement, [place, _, value, _]) => {
                        let name = r.identifier(r.only(*place, &K::Lvalue)?)?;
                        let (E::Var(v), Radix::Set) = d.term(*value)? else {
                            return Err(invalid());
                        };
                        d.scope[arity..]
                            .iter_mut()
                            .find(|(n, ..)| n == name)
                            .ok_or_else(invalid)?
                            .1 = v;
                    }
                    (K::AssertStatement, [_, expr, by @ .., _]) => {
                        let citations = match by {
                            [] => vec![],
                            [by] => d.citations(*by, &[])?.0,
                            _ => return Err(invalid()),
                        };
                        let assertion = d.formula(*expr)?;
                        let mut goal = assertion.clone();
                        for fact in facts.iter().rev() {
                            goal = E::Implies(fact.clone().into(), goal.into());
                        }
                        for i in (0..arity).rev() {
                            goal = E::All(i, goal.into());
                        }
                        emitted.push(((position, statement, *expr, by), citations.clone()));
                        d.roots.push(Root::default());
                        d.items.push(DefinitionItem {
                            symbol: symbol.clone(),
                            kind: S::Assertion,
                            parameters: vec![],
                            assumption: E::True,
                            result_guard: E::True,
                            cases: vec![(E::True, goal)],
                            equals: false,
                            original: None,
                            citations,
                            properties: vec![],
                            correctness: [None, None],
                        });
                        facts.push(assertion);
                    }
                    _ => return Err("algorithms.unsupported_source_types".into()),
                }
            }
            check_assertion_rows(
                symbol,
                &expected,
                &emitted,
                &d.items[start..],
                arity,
                &facts,
            )?;
            continue;
        }
        let last = match content.last() {
            Some(&item) if r.kind(item)? == &K::VisibleItem => {
                Some(r.parts::<2>(item, &K::VisibleItem)?[1])
            }
            item => item.copied(),
        };
        if let Some(part) = last
            && r.kind(id)? == &K::DefinitionBlockItem
            && r.kind(part)? == &K::StructureDefinition
        {
            use crate::source_structure_semantics::SourceStructureSemanticsChecker;
            record = Some(part);
            let parameters = &content[..content.len() - 1];
            for &parameter in parameters {
                let [kw, segment, semi] = r.parts(parameter, &K::DefinitionParameter)?;
                r.tokens(&[(kw, "let"), (semi, ";")])?;
                let [_, be, ty] = r.parts(segment, &K::QualifiedVariableSegment)?;
                let set = r.only(r.only(ty, &K::TypeExpression)?, &K::TypeHead)?;
                r.tokens(&[(be, "be"), (set, "set")])?;
                BuiltinId::language_core(r.text(set)?)?;
            }
            d.site("structure", part);
            let [kw, pattern, where_kw, fields @ .., end, semi] = r.nodes(part)? else {
                return Err(invalid());
            };
            r.tokens(&[
                (*kw, "struct"),
                (*where_kw, "where"),
                (*end, "end"),
                (*semi, ";"),
            ])?;
            let name = r.identifier(
                *r.children(*pattern, &K::StructurePattern)?
                    .first()
                    .ok_or_else(invalid)?,
            )?;
            if fields.is_empty()
                || d.roots
                    .iter()
                    .any(|root| root.head == name || root.label == name)
            {
                return Err(invalid());
            }
            let range = r.range(part)?;
            let symbol = declaration_at(symbols, range)?.symbol().clone();
            for &field in fields {
                let [kw, member, arrow, ty, semi] = r.parts(field, &K::StructureField)?;
                r.tokens(&[(kw, "field"), (arrow, "->"), (semi, ";")])?;
                let parts = r.children(r.only(ty, &K::TypeExpression)?, &K::TypeHead)?;
                match parts.as_slice() {
                    [set] => {
                        r.tokens(&[(*set, "set")])?;
                        BuiltinId::language_core(r.text(*set)?)?;
                    }
                    [head, args] => {
                        let name = r.local_name(*head)?;
                        if !d
                            .roots
                            .iter()
                            .enumerate()
                            .any(|(i, root)| root.head == name && d.items[i].kind == S::Structure)
                        {
                            return Err(invalid());
                        }
                        let parts = r.children(*args, &K::TypeArguments)?;
                        let [open, actuals @ .., close] = parts.as_slice() else {
                            return Err(invalid());
                        };
                        r.tokens(&[(*open, "["), (*close, "]")])?;
                        r.separated(actuals)?;
                    }
                    _ => return Err(invalid()),
                }
                r.identifier(member)?;
            }
            let checked = SourceStructureSemanticsChecker::check_local_declaration(
                source,
                symbols,
                r.range(id)?,
                &symbol,
                parameters.len(),
            )
            .ok_or_else(invalid)?;
            if let Some(diagnostic) = checked.diagnostics().first() {
                if let Some(replay) = &mut d.location {
                    replay.stage = "structure";
                    replay.range = Some(diagnostic.source_range());
                }
                return Err(diagnostic.detail_key().into());
            }
            d.structures.insert(symbol.clone(), checked);
            // Preserve sequence indices without introducing a citable label.
            d.roots.push(Root {
                infix: false,
                label: String::new(),
                head: name.to_owned(),
                domains: vec![],
                order: None,
            });
            d.items.push(DefinitionItem {
                symbol,
                kind: S::Structure,
                parameters: vec![E::True; parameters.len()],
                assumption: E::True,
                result_guard: E::True,
                cases: vec![],
                equals: false,
                original: None,
                citations: vec![],
                properties: vec![],
                correctness: [None, None],
            });
            continue;
        }
        let mut parameters = vec![];
        let mut assumption = E::True;
        let mut owner = false;
        let mut correctness = None;
        for &part in content {
            d.site("definition", part);
            match r.kind(part)? {
                K::DefinitionParameter | K::RegistrationParameter => {
                    let [kw, segment, semi] = r.parts(part, r.kind(part)?)?;
                    r.tokens(&[(kw, "let"), (semi, ";")])?;
                    parameters.extend(
                        d.bind(segment, 0, true, &mut |_| Ok(None))?
                            .into_iter()
                            .map(|(_, g)| g),
                    );
                    owner = false;
                }
                K::AssumptionStatement if assumption == E::True => {
                    let [kw, prop, semi] = r.parts(part, &K::AssumptionStatement)?;
                    r.tokens(&[(kw, "assume"), (semi, ";")])?;
                    assumption = d.formula(r.only(prop, &K::Proposition)?)?;
                    owner = false;
                }
                K::PropertyClause | K::CorrectnessCondition => {
                    let item = d
                        .items
                        .last_mut()
                        .filter(|_| owner)
                        .ok_or("checker.definition.suffix")?;
                    let [kw, proof @ .., semi] = r.nodes(part)? else {
                        return Err(invalid());
                    };
                    r.tokens(&[(*semi, ";")])?;
                    let name = r.text(*kw)?.to_owned();
                    if r.kind(part)? == &K::PropertyClause {
                        if !proof.is_empty()
                            || item.kind != S::Functor
                            || !matches!(name.as_str(), "commutativity" | "idempotence")
                            || item.properties.contains(&name)
                            || d.roots
                                .last()
                                .is_none_or(|root| root.domains != [Radix::Set, Radix::Set])
                        {
                            return Err("checker.definition.property".into());
                        }
                        item.properties.push(name);
                    } else {
                        let order = match name.as_str() {
                            "existence" if item.kind == S::Functor && !item.equals => 0,
                            "uniqueness" if item.kind == S::Functor && !item.equals => 1,
                            "consistency" if item.cases.len() > 1 => 2,
                            _ => return Err("checker.definition.suffix".into()),
                        };
                        if !item.properties.is_empty() || correctness.is_some_and(|n| n >= order) {
                            return Err("checker.definition.suffix".into());
                        }
                        match proof {
                            [] => {}
                            [id] if order < 2 => d.correctness(*id, order)?,
                            _ => return Err("checker.definition.suffix".into()),
                        }
                        correctness = Some(order);
                    }
                }
                _ => {
                    let part = if r.kind(part)? == &K::VisibleItem {
                        let [_, declaration] = r.parts(part, &K::VisibleItem)?;
                        d.site("definition", declaration);
                        declaration
                    } else {
                        part
                    };
                    // Later items in this block share the enclosing bindings and assumption.
                    let prefix = d.header.clone();
                    d.item(part, symbols, &parameters, &assumption)?;
                    if let Some(header) = std::mem::replace(&mut d.header, prefix) {
                        headers.push(header);
                    }
                    owner = true;
                    correctness = None;
                }
            }
        }
    }
    // An import-only client can request the visible registration identities.
    // An imported call-only module can finish with no mathematical rows.
    if let Some(replay) = &mut d.location {
        replay.stage = "module";
        replay.range = None;
    }
    if d.items.len() == start
        && (!prelude || imports.is_none_or(BTreeSet::is_empty))
        && (prior.len() == first_algorithm
            || staged.is_none_or(|(g, _)| g.entry() == source.module()))
    {
        return Err("checker.definition.empty".into());
    }
    Ok(headers)
}

#[test]
fn uniqueness_alpha_tracks_binder_occurrences_on_both_sides() {
    use DefinitionExpr::*;
    let mut types: BTreeMap<_, _> = (1..=4).map(|i| (i, (Radix::Set, true))).collect();
    types.insert(5, (Radix::Object, true));
    types.insert(6, (Radix::Set, false));
    let check = |left: &E, right: &E, expected| {
        for (a, b) in [(left, right), (right, left)] {
            let mut pairs = vec![];
            assert_eq!(
                uniqueness_alpha(a, b, &types, &mut pairs),
                expected,
                "{a:?} {b:?}"
            );
            assert!(pairs.is_empty());
        }
    };
    let pair = |i, j, args| All(i, Exists(j, App(7, args).into()).into());
    let a = pair(1, 2, vec![Var(1), Var(2), Var(0)]);
    let b = pair(3, 4, vec![Var(3), Var(4), Var(0)]);
    let left = And(a.clone().into(), a.clone().into());
    let right = And(
        b.clone().into(),
        pair(4, 3, vec![Var(4), Var(3), Var(0)]).into(),
    );
    check(&left, &left, true);
    check(&right, &right, true);
    check(&left, &right, true);
    check(&a, &pair(3, 4, vec![Var(4), Var(3), Var(0)]), false);
    check(&a, &pair(3, 4, vec![Var(3), Var(4)]), false);
    for id in [3, 5, 6, 7] {
        // Repeated live ID, object, guarded set, or missing metadata.
        check(&pair(1, 2, vec![]), &pair(3, id, vec![]), false);
    }
    let bind = |v, body: E| Exists(v, body.into());
    // Even identical subtrees can disagree on whether a leaf is bound.
    let equal = Eq(Var(1).into(), Var(0).into());
    check(&bind(1, equal.clone()), &bind(2, equal), false);
    check(&bind(1, Var(1)), &All(2, Var(2).into()), false);
    check(
        &bind(1, App(7, vec![Var(1)])),
        &bind(2, App(8, vec![Var(2)])),
        false,
    );
    let unsupported = Enumeration([Var(0)].into());
    check(&bind(1, unsupported.clone()), &bind(2, unsupported), false);
}

#[test]
fn assertion_rows_require_exact_sites_and_obligations() {
    use mizar_resolve::resolved_ast::{
        FullyQualifiedName, LocalSymbolId, ResolvedArenaBuilder, ResolvedNode, SemanticOrigin,
    };
    use mizar_session::{
        BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, PackageId, SessionIdAllocator,
    };

    let module = ModuleId::new(PackageId::new("pkg"), ModulePath::new("data"));
    let owner = |name| {
        SymbolId::new(
            module.clone(),
            LocalSymbolId::new(name),
            FullyQualifiedName::new(name),
        )
    };
    let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        "17".repeat(32)
    ))
    .unwrap();
    let source_id = InMemorySessionIdAllocator::new()
        .next_source_id(snapshot)
        .unwrap();
    let mut arena = ResolvedArenaBuilder::new();
    let mut node = |kind, offset| {
        let anchor = SourceAnchor::Point { source_id, offset };
        let origin = SemanticOrigin::new(source_id, module.clone(), anchor, vec![]);
        arena.push(ResolvedNode::new(kind, vec![], origin)).unwrap()
    };
    let by = [node(K::JustificationClause, 4)];
    let first: AssertionSite = (
        0,
        node(K::AssertStatement, 0),
        node(K::FormulaExpression, 1),
        &by,
    );
    let second: AssertionSite = (
        1,
        node(K::AssertStatement, 8),
        node(K::FormulaExpression, 9),
        &[],
    );
    let expected = [first, second];
    let emitted = [(first, vec![0]), (second, vec![])];
    let claim = E::Eq(E::Var(0).into(), E::Var(0).into());
    let facts = [claim.clone(), claim.clone()];
    let check = |sites: &[_], rows: &[_]| {
        check_assertion_rows(&owner("one"), &expected, sites, rows, 1, &facts)
    };
    let row = |goal: E, citations| DefinitionItem {
        symbol: owner("one"),
        kind: S::Assertion,
        parameters: vec![],
        assumption: E::True,
        result_guard: E::True,
        cases: vec![(E::True, E::All(0, goal.into()))],
        equals: false,
        original: None,
        citations,
        properties: vec![],
        correctness: [None, None],
    };
    let initial = || row(claim.clone(), vec![0]);
    let later = || {
        row(
            E::Implies(claim.clone().into(), claim.clone().into()),
            vec![],
        )
    };
    check(&emitted, &[initial(), later()]).unwrap();
    assert!(check(&emitted[..1], &[initial()]).is_err());
    assert!(check(&emitted, &[initial(), initial()]).is_err());
    assert!(check(&emitted, &[later(), initial()]).is_err());
    let mut swapped = emitted.clone();
    swapped.reverse();
    assert!(check(&swapped, &[later(), initial()]).is_err());
    for wrong in [
        first,
        (0, second.1, first.2, &by),
        (1, second.1, first.2, &[]),
        (1, second.1, second.2, &by),
    ] {
        assert!(check(&[(first, vec![0]), (wrong, vec![])], &[initial(), later()]).is_err());
    }
    let mut foreign = later();
    foreign.symbol = owner("two");
    assert!(check(&emitted, &[initial(), foreign]).is_err());
    assert!(check(&emitted, &[row(E::True, vec![0]), later()]).is_err());
    assert!(check(&emitted, &[row(claim.clone(), vec![1]), later()]).is_err());
}

#[test]
fn bind_let_in_now_block() {
    use mizar_frontend::{
        lexical_env::{
            FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
            ResolvedImports,
        },
        orchestration::Frontend,
        parsing::MizarParserSeam,
        source::{FrontendSourceLoader, SourceUnitRequest},
    };
    use mizar_session::{
        BuildSnapshotId, DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath,
        PackageId, SourceInput, SourceOriginInput,
    };

    struct NoImports;
    impl LexicalSummaryProvider for NoImports {
        fn resolve_imports(
            &self,
            request: &LexicalEnvironmentRequest<'_>,
        ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
            assert!(request.import_stubs.is_empty());
            Ok(ResolvedImports {
                imports: vec![],
                summaries: vec![],
                diagnostics: vec![],
            })
        }
    }

    let root = std::env::temp_dir().join(format!("checker-now-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("src")).unwrap();
    let path = root.join("src/main.miz");
    let module = ModuleId::new(PackageId::new("shadow"), ModulePath::new("main"));
    for inner in ["x", "y"] {
        std::fs::write(
            &path,
            format!(
                "theorem Shadow: for x being object holds x = x
            proof let x be object;
              now let {inner} be set; thus {inner} = {inner}; end;
              thus x = x;
            end;"
            ),
        )
        .unwrap();
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
            NoImports,
            MizarParserSeam,
        )
        .run(
            SourceUnitRequest {
                snapshot: BuildSnapshotId::from_published_schema_str(&format!(
                    "mizar-session-build-snapshot-v1:{:064x}",
                    1
                ))
                .unwrap(),
                input: SourceInput {
                    package_id: module.package().clone(),
                    module_path: module.path().clone(),
                    normalized_path: mizar_session::normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2026"),
                    origin: SourceOriginInput::Disk { path: path.clone() },
                },
            },
            &InMemorySessionIdAllocator::new(),
        )
        .unwrap();
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let source = SurfaceResolvedArena::lower(&output.ast.unwrap(), &module).unwrap();
        // EN 4.6.2. Exercise the parsed declarations and uses at bind level.
        // Diffuse proof export is outside the definition proof profile.
        let r = Reader(&source);
        let block = source
            .arena()
            .iter()
            .find(|(_, n)| n.kind() == &K::ProofBlock)
            .unwrap()
            .0;
        let [_, outer, now, after, _] = r.parts(block, &K::ProofBlock).unwrap();
        let [_, local, inside, _, _] = r.parts(now, &K::NowStatement).unwrap();
        let segment = |id| r.parts::<3>(id, &K::LetStatement).unwrap()[1];
        let formula = |id| {
            r.only(
                r.parts::<3>(id, &K::ConclusionStatement).unwrap()[1],
                &K::Proposition,
            )
            .unwrap()
        };
        let mut d = Definitions::new(&source);
        d.bind(segment(outer), 0, true, &mut |_| Ok(None)).unwrap();
        let start = d.scope.len();
        d.bind(segment(local), start, true, &mut |_| Ok(None))
            .unwrap();
        assert_eq!(
            d.formula(formula(inside)).unwrap(),
            E::Eq(E::Var(1).into(), E::Var(1).into())
        );
        // The very same name is now local, so another declaration must fail.
        assert_eq!(
            d.bind(segment(local), start, true, &mut |_| Ok(None))
                .unwrap_err(),
            invalid()
        );
        d.scope.truncate(start);
        assert_eq!(
            d.formula(formula(after)).unwrap(),
            E::Eq(E::Var(0).into(), E::Var(0).into())
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(test)]
mod interface_locations {
    use super::quantified_groups::load_with_laws;
    use super::*;

    const CALLER: &str = "import .laws as L; definition let y be set;
        pred ClientRule: client(y) means L.probe(y); end;";
    const LAWS: &str = "definition mode ParcelDef: Parcel is set; end;
        definition let x be set; pred ProbeRule: probe(x) means x = x; end;";
    const UNSUPPORTED: &str = "subset.source.unsupported_or_inconsistent";

    fn refusal(
        caller: &str,
        laws: &str,
        reason: &str,
        (module, stage, span, declaration): (&str, &str, &str, Option<&str>),
    ) {
        let graph = load_with_laws(caller, laws).unwrap();
        let mut site = None;
        let error =
            check_definition_interfaces_with_location(&graph, |owner, decl, step, range| {
                site = Some((owner, decl, step, range.unwrap()));
            })
            .unwrap_err();
        assert_eq!(error, reason);
        assert_eq!(check_definition_interfaces(&graph).unwrap_err(), reason);
        let (owner, decl, step, range) = site.unwrap();
        assert_eq!((owner.path().as_str(), step), (module, stage));
        let source = graph.source(owner).unwrap().0;
        let text = if module == "client" { caller } else { laws };
        assert_eq!(source.source_context().unwrap().source_text.as_ref(), text);
        assert_eq!(range.source_id, source.source_id());
        assert_eq!(range.start, text.find(span).unwrap());
        assert_eq!(&text[range.start..range.end], span);
        let original = decl.map(|entry| {
            assert_eq!(entry.symbol().module(), owner);
            let SourceAnchor::Range(r) = entry.origin().anchor() else {
                panic!()
            };
            assert_eq!(r.source_id, range.source_id);
            &text[r.start..r.end]
        });
        assert_eq!(original, declaration);
    }

    #[test]
    fn imported_unsupported_formula() {
        let decl = "pred ProbeRule: probe(x) means x = x & contradiction;";
        let laws = format!(":: 数学 🧭\ndefinition let x be set; {decl} end;");
        refusal(
            CALLER,
            &laws,
            UNSUPPORTED,
            ("laws", "formula", "contradiction", Some(decl)),
        );
    }

    #[test]
    fn private_producer_failure_precedes_client() {
        let decl = "pred HiddenRule: hidden(t) means not (contradiction);";
        let laws = format!("{LAWS}\n:: 内部\ndefinition let t be set; private {decl} end;");
        refusal(
            CALLER,
            &laws,
            UNSUPPORTED,
            ("laws", "formula", "contradiction", Some(decl)),
        );
    }

    #[test]
    fn caller_term_after_mode_lookup() {
        // Parcel fails the structure lookup and succeeds as a mode.
        let decl = "pred UseRule: uses(y) means L.probe(y) & y = 0;";
        let caller =
            format!("import .laws as L; :: 利用側 🐦\ndefinition let y be Parcel; {decl} end;");
        refusal(
            &caller,
            LAWS,
            UNSUPPORTED,
            ("client", "term", "0", Some(decl)),
        );
    }

    #[test]
    fn caller_operand_preserves_reason() {
        let decl = "pred ClientRule: client(y) means L.probe(y);";
        let caller = CALLER.replace("be set", "be object");
        refusal(
            &caller,
            LAWS,
            "checker.definition.operand_type",
            ("client", "formula", "L.probe(y)", Some(decl)),
        );
    }

    #[test]
    fn conflicting_loci_use_whole_declaration() {
        let decl = "pred SwapRule: swapped(b,a) means a = b;";
        let caller = format!(
            "import .laws; definition let a,b be set;
            pred FirstRule: first(a,b) means a = b; {decl} end;"
        );
        refusal(
            &caller,
            LAWS,
            "checker.definition.loci",
            ("client", "definition", decl, Some(decl)),
        );
    }

    #[test]
    fn exported_context_uses_producer_origin() {
        let decl = "theorem Dawn: for a being set holds a = a;";
        let laws = format!("{LAWS}\n:: 原文\n{decl}");
        refusal(
            CALLER,
            &laws,
            "unsupported definition context",
            ("laws", "imports", decl, Some(decl)),
        );
    }

    #[test]
    fn empty_caller_has_no_declaration() {
        let caller = ":: 空\nimport .laws;\n";
        refusal(
            caller,
            LAWS,
            "checker.definition.empty",
            ("client", "module", caller, None),
        );
    }

    #[test]
    fn successful_mode_lookup_keeps_interfaces() {
        let caller = CALLER.replace("be set", "be Parcel");
        let graph = load_with_laws(&caller, LAWS).unwrap();
        let rows = check_definition_interfaces_with_location(&graph, |_, _, _, _| {
            panic!("lookup probe escaped")
        })
        .unwrap();
        let normal = check_definition_interfaces(&graph).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(normal.len(), rows.len());
        for ((item, header), (expected, original)) in rows.iter().zip(normal) {
            assert_eq!(item.symbol, expected.symbol);
            assert_eq!(item.cases, expected.cases);
            assert_eq!(header, &original);
        }
        assert_eq!(rows[2].1, ["let:set", "predicate", "client", "ClientRule"]);
        assert_eq!(rows[2].0.parameters, [E::App(0, vec![E::Var(0)])]);
        assert_eq!(rows[2].0.cases, [(E::True, E::App(1, vec![E::Var(0)]))]);
    }
}

#[cfg(test)]
mod comparative_predicates {
    use super::quantified_groups::load_with_laws;
    use super::*;
    use DefinitionExpr::*;
    use mizar_resolve::imports::ModuleResolver;

    const CYCLE: &str = "definition let a,b,c,d,e be set;
        pred CycleLaw: orbit(a,b,e,c,d) means c in e; end;";
    const CLIENT: &str = "import .laws as Rings;
        definition let p,q,r,s,t be set;
        pred VisitLaw: visit(p,q,r,s,t) means Rings.orbit(p,q,r,s,t); end;";
    const TILT: &str = "definition let a,b be set; pred TiltLaw: b tilts a means a in b; end;";

    fn compare(graph: &ModuleResolver) -> DefinitionSequence<'_> {
        check_comparative_predicates_with_location(graph, |_, _, _, _| panic!()).unwrap()
    }

    #[test]
    fn grouped_cycle_preserves_written_source() {
        let graph = load_with_laws(CLIENT, CYCLE).unwrap();
        assert_eq!(
            check_imported_definitions(&graph).unwrap_err(),
            "checker.definition.loci"
        );
        assert_eq!(
            check_definition_interfaces(&graph).unwrap_err(),
            "checker.definition.loci"
        );
        let mut site = None;
        let error = check_imported_definitions_with_location(&graph, |module, _, stage, _| {
            site = Some((module.path().as_str(), stage));
        });
        assert_eq!(error.unwrap_err(), "checker.definition.loci");
        assert_eq!(site, Some(("laws", "definition")));
        let seq = compare(&graph);
        let [law, client] = seq.items() else { panic!() };
        assert_eq!(law.cases, [(True, Member(Var(2).into(), Var(4).into()))]);
        assert_eq!(
            client.cases,
            [(True, App(0, vec![Var(0), Var(1), Var(3), Var(4), Var(2)]))]
        );
        let (original, symbols) = graph.source(law.symbol.module()).unwrap();
        assert_eq!(
            check_source_definitions(original, symbols).unwrap_err(),
            "checker.definition.loci"
        );
        let r = Reader(original);
        let pattern = r.nodes(graph.declaration(&law.symbol).unwrap()).unwrap()[3];
        let range = r.range(pattern).unwrap();
        assert_eq!(&CYCLE[range.start..range.end], "orbit(a,b,e,c,d)");
    }

    #[test]
    fn identity_keeps_ordinary_application() {
        let laws = CYCLE.replace("a,b,e,c,d", "a,b,c,d,e");
        let graph = load_with_laws(CLIENT, &laws).unwrap();
        let ordinary = check_imported_definitions(&graph).unwrap();
        let seq = compare(&graph);
        assert_eq!(seq.items()[1].cases, ordinary.items()[1].cases);
        assert_eq!(
            seq.items()[1].cases,
            [(True, App(0, vec![Var(0), Var(1), Var(2), Var(3), Var(4)]))]
        );
    }

    #[test]
    fn infix_swap_and_repeated_actuals() {
        let client = "import .laws; definition let u,v be set;
            pred LinkLaw: link(u,v) means u tilts v & v tilts v; end;";
        let graph = load_with_laws(client, TILT).unwrap();
        let seq = compare(&graph);
        assert_eq!(
            seq.items()[0].cases,
            [(True, Member(Var(0).into(), Var(1).into()))]
        );
        let left = App(0, vec![Var(1), Var(0)]);
        let right = App(0, vec![Var(1), Var(1)]);
        assert_eq!(
            seq.items()[1].cases,
            [(True, And(left.into(), right.into()))]
        );
    }

    #[test]
    fn separate_roots_and_shadowed_actual() {
        let client = "import .laws as Rings; definition let a,b,c,d,e be set;
            pred LocalLaw: twist(a,b,d,e,c) means d in c;
            pred BothLaw: both(a,b,c,d,e) means
            (for c being set holds Rings.orbit(a,b,c,d,e)) & twist(a,b,c,d,e); end;";
        for name in ["c", "fresh"] {
            let text = client
                .replace("for c", &format!("for {name}"))
                .replace("orbit(a,b,c", &format!("orbit(a,b,{name}"));
            let graph = load_with_laws(&text, CYCLE).unwrap();
            let seq = compare(&graph);
            let [imported, local, both] = seq.items() else {
                panic!()
            };
            assert_ne!(imported.symbol.module(), local.symbol.module());
            let [(True, And(left, right))] = both.cases.as_slice() else {
                panic!()
            };
            let All(v, inner) = left.as_ref() else {
                panic!()
            };
            assert!(*v >= seq.source().arena().len());
            assert_eq!(
                **inner,
                App(0, vec![Var(0), Var(1), Var(3), Var(4), Var(*v)])
            );
            assert_eq!(
                **right,
                App(1, vec![Var(0), Var(1), Var(4), Var(2), Var(3)])
            );
        }
    }

    #[test]
    fn declared_guards_and_typed_actuals() {
        let laws = "definition let a be set; mode FiberLaw: Fiber of a is set; end;
            definition let a be set; let b be Fiber of a; let c be object;
            assume c in b; pred FiberTest: encloses(c,a,b) means b in a; end;";
        let client = "import .laws as F; definition let u be object; let v,w be set;
            pred UseFiber: check_fiber(u,v,w) means F.encloses(u,v,w); end;";
        let graph = load_with_laws(client, laws).unwrap();
        let seq = compare(&graph);
        let [_, law, use_site] = seq.items() else {
            panic!()
        };
        assert_eq!(law.parameters, [True, App(0, vec![Var(0), Var(1)]), True]);
        assert_eq!(law.assumption, Member(Var(2).into(), Var(1).into()));
        assert_eq!(
            use_site.cases,
            [(True, App(1, vec![Var(1), Var(2), Var(0)]))]
        );
        let wrong = client.replace("encloses(u,v,w)", "encloses(v,u,w)");
        refusal(
            &wrong,
            laws,
            "checker.definition.operand_type",
            "client",
            "formula",
            "F.encloses(v,u,w)",
        );
    }

    fn refusal(client: &str, laws: &str, error: &str, path: &str, step: &str, span: &str) {
        let graph = load_with_laws(client, laws).unwrap();
        let mut site = None;
        let result = check_comparative_predicates_with_location(&graph, |m, s, stage, range| {
            site = Some((m, s.unwrap(), stage, range.unwrap()));
        });
        assert_eq!(result.unwrap_err(), error);
        let (module, symbol, stage, range) = site.unwrap();
        assert_eq!((module.path().as_str(), stage), (path, step));
        assert_eq!(symbol.symbol().module(), module);
        let source = graph.source(module).unwrap().0;
        let text = if path == "laws" { laws } else { client };
        assert_eq!(source.source_id(), range.source_id);
        assert_eq!(&text[range.start..range.end], span);
        let declaration = Reader(source)
            .range(graph.declaration(symbol.symbol()).unwrap())
            .unwrap();
        assert_eq!(symbol.origin().anchor(), &SourceAnchor::Range(declaration));
        assert!(declaration.start <= range.start && range.end <= declaration.end);
        if step == "locus" {
            assert_eq!(range.start, text.rfind(span).unwrap());
        }
    }

    #[test]
    fn malformed_patterns_point_to_original_source() {
        for (pattern, locus) in [
            ("orbit(a,b,e,c)", None),
            ("orbit(a,b,e,c,b)", Some("b")),
            ("orbit(a,b,e,c,p)", Some("p")),
        ] {
            let decl = format!("pred CycleLaw: {pattern} means c in e;");
            let laws = format!(":: 原文 🪐\ndefinition let a,b,c,d,e be set; {decl} end;");
            refusal(
                CLIENT,
                &laws,
                "checker.definition.loci",
                "laws",
                if locus.is_some() {
                    "locus"
                } else {
                    "definition"
                },
                locus.unwrap_or(&decl),
            );
        }
    }

    #[test]
    fn hidden_alias_and_ambiguous_head() {
        refusal(
            &CLIENT.replace("p,", "Rings,"),
            CYCLE,
            "checker.definition.hidden_qualifier",
            "client",
            "formula",
            "Rings.orbit(Rings,q,r,s,t)",
        );
        // An imported spelling lexes as a user symbol. Infix declarations
        // admit that token and reach the comparison of visible roots.
        let client = "import .laws; definition let p,q be set;
            pred RivalLaw: p tilts q means p in q;
            pred AmbLaw: unsure(p,q) means p tilts q; end;";
        refusal(
            client,
            TILT,
            "checker.definition.ambiguous",
            "client",
            "formula",
            "p tilts q",
        );
    }

    #[test]
    fn non_predicate_permutation_is_out_of_scope() {
        let decl = "func PickLaw: pick(y,x) -> set equals x;";
        let client = format!("import .laws; definition let x,y be set; {decl} end;");
        refusal(
            &client,
            CYCLE,
            "checker.definition.loci",
            "client",
            "definition",
            decl,
        );
    }

    #[test]
    fn structure_formals_stay_outside_comparison() {
        let decl = "pred KeepLaw: keeps(k,j) means j = j;";
        let client = format!(
            "import .laws; definition struct Cage where field grain -> set; end; end;
            definition let j be set; let k be Cage; {decl} end;"
        );
        refusal(
            &client,
            CYCLE,
            "unsupported definition context",
            "client",
            "definition",
            decl,
        );
    }

    const LEDGER: &str = "definition struct Ledger where
        field key -> set; field total -> set; end; end;
        definition let a be set; mode BandLaw: Band of a is set; end;
        definition let a be set; let b be Band of a; let l be Ledger;
        pred BalanceLaw: balances(l,a,b) means l.total = b & l.key = a; end;";

    #[test]
    fn structure_comparison_preserves_guards_and_both_calls() {
        let client = "import .laws as Audit;
            definition let x,y be set; let p,q be Ledger;
            pred CompareLaw: compare_ledgers(q,x,p,y) means
            Audit.balances(p,x,y) & Audit.balances(q,y,x); end;";
        let graph = load_with_laws(client, LEDGER).unwrap();
        assert_eq!(
            check_comparative_predicates_with_location(&graph, |_, _, _, _| {}).unwrap_err(),
            "unsupported definition context"
        );
        assert_eq!(
            check_imported_definitions(&graph).unwrap_err(),
            "checker.definition.loci"
        );
        let seq =
            check_comparative_structure_predicates_with_location(&graph, |_, _, _, _| {}).unwrap();
        let [ledger, _, law, caller] = seq.items() else {
            panic!()
        };
        assert_eq!(ledger.symbol.module(), law.symbol.module());
        assert_ne!(law.symbol.module(), caller.symbol.module());
        assert_eq!(
            law.parameters,
            [True, App(1, vec![Var(0), Var(1)]), App(0, vec![Var(2)])]
        );
        let field = |i| Select(0, vec![], i, Var(2).into());
        let body = And(
            Eq(field(1).into(), Var(1).into()).into(),
            Eq(field(0).into(), Var(0).into()).into(),
        );
        assert_eq!(law.cases, [(True, body)]);
        assert_eq!(
            caller.parameters,
            [True, True, App(0, vec![Var(2)]), App(0, vec![Var(3)])]
        );
        let calls = And(
            App(2, vec![Var(0), Var(1), Var(2)]).into(),
            App(2, vec![Var(1), Var(0), Var(3)]).into(),
        );
        assert_eq!(caller.cases, [(True, calls)]);
    }

    #[test]
    fn structure_comparison_infix_keeps_equal_typed_occurrences() {
        let laws = "definition struct Tray where field slot -> set; end; end;
            definition let a,b be Tray;
            pred TrayLaw: b trails a means a.slot in b.slot; end;";
        let client = "import .laws; definition let u,v be Tray;
            pred TrackLaw: track(v,u) means u trails v & v trails v; end;";
        let graph = load_with_laws(client, laws).unwrap();
        let seq =
            check_comparative_structure_predicates_with_location(&graph, |_, _, _, _| {}).unwrap();
        let first = App(1, vec![Var(1), Var(0)]);
        let second = App(1, vec![Var(1), Var(1)]);
        assert_eq!(
            seq.items()[2].cases,
            [(True, And(first.into(), second.into()))]
        );
    }

    #[test]
    fn structure_comparison_checks_each_typed_operand() {
        for call in [
            "Audit.balances(r,x,y)",
            "Audit.balances(p,x,p)",
            "Audit.balances(x,p,y)",
        ] {
            let client = format!(
                "import .laws as Audit;
                definition struct Replica where field key -> set; field total -> set; end; end;
                definition let p be Ledger; let r be Replica; let x,y be set;
                pred MatchLaw: matches(r,y,p,x) means Audit.balances(p,x,y) & {call}; end;"
            );
            let graph = load_with_laws(&client, LEDGER).unwrap();
            let mut site = None;
            let result = check_comparative_structure_predicates_with_location(
                &graph,
                |module, symbol, stage, range| {
                    assert_eq!(module, graph.entry());
                    assert_eq!(symbol.unwrap().symbol().module(), module);
                    let r = range.unwrap();
                    site = Some((stage, &client[r.start..r.end]));
                },
            );
            assert_eq!(result.unwrap_err(), "checker.definition.operand_type");
            assert_eq!(site, Some(("formula", call)));
        }
    }

    #[test]
    fn structure_comparison_requires_bijection_and_plain_owner() {
        for (laws, error, step) in [
            (
                LEDGER.replace("balances(l,a,b)", "balances(l,a,l)"),
                "checker.definition.loci",
                "locus",
            ),
            (
                LEDGER.replace("balances(l,a,b)", "balances(a,b)"),
                "checker.definition.loci",
                "definition",
            ),
            (
                LEDGER.replace("l.total", "l.absent"),
                "checker.definition.unknown",
                "definition",
            ),
        ] {
            let graph = load_with_laws("import .laws;", &laws).unwrap();
            let mut site = None;
            let result = check_comparative_structure_predicates_with_location(
                &graph,
                |module, _, stage, _| site = Some((module.path().as_str(), stage)),
            );
            assert_eq!(result.unwrap_err(), error);
            assert_eq!(site, Some(("laws", step)));
        }
    }

    #[test]
    fn structure_comparison_public_indices_stop_at_interface() {
        let laws = "definition let i be set; struct BinderBox[i] where field pin -> set; end; end;
              definition let i be set; let h be BinderBox[i];
              pred PinLaw: pins(h,i) means h.pin = i; end;";
        assert_eq!(
            load_with_laws("import .laws;", laws).err().as_deref(),
            Some("declaration.unsupported-interface")
        );
    }

    #[test]
    fn structure_comparison_private_indices_stop_at_original_owner() {
        let decl = "struct Rack[n] where field tag -> set; end;";
        let laws = format!(
            "definition let n be set; private {decl} end;
             definition let n be set; let r be Rack[n];
             private pred TagLaw: tagged(r,n) means r.tag = n; end;
             definition let x,y be set; pred LinkLaw: links(x,y) means x in y; end;"
        );
        let client = "import .laws as Store; definition let u,v be set;
            pred ViewLaw: views(u,v) means Store.links(u,v); end;";
        let graph = load_with_laws(client, &laws).unwrap();
        let mut site = None;
        let result = check_comparative_structure_predicates_with_location(
            &graph,
            |module, symbol, stage, range| {
                let r = range.unwrap();
                assert_eq!(symbol.unwrap().symbol().module(), module);
                assert_eq!(r.source_id, graph.source(module).unwrap().0.source_id());
                site = Some((module.path().as_str(), stage, &laws[r.start..r.end]));
            },
        );
        assert_eq!(
            result.unwrap_err(),
            "subset.source.unsupported_or_inconsistent"
        );
        assert_eq!(site, Some(("laws", "structure", decl)));
    }

    #[test]
    fn root_requires_original_owner_source_and_inverse() {
        let laws = format!(
            "{CYCLE} definition let a,b,c,d,e be set;
            pred OtherLaw: other(a,b,e,c,d) means e in c; end;"
        );
        let graph = load_with_laws(CLIENT, &laws).unwrap();
        let origin = compare(&graph).items()[0].symbol.clone();
        let (source, symbols) = graph.source(origin.module()).unwrap();
        let mut d = Definitions::new(source);
        d.comparison = Some(&graph);
        read_definitions(&mut d, symbols, None, &[], None, &mut vec![]).unwrap();
        let call = |d: &Definitions<'_, '_>| {
            let args = (0..5).map(|v| (Var(v), Radix::Set)).collect();
            d.predicate_call(("orbit", None), args, false)
        };
        let expected = App(0, vec![Var(0), Var(1), Var(3), Var(4), Var(2)]);
        assert_eq!(call(&d).unwrap(), expected);
        let mut order = d.roots[0].order.take().unwrap();
        assert_eq!(order.owner, origin);
        assert_eq!(order.written_to_declared, [0, 1, 4, 2, 3]);
        assert_eq!(order.declared_to_written, [0, 1, 3, 4, 2]);
        assert_eq!(call(&d).unwrap_err(), "checker.definition.loci");
        d.roots[0].order = d.roots[1].order.take();
        assert_eq!(call(&d).unwrap_err(), "checker.definition.loci");
        order.source = graph.source(graph.entry()).unwrap().0.source_id();
        d.roots[0].order = Some(order);
        assert_eq!(call(&d).unwrap_err(), "checker.definition.loci");
        let order = d.roots[0].order.as_mut().unwrap();
        order.source = source.source_id();
        order.declared_to_written.swap(2, 3);
        assert_eq!(call(&d).unwrap_err(), "checker.definition.loci");
    }
}

#[cfg(test)]
mod declaration_only {
    use super::quantified_groups::load_with_laws;
    use super::*;
    use mizar_resolve::imports::ModuleResolver;

    const LAWS: &str = ":: 測量
        definition struct Beacon where field east -> set; field west -> set; end; end;
        definition struct Chart where field scale -> set; end; end;
        definition struct Sail where field area -> set; end; end;
        definition struct Mast where field height -> set; end; end;
        definition struct Hull where field depth -> set; end; end;
        theorem Unrelated: for z being set holds z = z by Absent;
        definition let a,b be Beacon; let c be Chart; let d be Sail;
        let e be Mast; let f be Hull; let g,h,i,j,k,l,m,n,o be set;
        pred SurveyLaw: survey(a,c,d,b,e,f,g,h,i,j,k,l,m,n,o) means a.east = g; end;
        definition let p,q be Beacon; let r be Chart; let s be Mast; let t be Hull; let u be Sail;
        let v,w,x,y,z,h,i,j,k be set;
        pred TraceLaw: trace_path(p,q,r,s,t,u,v,w,x,y,z,h,i,j,k) means
        survey(p,r,u,q,s,t,v,w,x,y,z,h,i,j,k) &
        survey(q,r,u,p,s,t,p.west,w,x,y,z,h,i,j,k); end;";
    const CLIENT: &str = "import .laws as Coast;
        theorem Offshore: for a,b being Beacon, c being Chart,
        x being Sail, y being Mast, z being Hull, d being set st
        Coast.survey(a,c,x,b,y,z,d,d,d,d,d,d,d,d,d) holds d = d by Unavailable;";

    fn occurrence<'a>(
        graph: &'a ModuleResolver,
        module: &str,
        text: &str,
    ) -> (&'a SymbolId, SourceRange) {
        let id = graph
            .import_views()
            .iter()
            .find(|v| v.module().path().as_str() == module)
            .unwrap()
            .module();
        let (src, env) = graph.source(id).unwrap();
        let start = src
            .source_context()
            .unwrap()
            .source_text
            .find(text)
            .unwrap();
        let range = SourceRange {
            source_id: src.source_id(),
            start,
            end: start + text.len(),
        };
        let symbol = env
            .symbols()
            .iter()
            .find(|e| {
                matches!(e.origin().anchor(), SourceAnchor::Range(span)
                if span.start <= start && range.end <= span.end)
            })
            .unwrap();
        (symbol.symbol(), range)
    }

    fn refusal(
        graph: &ModuleResolver,
        calls: &[(&SymbolId, SourceRange)],
        reason: &str,
        stage: &str,
    ) -> SourceRange {
        let (law, _) = occurrence(graph, "laws", "pred SurveyLaw");
        let mut failure = None;
        let result = compare_predicate_declaration(graph, law, calls, |module, _, step, range| {
            let source = graph.source(module).unwrap().0;
            assert_eq!(range.unwrap().source_id, source.source_id());
            assert_eq!(step, stage);
            failure = range;
        });
        assert_eq!(result.unwrap_err(), reason);
        failure.unwrap()
    }

    #[test]
    fn mixed_intake_keeps_structure_identity_and_set_projection() {
        use mizar_resolve::imports::{ComparisonModule, compare_original_predicate_owner};
        use mizar_session::{TextRange, hash_text};
        let laws = ":: 目録
            definition struct Bin where field contents -> set; end; end;
            definition struct CopyBin where field contents -> set; end; end;
            definition let b be Bin; func ReadBin: readBin(b) -> set equals b.contents; end;
            definition let a be Bin; let x be set;
              pred BinLaw: stores(a,x) means readBin(a) = x; end;";
        let client = ":: 照合\nimport .laws as Shelf;
            theorem MatchBin: for p being Bin, q being CopyBin holds
              stores(p,p.contents) & stores(p,p) & stores(q,p.contents) by Unchecked;";
        let graph = load_with_laws(client, laws).unwrap();
        let (law, pattern) = occurrence(&graph, "laws", "stores(a,x)");
        let calls = [
            "stores(p,p.contents)",
            "stores(p,p)",
            "stores(q,p.contents)",
        ]
        .map(|site| occurrence(&graph, "client", site));
        let tree = "0123456789abcdef0123456789abcdef01234567";
        let clause = client.find(".laws as Shelf").unwrap();
        let modules = [
            ComparisonModule {
                path: "client.miz",
                tree,
                text_hash: hash_text(client),
                imports: &[(
                    TextRange::new(clause, clause + ".laws as Shelf".len()),
                    ".laws",
                    Some("Shelf"),
                    "laws.miz",
                )],
            },
            ComparisonModule {
                path: "laws.miz",
                tree,
                text_hash: hash_text(laws),
                imports: &[],
            },
        ];
        compare_original_predicate_owner(
            tree,
            &BTreeMap::from([
                ("client.miz", (calls[0].1.source_id, client)),
                ("laws.miz", (pattern.source_id, laws)),
            ]),
            &modules,
            (
                "laws.miz",
                "BinLaw",
                TextRange::new(pattern.start, pattern.end),
            ),
            &calls.map(|(_, r)| ("client.miz", TextRange::new(r.start, r.end))),
        )
        .unwrap();

        let row =
            compare_predicate_declaration(&graph, law, &calls[..1], |_, _, _, _| panic!()).unwrap();
        let bin = occurrence(&graph, "laws", "struct Bin").0;
        assert_eq!(row.binders[0].1, Some(bin));
        assert_eq!(row.binders[1].1, None);
        let (owner, index, field) = row.calls[0].arguments[1].field.unwrap();
        assert_eq!((owner, index), (bin, 0));
        assert_eq!(field.source_id, pattern.source_id);
        assert_eq!(&laws[field.start..field.end], "field contents -> set;");
        for (call, prefix) in [(calls[1], "stores(p,"), (calls[2], "stores(")] {
            let start = call.1.start + prefix.len();
            let mut site = None;
            let result =
                compare_predicate_declaration(&graph, law, &[call], |_, _, stage, range| {
                    site = Some((stage, range.unwrap()));
                });
            assert_eq!(result.unwrap_err(), "checker.definition.operand_type");
            assert_eq!(
                site,
                Some((
                    "operand",
                    SourceRange {
                        start,
                        end: start + 1,
                        ..call.1
                    }
                ))
            );
        }
    }

    #[test]
    fn reject_wrong_radix_and_wrong_owner_at_actual() {
        for (from, to, bad) in [
            ("z,d,", "z,x,", "x"),
            ("a,c,x", "a,x,x", "x"),
            ("z,d,", "z,a.deep,", "a.deep"),
        ] {
            let call = REMOTE.replace(from, to);
            let graph = load_with_laws(&CLIENT.replace(REMOTE, &call), LAWS).unwrap();
            let site = occurrence(&graph, "client", &call);
            let error = if bad == "a.deep" {
                "checker.definition.unknown"
            } else {
                "checker.definition.operand_type"
            };
            let at = refusal(&graph, &[site], error, "operand");
            let start = site.1.start + call.find(to).unwrap() + 2;
            assert_eq!(
                at,
                SourceRange {
                    start,
                    end: start + bad.len(),
                    ..site.1
                }
            );
        }
    }

    #[test]
    fn reject_nested_field_at_original_type() {
        let laws = format!("{LAWS} definition struct Pouch where field cargo -> Beacon; end; end;");
        let call = REMOTE.replace("z,d,", "z,p.cargo,");
        let client = CLIENT
            .replace("d being set", "p being Pouch, d being set")
            .replace(REMOTE, &call);
        let graph = load_with_laws(&client, &laws).unwrap();
        let at = refusal(
            &graph,
            &[occurrence(&graph, "client", &call)],
            "checker.definition.unsupported_field",
            "field",
        );
        let (pouch, _) = occurrence(&graph, "laws", "struct Pouch");
        assert_eq!(
            at.source_id,
            graph.source(pouch.module()).unwrap().0.source_id()
        );
        assert_eq!(at.start, laws.rfind("Beacon").unwrap());
        assert_eq!(&laws[at.start..at.end], "Beacon");
    }

    #[test]
    fn reject_hidden_qualifier_and_different_local_owner() {
        let shadow = CLIENT.replace("d being set", "Coast,d being set");
        let graph = load_with_laws(&shadow, LAWS).unwrap();
        let site = occurrence(&graph, "client", REMOTE);
        assert_eq!(
            refusal(&graph, &[site], "checker.definition.unknown", "call"),
            site.1
        );

        let local = CLIENT
            .replace(
                "theorem Offshore",
                "definition let k be set; pred Rival: survey(k) means k = k; end; theorem Offshore",
            )
            .replace("Coast.survey", "survey");
        let graph = load_with_laws(&local, LAWS).unwrap();
        let site = occurrence(&graph, "client", REMOTE.strip_prefix("Coast.").unwrap());
        assert_eq!(
            refusal(&graph, &[site], "checker.definition.ambiguous", "call"),
            site.1
        );
    }

    #[test]
    fn reject_proof_partial_and_foreign_sites() {
        let client = format!(
            "import .laws as Coast; theorem Inland: for d being set holds d = d
            proof let d be set; thus {REMOTE} by Missing; end;"
        );
        let graph = load_with_laws(&client, LAWS).unwrap();
        let proof = occurrence(&graph, "client", REMOTE);
        let (caller, call) = occurrence(&graph, "laws", "survey(p,r,u,q,s,t,v,w,x,y,z,h,i,j,k)");
        for site in [
            proof,
            (
                caller,
                SourceRange {
                    end: call.end - 1,
                    ..call
                },
            ),
            (caller, proof.1),
            (occurrence(&graph, "laws", "pred SurveyLaw").0, call),
        ] {
            refusal(&graph, &[site], &invalid(), "call");
        }
    }

    #[test]
    fn reject_non_bijective_pattern_without_reading_body() {
        for (to, expected) in [("m,n,a", "a"), ("m,n", "pred SurveyLaw:")] {
            let laws = LAWS.replacen("m,n,o) means", &format!("{to}) means"), 1);
            let graph = load_with_laws("import .laws;", &laws).unwrap();
            let range = refusal(&graph, &[], "checker.definition.loci", "locus");
            assert!(laws[range.start..range.end].starts_with(expected));
            if expected == "a" {
                assert_eq!(range.start, laws.find("a) means").unwrap());
            }
        }
    }

    const REMOTE: &str = "Coast.survey(a,c,x,b,y,z,d,d,d,d,d,d,d,d,d)";

    #[test]
    fn mixed_graph_three_selected_calls() {
        let graph = load_with_laws(CLIENT, LAWS).unwrap();
        let (law, _) = occurrence(&graph, "laws", "pred SurveyLaw");
        let calls = [
            occurrence(&graph, "laws", "survey(p,r,u,q,s,t,v,w,x,y,z,h,i,j,k)"),
            occurrence(&graph, "laws", "survey(q,r,u,p,s,t,p.west,w,x,y,z,h,i,j,k)"),
            occurrence(&graph, "client", REMOTE),
        ];
        let row = compare_predicate_declaration(&graph, law, &calls, |m, _, stage, range| {
            panic!("{m:?} {stage} {range:?}")
        })
        .unwrap();
        assert_eq!(row.predicate, law);
        assert_eq!(row.visibility, mizar_resolve::env::Visibility::Public);
        assert_eq!(
            &LAWS[row.range.start..row.range.end],
            "pred SurveyLaw: survey(a,c,d,b,e,f,g,h,i,j,k,l,m,n,o) means a.east = g;"
        );
        assert_eq!(
            row.written_to_declared,
            [0, 2, 3, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
        );
        let names = row
            .binders
            .iter()
            .map(|(span, _)| &LAWS[span.start..span.end])
            .collect::<String>();
        assert_eq!(names, "abcdefghijklmno");
        let beacon = occurrence(&graph, "laws", "struct Beacon").0;
        for (slot, name) in ["Beacon", "Beacon", "Chart", "Sail", "Mast", "Hull"]
            .iter()
            .enumerate()
        {
            assert_eq!(
                row.binders[slot].1,
                Some(occurrence(&graph, "laws", &format!("struct {name}")).0)
            );
        }
        assert!(row.binders[6..].iter().all(|(_, ty)| ty.is_none()));
        assert_eq!(row.calls.len(), 3);
        for (i, expected) in ["pqrustvwxyzhijk", "qprustpwxyzhijk", "abcxyzddddddddd"]
            .iter()
            .enumerate()
        {
            let call = &row.calls[i];
            assert_eq!((call.caller, call.range), calls[i]);
            let text = if i == 2 { CLIENT } else { LAWS };
            let actual = call
                .arguments
                .iter()
                .map(|arg| {
                    assert_eq!(arg.binding.source_id, call.range.source_id);
                    &text[arg.binding.start..arg.binding.end]
                })
                .collect::<String>();
            assert_eq!(actual, *expected);
        }
        let projected = &row.calls[1].arguments[6];
        assert_eq!(&LAWS[projected.range.start..projected.range.end], "p.west");
        assert_eq!(projected.binding, row.calls[0].arguments[0].binding);
        let (owner, ordinal, member) = projected.field.unwrap();
        assert_eq!((owner, ordinal), (beacon, 1));
        assert_eq!(&LAWS[member.start..member.end], "field west -> set;");
    }
}

#[cfg(test)]
mod quantified_groups {
    use super::*;
    use DefinitionExpr::*;
    use mizar_resolve::imports::{LockedWorkspace, ModuleResolver};
    use mizar_session::{
        BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, WorkspaceRoot, hash_text,
    };
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn load(text: &str) -> Result<ModuleResolver, String> {
        load_with_laws(
            text,
            "definition let x,y be set; pred PairDef: paired(x,y) means x = y; end;",
        )
    }

    pub(super) fn load_with_laws(text: &str, laws: &str) -> Result<ModuleResolver, String> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "checker-groups-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname='binders'\nversion='0.1.0'\nedition='2024'\n\
             [package.metadata.mizar]\nedition='2026'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n[[package]]\nname='binders'\nversion='0.1.0'\n",
        )
        .unwrap();
        fs::write(root.join("src/laws.miz"), laws).unwrap();
        fs::write(root.join("src/client.miz"), text).unwrap();
        let workspace = WorkspaceRoot::new(root.to_str().unwrap());
        let packages = LockedWorkspace::read(&workspace, None).unwrap();
        let (_, package, _) = packages.members().next().unwrap();
        let entry = ModuleId::new(package.package_id.clone(), ModulePath::new("client"));
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{:064x}",
            1
        ))
        .unwrap();
        let graph = ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(text),
            snapshot,
            &InMemorySessionIdAllocator::new(),
            &BTreeMap::new(),
        );
        fs::remove_dir_all(root).unwrap();
        graph
    }

    fn token(source: &SurfaceResolvedArena, name: &str, occurrence: usize) -> usize {
        source
            .arena()
            .iter()
            .filter(|(id, _)| Reader(source).identifier(*id) == Ok(name))
            .nth(occurrence)
            .unwrap()
            .0
            .index()
    }

    const CODE_LAWS: &str = "definition let a,b be set;
        func WrapDef: wrap_pair(a,b) -> set equals {{a},{a,b}}; end;
        definition struct Gauge where field low -> set; field high -> set; end; end;
        definition struct Ticket where field low -> set; field high -> set; end; end;
        definition let x,y be set; let r be Gauge; let s be Ticket;
        pred ArchiveDef: archive(s,y,r,x) means
          for k being set st k in x holds ex z being set st k in z &
            wrap_pair(wrap_pair({},wrap_pair(r.low,wrap_pair(r.high,{}))),
                      wrap_pair({{}},wrap_pair(s.low,wrap_pair(s.high,{})))) in y;
        end;";
    const CODE_CLIENT: &str = "import .laws;
        definition let t be Ticket; let g be Gauge; let h be set;
        pred InspectDef: inspect_code(t,g,h) means
          ex k being set st archive(t,k,g,h) &
            (for u being set st u in h holds ex v being set st u in v &
              wrap_pair(wrap_pair({},wrap_pair(g.low,wrap_pair(g.high,{}))),
                        wrap_pair({{}},wrap_pair(t.low,wrap_pair(t.high,{})))) in k);
        end;";

    // Compare two independently checked bodies. The second conjunct is syntax
    // under inspection, never an assumption or a consequence of the first.
    fn typed_instance(laws: &str, client: &str) -> Result<bool, (String, &'static str, String)> {
        eprintln!("laws={laws:?} client={client:?}");
        let graph = load_with_laws(client, laws).unwrap();
        let mut site = None;
        let seq = check_comparative_structure_predicates_with_location(
            &graph,
            |module, _, stage, range| {
                let text = if module == graph.entry() {
                    client
                } else {
                    laws
                };
                let range = range.unwrap();
                site = Some((stage, text[range.start..range.end].to_owned()));
            },
        )
        .map_err(|error| {
            let (stage, span) = site.unwrap();
            (error, stage, span)
        })?;
        let [pair, gauge, ticket, archive, inspect] = seq.items() else {
            return Ok(false);
        };
        let owner = archive.symbol.module();
        // Both builtin domains can lower to True. Exclude object at source
        // and take each single binder from its declaration, even on shadowing.
        let binders = |module| {
            let source = graph.source(module).unwrap().0;
            let reader = Reader(source);
            let mut sites = Vec::new();
            for (id, node) in source.arena().iter() {
                if reader.text(id) == Ok("object") {
                    return None;
                }
                if node.kind() == &K::QuantifierVariableSegment {
                    let [name, _, ty] = reader.parts(id, node.kind()).ok()?;
                    let head = reader.only(ty, &K::TypeExpression).ok()?;
                    let set = reader.only(head, &K::TypeHead).ok()?;
                    reader.tokens(&[(set, "set")]).ok()?;
                    sites.push((
                        reader.range(name).ok()?.start,
                        source.arena().len() + name.index(),
                    ));
                }
            }
            sites.sort_unstable();
            Some(sites)
        };
        let (Some(formals), Some(locals)) = (binders(owner), binders(graph.entry())) else {
            return Ok(false);
        };
        let (&[(_, i), (_, j)], &[(_, k), (_, u), (_, v)]) =
            (formals.as_slice(), locals.as_slice())
        else {
            return Ok(false);
        };

        // Slots are local to this locked sequence. A Select identifies the
        // member by its original Structure and position on this receiver.
        for (item, name) in [(gauge, "Gauge"), (ticket, "Ticket")] {
            let layout = seq
                .structure(&item.symbol)
                .unwrap()
                .structures()
                .last()
                .unwrap();
            if layout.symbol() != &item.symbol
                || layout.spelling() != name
                || layout
                    .members()
                    .iter()
                    .any(|m| m.ty() != &crate::source_structure_semantics::SourceStructureType::Set)
                || !layout
                    .members()
                    .iter()
                    .map(|m| m.spelling())
                    .eq(["low", "high"])
            {
                return Ok(false);
            }
        }
        let wrap = |a, b| App(0, vec![a, b]);
        let body = |[x, y, r, s]: [E; 4], a, b| {
            let code = |slot, tag, receiver: E| {
                let field = |n| Select(slot, vec![], n, receiver.clone().into());
                wrap(tag, wrap(field(0), wrap(field(1), EmptySet)))
            };
            let stamp = wrap(
                code(1, EmptySet, r),
                code(2, Enumeration([EmptySet].into()), s),
            );
            let member = |p: E, q: E| Member(p.into(), q.into());
            let inner = And(member(Var(a), Var(b)).into(), member(stamp, y).into());
            All(
                a,
                Implies(member(Var(a), x).into(), Exists(b, inner.into()).into()).into(),
            )
        };
        let singleton = Enumeration([Var(0)].into());
        let both = Enumeration([Var(0), Var(1)].into());
        let actuals = [Var(2), Var(k), Var(1), Var(0)];
        let call = App(3, actuals.to_vec());
        let instance = Exists(k, And(call.into(), body(actuals, u, v).into()).into());
        Ok(owner != graph.entry()
            && inspect.symbol.module() == graph.entry()
            && [pair, gauge, ticket]
                .iter()
                .all(|item| item.symbol.module() == owner)
            && pair.kind == S::Functor
            && pair.equals
            && pair.parameters == [True, True]
            && pair.cases == [(True, Enumeration([singleton, both].into()))]
            && archive.kind == S::Predicate
            && inspect.kind == S::Predicate
            && [pair, archive, inspect]
                .iter()
                .all(|item| item.assumption == True)
            && archive.parameters == [True, True, App(1, vec![Var(2)]), App(2, vec![Var(3)])]
            && inspect.parameters == [App(2, vec![Var(0)]), App(1, vec![Var(1)]), True]
            && archive.cases == [(True, body([Var(0), Var(1), Var(2), Var(3)], i, j))]
            && inspect.cases == [(True, instance)])
    }

    #[test]
    fn typed_instance_explicit_pair() {
        assert_eq!(typed_instance(CODE_LAWS, CODE_CLIENT), Ok(true));
    }

    #[test]
    fn typed_instance_delta_shadow() {
        // h denotes the external slot in the restriction and a fresh local below it.
        let shadow = CODE_CLIENT.replace("ex v being set st u in v", "ex h being set st u in h");
        assert_eq!(typed_instance(CODE_LAWS, &shadow), Ok(true));
    }

    #[test]
    fn typed_instance_delta_mismatch() {
        for (from, to) in [
            ("archive(t,k,g,h)", "archive(t,h,g,k)"),
            ("in k);", "in u);"),
            ("u in h", "u in k"),
            ("ex v being set st", "for v being set holds"),
            ("u being set", "u being object"),
            ("{{}},wrap_pair(t.low", "{},wrap_pair(t.low"),
            ("g.low,wrap_pair(g.high", "g.high,wrap_pair(g.low"),
            ("wrap_pair(t.high,{})", "{}"),
            ("t.low", "g.low"),
            ("g.low,wrap_pair(g.high,{})", "wrap_pair(g.low,g.high),{}"),
            ("t.high,{}", "t.high,{{}}"),
        ] {
            let client = CODE_CLIENT.replace(from, to);
            assert_eq!(typed_instance(CODE_LAWS, &client), Ok(false), "{from}");
        }
        let altered = CODE_LAWS.replace("k in z", "k in x");
        assert_eq!(typed_instance(&altered, CODE_CLIENT), Ok(false));
    }

    #[test]
    fn typed_instance_delta_wrong_owner() {
        let bad = "archive(t,k,t,h)";
        let client = CODE_CLIENT.replace("archive(t,k,g,h)", bad);
        assert_eq!(
            typed_instance(CODE_LAWS, &client),
            Err((
                "checker.definition.operand_type".into(),
                "formula",
                bad.into()
            ))
        );
    }

    #[test]
    fn typed_instance_delta_implicit_code() {
        let client = "import .laws; definition let g be Gauge; let h be set;
            pred RawDef: raw_code(g,h) means wrap_pair(g,{}) in h; end;";
        assert_eq!(
            typed_instance(CODE_LAWS, client),
            Err((
                "checker.definition.operand_type".into(),
                "term",
                "wrap_pair(g,{})".into()
            ))
        );
    }

    #[test]
    fn typed_instance_delta_structure_functor() {
        let decl = "func SnapshotDef: snapshot_value(g) -> set equals wrap_pair({},wrap_pair(g.low,wrap_pair(g.high,{})));";
        let client = format!("import .laws; definition let g be Gauge; {decl} end;");
        assert_eq!(
            typed_instance(CODE_LAWS, &client),
            Err((invalid(), "definition", decl.into()))
        );
    }

    #[test]
    fn typed_instance_delta_nested_field() {
        let decl = "struct Wallet where field stub -> Ticket; end;";
        let client = format!("import .laws; definition {decl} end;");
        assert_eq!(
            typed_instance(CODE_LAWS, &client),
            Err((invalid(), "structure", decl.into()))
        );
    }

    const ROUTE: &str = "definition struct Parcel where field payload -> set; end; end;
            definition let t be set; pred Route: route(t) means
            for p being Parcel, z being object, x,y being set st p.payload = x & z in t holds
            (ex q being Parcel, w being object st q.payload = y & w in t); end;";

    // EN 14.4.4, 14.7.5. Structure guards enclose the later groups and the restriction.
    #[test]
    fn definition_guards_and_selectors() {
        let graph = load(ROUTE).unwrap();
        let (source, env) = graph.source(graph.entry()).unwrap();
        let seq = check_source_definitions(source, env).unwrap();
        let [p, z, x, y, q, w] = ["p", "z", "x", "y", "q", "w"]
            .map(|name| source.arena().len() + token(source, name, 0));
        let field = |v| Select(0, vec![], 0, Var(v).into());
        let guard = |v| App(0, vec![Var(v)]);
        let inner = And(
            Eq(field(q).into(), Var(y).into()).into(),
            Member(Var(w).into(), Var(0).into()).into(),
        );
        let exists = Exists(
            q,
            And(guard(q).into(), Exists(w, inner.into()).into()).into(),
        );
        let condition = And(
            Eq(field(p).into(), Var(x).into()).into(),
            Member(Var(z).into(), Var(0).into()).into(),
        );
        let restricted = Implies(condition.into(), exists.into());
        let groups = All(z, All(x, All(y, restricted.into()).into()).into());
        let expected = All(p, Implies(guard(p).into(), groups.into()).into());
        assert_eq!(seq.items()[1].cases, [(True, expected)]);
    }

    #[test]
    fn undeclared_type_spelling() {
        // EN 2.10. No import or local declaration introduces this type spelling.
        let error = load(&ROUTE.replace("w being object", "w being Missing")).unwrap_err();
        assert!(error.starts_with("frontend.") && error.contains("malformed_type_expression"));
    }

    #[test]
    fn invalid_definition_groups() {
        for (from, to, error) in [
            (
                "w being object",
                "w being Unseen.Parcel",
                "checker.definition.unknown",
            ),
            ("q.payload", "q.absent", "checker.definition.unknown"),
            ("w in t", "w in outside", "checker.definition.unknown"),
            ("w in t)", "w in t) & w = t", "checker.definition.unknown"),
            ("w in t", "t in w", "checker.definition.operand_type"),
            ("x,y being set", "x,p being set", &invalid()),
            ("x,y being set", "x,y", &invalid()),
        ] {
            let bad = load(&ROUTE.replace(from, to)).unwrap();
            let (source, env) = bad.source(bad.entry()).unwrap();
            assert_eq!(
                check_source_definitions(source, env).unwrap_err(),
                error,
                "{to}"
            );
        }
        let malformed = ROUTE.replace("being set st", "being set, st");
        let error = load(&malformed).unwrap_err();
        assert!(error.starts_with("frontend.") && error.contains("malformed_formula_expression"));
    }

    #[test]
    fn domains_and_proof_witnesses() {
        use DefinitionStep::{Let, Take, Thus};
        let text = "theorem Relay: for s being set, o being object holds
            ex a being object, b being set st a = o & b = s
            proof let s be set; let o be object; take o,s; thus thesis; end;";
        let graph = load(text).unwrap();
        let (source, env) = graph.source(graph.entry()).unwrap();
        let seq = check_source_definitions(source, env).unwrap();
        let item = &seq.items()[0];
        let (goal, domains) = check_public_statement(&graph, item.symbol.local().as_str()).unwrap();
        assert_eq!(domains, ["set", "object", "object", "set"]);
        assert_eq!(item.cases, [(True, goal)]);
        let [s, o] = ["s", "o"].map(|name| source.arena().len() + token(source, name, 0));
        assert!(matches!(seq.proof(0).unwrap(),
            [Let, Let, Take(Var(first)), Take(Var(second)), Thus { .. }] if (*first,*second) == (o,s)));
        let bad = load(&text.replace("take o,s", "take o,o")).unwrap();
        let (source, env) = bad.source(bad.entry()).unwrap();
        assert_eq!(
            check_source_definitions(source, env).unwrap_err(),
            "checker.definition.operand_type"
        );
    }

    #[test]
    fn checkpoint_set_groups() {
        let text = "import .laws; definition let t be set; algorithm relay(t) -> set do
            assert for a,b being set, c being set st c = b holds
            (ex d being set, e being set st paired(d,a) & e = c) by PairDef;
            return t; end; end;";
        let site = |source: &SurfaceResolvedArena| {
            source
                .arena()
                .iter()
                .find(|(_, node)| node.kind() == &K::AssertStatement)
                .unwrap()
                .0
        };
        let graph = load(text).unwrap();
        let (source, _) = graph.source(graph.entry()).unwrap();
        let seq = check_assertion_instance(&graph, site(source)).unwrap();
        // Checkpoints key the first read of each name by its lexical declaration.
        let [a, b, c, d, e] = ["a", "b", "c", "d", "e"].map(|name| token(source, name, 1));
        let inner = And(
            App(0, vec![Var(d), Var(a)]).into(),
            Eq(Var(e).into(), Var(c).into()).into(),
        );
        let exists = Exists(d, Exists(e, inner.into()).into());
        let body = Implies(Eq(Var(c).into(), Var(b).into()).into(), exists.into());
        let expected = All(a, All(b, All(c, body.into()).into()).into());
        assert_eq!(seq.assertion(), Some((0, &expected)));
        for extra in ["u being object", "u being set, u being set"] {
            let bad = load(&text.replace("c being set", &format!("c being set, {extra}"))).unwrap();
            let (source, _) = bad.source(bad.entry()).unwrap();
            assert_eq!(
                check_assertion_instance(&bad, site(source)).unwrap_err(),
                invalid(),
                "{extra}"
            );
        }
    }
}

#[cfg(test)]
mod elb_structure_results {
    use super::*;
    use crate::source_structure_semantics::SourceStructureType;
    use DefinitionExpr::*;
    use mizar_resolve::imports::{LockedWorkspace, ModuleResolver};
    use mizar_session::{
        BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, WorkspaceRoot, hash_text,
    };
    use std::fs;

    include!("../../../tests/fixtures/elb_structure_results.rs");

    fn load(text: &str) -> ModuleResolver {
        let root = std::env::temp_dir().join(format!(
            "elb-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join("src/fol")).unwrap();
        fs::create_dir(root.join("src/source")).unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname='excerpts'\nversion='0.1.0'\nedition='2024'\n\
             [package.metadata.mizar]\nedition='2026'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n[[package]]\nname='excerpts'\nversion='0.1.0'\n",
        )
        .unwrap();
        fs::write(root.join("src/fol/syntax.miz"), SYNTAX).unwrap();
        fs::write(root.join("src/source/types.miz"), TYPES).unwrap();
        fs::write(root.join("src/source/template_instances.miz"), TEMPLATES).unwrap();
        fs::write(root.join("src/source/elaboration_examples.miz"), text).unwrap();
        let workspace = WorkspaceRoot::new(root.to_str().unwrap());
        let packages = LockedWorkspace::read(&workspace, None).unwrap();
        let (_, package, _) = packages.members().next().unwrap();
        let entry = ModuleId::new(
            package.package_id.clone(),
            ModulePath::new("source.elaboration_examples"),
        );
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{:064x}",
            1
        ))
        .unwrap();
        let graph = ModuleResolver::load(
            &workspace,
            &entry,
            hash_text(text),
            snapshot,
            &InMemorySessionIdAllocator::new(),
            &BTreeMap::new(),
        );
        fs::remove_dir_all(root).unwrap();
        graph.unwrap()
    }

    // Synthetic typed consumers. The schema call alone is from
    // elaboration_examples.miz:229, without the surrounding theorem.
    const CALLS: &str = "definition func SigUse: sig_use -> FolSignature equals elb_signature; end;
        definition func VocUse: voc_use -> TypVocabulary equals elb_vocabulary; end;
        definition func SchemaUse: schema_use -> TplSchema equals
        elb_schema(fol_one, elb_vector(elb_object), fol_not(fol_false), fol_false); end;";

    #[test]
    fn typed_definitions_and_schema_actuals() {
        let graph = load(&format!("{EXAMPLES}\n{CALLS}"));
        let replay =
            check_comparative_structure_predicates_with_location(&graph, |m, _, stage, range| {
                panic!("{m:?} {stage} {range:?}")
            })
            .unwrap();
        let items = replay.items();
        let mut slots = BTreeMap::new();
        for (i, item) in items.iter().enumerate() {
            let source = graph.source(item.symbol.module()).unwrap().0;
            let r = Reader(source);
            let id = graph.declaration(&item.symbol).unwrap();
            let pattern = r.nodes(id).unwrap()[if item.kind == S::Structure { 1 } else { 3 }];
            let name = r.text(r.nodes(pattern).unwrap()[0]).unwrap();
            assert!(slots.insert(name.to_owned(), i).is_none());
            if item.kind == S::Functor {
                assert!(item.equals && item.citations.is_empty());
                assert_eq!(item.assumption, True);
                assert!(item.parameters.iter().all(|p| *p == True));
                let result = r.nodes(id).unwrap()[5];
                if graph
                    .plain_structure(item.symbol.module(), result)
                    .unwrap()
                    .is_none()
                {
                    assert_eq!(item.result_guard, True);
                }
            }
        }
        let check = |name: &str, owner: &str, path: &str, arity, fields: Vec<E>| {
            let item = &items[slots[name]];
            assert_eq!(item.symbol.module(), graph.entry());
            let i = slots[owner];
            let symbol = &items[i].symbol;
            assert_eq!(symbol.module().path().as_str(), path);
            let r = Reader(graph.source(graph.entry()).unwrap().0);
            let id = graph.declaration(&item.symbol).unwrap();
            let [_, _, _, _, _, result, _, _, _] = r.parts(id, &K::FunctorDefinition).unwrap();
            assert_eq!(
                graph.plain_structure(graph.entry(), result).unwrap(),
                Some(symbol)
            );
            let layout = replay
                .structure(symbol)
                .unwrap()
                .structures()
                .last()
                .unwrap();
            assert_eq!(layout.symbol(), symbol);
            assert_eq!(layout.members().len(), fields.len());
            assert!(
                layout
                    .members()
                    .iter()
                    .all(|m| m.ty() == &SourceStructureType::Set)
            );
            assert_eq!(item.parameters.len(), arity);
            assert_eq!(item.result_guard, App(i, vec![It]));
            assert_eq!(item.cases, [(True, Constructor(i, vec![], fields))]);
        };
        let constant = |name: &str| App(slots[name], vec![]);
        let numbers = ["fol_zero", "fol_one", "fol_two", "fol_three"].map(constant);
        let [zero, one, _, _] = numbers.clone();
        let functions =
            [0, 1, 2].map(|i| App(slots["fol_function_symbol"], vec![numbers[i].clone()]));
        let predicates = numbers
            .clone()
            .map(|n| App(slots["fol_predicate_symbol"], vec![n]));
        let pairs = |xs: &[E], ys: &[E]| {
            assert_eq!(xs.len(), ys.len());
            Enumeration(
                xs.iter()
                    .zip(ys)
                    .map(|(x, y)| App(slots["fol_pair"], vec![x.clone(), y.clone()]))
                    .collect(),
            )
        };
        check(
            "elb_signature",
            "FolSignature",
            "fol.syntax",
            0,
            vec![
                Enumeration(functions.clone().into()),
                Enumeration(predicates.clone().into()),
                pairs(&functions, &[one.clone(), one.clone(), zero.clone()]),
                pairs(&predicates, &numbers.each_ref().map(|_| one.clone())),
            ],
        );
        let [object, set, a, b] = predicates.clone();
        check(
            "elb_vocabulary",
            "TypVocabulary",
            "source.types",
            0,
            vec![
                object.clone(),
                set,
                Enumeration([a, b].into()),
                pairs(&predicates[2..], &[object.clone(), object]),
                pairs(&predicates, &numbers),
            ],
        );
        check(
            "elb_schema",
            "TplSchema",
            "source.template_instances",
            4,
            vec![zero, Var(0), Var(1), Var(2), Var(3)],
        );
        let falsity = constant("fol_false");
        let actuals = vec![
            one,
            App(slots["elb_vector"], vec![constant("elb_object")]),
            App(slots["fol_not"], vec![falsity.clone()]),
            falsity,
        ];
        for (caller, callee, args) in [
            ("sig_use", "elb_signature", vec![]),
            ("voc_use", "elb_vocabulary", vec![]),
            ("schema_use", "elb_schema", actuals),
        ] {
            let probe = &items[slots[caller]];
            assert_eq!(probe.result_guard, items[slots[callee]].result_guard);
            assert_eq!(probe.cases, [(True, App(slots[callee], args))]);
        }
    }

    #[test]
    fn rejects_malformed_constructors() {
        for (body, reason) in BAD_BODIES {
            let graph = load(&format!("{BOXES}{body}; end;"));
            let error =
                check_comparative_structure_predicates_with_location(&graph, |_, _, _, _| {})
                    .unwrap_err();
            assert_eq!(
                error,
                if reason == "owner" {
                    "checker.definition.result_type"
                } else {
                    "subset.source.unsupported_or_inconsistent"
                },
                "{body}"
            );
        }
    }

    #[test]
    fn rejects_structure_in_set_slots() {
        for text in [
            EXAMPLES.replacen(
                "object_symbol: fol_predicate_symbol(fol_zero)",
                "object_symbol: fol_predicate_symbol(elb_signature)",
                1,
            ),
            format!(
                "{EXAMPLES}\n{}",
                CALLS.replace("elb_vector(elb_object)", "elb_vocabulary")
            ),
        ] {
            let graph = load(&text);
            assert_eq!(
                check_comparative_structure_predicates_with_location(&graph, |_, _, _, _| {})
                    .unwrap_err(),
                "checker.definition.operand_type"
            );
        }
    }
}

#[cfg(test)]
mod theorem_import_comparison {
    use super::*;
    use mizar_resolve::{
        env::Visibility,
        imports::{LockedWorkspace, ModuleResolver},
    };
    use mizar_session::{
        BuildSnapshotId, InMemorySessionIdAllocator, ModulePath, WorkspaceRoot, hash_text,
    };
    use std::fs;

    const OWNER: &str = "private theorem Inside: for x being set holds x = x;
        public theorem Outside: for y being set holds y = y by Inside;";
    const CLIENT: &str = "import atlas.origin as Map;
        theorem UseMap: for z being set holds z = z by Map.Outside;";

    fn graphs(owner: &str, client: &str) -> (ModuleResolver, ModuleResolver) {
        let root = std::env::temp_dir().join(format!(
            "theorem-import-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap()
        ));
        fs::create_dir(&root).unwrap();
        let src = root.join("src");
        fs::create_dir(&src).unwrap();
        fs::write(src.join("lib.rs"), "").unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname='atlas'\nversion='0.1.0'\nedition='2024'\n\
             [package.metadata.mizar]\nedition='2026'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n[[package]]\nname='atlas'\nversion='0.1.0'\n",
        )
        .unwrap();
        let workspace = WorkspaceRoot::new(root.to_str().unwrap());
        let packages = LockedWorkspace::read(&workspace, None).unwrap();
        let (_, package, _) = packages.members().next().unwrap();
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{:064x}",
            1
        ))
        .unwrap();
        let load = |path: &str, text: &str| {
            fs::write(src.join(format!("{path}.miz")), text).unwrap();
            ModuleResolver::load(
                &workspace,
                &ModuleId::new(package.package_id.clone(), ModulePath::new(path)),
                hash_text(text),
                snapshot,
                &InMemorySessionIdAllocator::new(),
                &BTreeMap::new(),
            )
            .unwrap()
        };
        let pair = (load("origin", owner), load("client", client));
        fs::remove_dir_all(root).unwrap();
        pair
    }

    #[test]
    fn owner_and_consumer_keep_distinct_reference_tables() {
        let (owner, client) = graphs(OWNER, CLIENT);
        let [origin, entry] = client.import_views() else {
            panic!("expected a single dependency");
        };
        assert_eq!(origin.module(), owner.entry());
        assert_eq!(entry.module(), client.entry());
        let (_, env) = client.source(origin.module()).unwrap();
        let local = check_references(&client, origin, None, &[], None).unwrap();
        let imported = check_module_references(&client).unwrap();
        for (table, label, visibility) in [
            (local, "Inside", Visibility::Private),
            (imported, "Outside", Visibility::Public),
        ] {
            let mut refs = table.iter();
            let NameResolution::Resolved(target) = refs.next().unwrap().1.resolution() else {
                panic!("expected a theorem citation");
            };
            assert!(refs.next().is_none());
            let symbol = env.symbols().get(target.symbol()).unwrap();
            assert_eq!(symbol.kind(), SymbolKind::Theorem);
            assert_eq!(symbol.visibility(), visibility);
            assert_eq!(symbol.primary_spelling(), label);
            assert_eq!(target.symbol().module(), owner.entry());
        }
    }

    // Compare one cited statement. The citation tables stay in their respective
    // scopes and neither table supplies evidence for the statement.
    fn imported_statement(
        owner: &ModuleResolver,
        client: &ModuleResolver,
    ) -> Result<(DefinitionExpr, Vec<String>), String> {
        let [origin, entry] = client.import_views() else {
            return Err(invalid());
        };
        if origin.module() != owner.entry()
            || entry.summaries() != std::slice::from_ref(owner.summary())
        {
            return Err(invalid());
        }
        check_references(client, origin, None, &[], None)?;
        let references = check_module_references(client)?;
        let mut refs = references.iter();
        let NameResolution::Resolved(target) = refs.next().ok_or_else(invalid)?.1.resolution()
        else {
            return Err(invalid());
        };
        if refs.next().is_some() || target.symbol().module() != owner.entry() {
            return Err(invalid());
        }
        check_public_statement(owner, target.symbol().local().as_str())
    }

    #[test]
    fn alias_selects_the_original_public_statement() {
        let client = "import atlas.origin as Chart;
            theorem Outside: for x being set holds x = x;
            theorem Follow: for w being set holds w = w by Chart.Outside;";
        let (owner, reader) = graphs(OWNER, client);
        let summary = owner.summary();
        let [public] = owner.public_inventory().unwrap() else {
            panic!("only the public declaration may escape");
        };
        assert!(public.proof_status.is_none());
        assert!(!public.rendered_signature.contains("Inside"));
        let labels = reader.imports().visible_labels().unwrap();
        let [(_, module, label, path)] = labels.as_slice() else {
            panic!("expected one exported label");
        };
        assert_eq!(*module, &summary.module);
        assert_eq!(label.origin_id, public.origin_id);
        assert_eq!(path, &["Chart", "Outside"]);
        let [dependency] = reader.summary().dependency_interfaces.as_slice() else {
            panic!("expected one dependency");
        };
        assert_eq!(dependency.module, summary.module);
        assert_eq!(dependency.interface_hash, summary.interface_hash);
        let (body, domains) = imported_statement(&owner, &reader).unwrap();
        assert_eq!(domains, ["set"]);
        assert!(
            matches!(body, E::All(i, inner) if *inner == E::Eq(E::Var(i).into(), E::Var(i).into()))
        );
        let local = client.replace("Chart.Outside", "Outside");
        let (owner, reader) = graphs(OWNER, &local);
        let local_refs = check_module_references(&reader).unwrap();
        assert!(matches!(local_refs.iter().next().unwrap().1.resolution(),
            NameResolution::Resolved(target) if target.symbol().module() == reader.entry()));
        assert_eq!(imported_statement(&owner, &reader).unwrap_err(), invalid());
    }

    #[test]
    fn private_citations_cannot_cross_in_either_direction() {
        for citation in ["Map.Inside", "Inside"] {
            let (owner, client) = graphs(OWNER, &CLIENT.replace("Map.Outside", citation));
            assert_eq!(
                imported_statement(&owner, &client).unwrap_err(),
                "name.private: Inside"
            );
        }
        let broken = OWNER.replace("by Inside", "by Missing");
        let (owner, client) = graphs(
            &broken,
            "import atlas.origin as Map;
             theorem Missing: for a being set holds a = a;
             theorem Read: for b being set holds b = b by Map.Outside;",
        );
        // The public header and consumer reference alone cannot detect this.
        assert!(check_module_references(&client).is_ok());
        assert!(
            check_public_statement(&owner, &owner.summary().exported_symbols[0].origin_id).is_ok()
        );
        assert_eq!(
            imported_statement(&owner, &client).unwrap_err(),
            "name.unresolved: Missing"
        );
    }

    #[test]
    fn private_edit_and_public_domain_change_are_distinct() {
        let (owner, client) = graphs(OWNER, CLIENT);
        let statement = imported_statement(&owner, &client).unwrap();
        let (renamed, fresh) = graphs(&OWNER.replace("Inside", "Hidden"), CLIENT);
        assert_ne!(owner.summary().source_hash, renamed.summary().source_hash);
        assert_eq!(imported_statement(&renamed, &fresh).unwrap(), statement);
        assert_eq!(imported_statement(&owner, &fresh).unwrap_err(), invalid());
        let (changed, fresh) = graphs(&OWNER.replace("y being set", "y being object"), CLIENT);
        let (body, domains) = imported_statement(&changed, &fresh).unwrap();
        assert_eq!(body, statement.0);
        assert_eq!(domains, ["object"]);
        assert_ne!(domains, statement.1);
    }

    const ROUTES: &str = "definition struct Route where
        field start -> set; field finish -> set; end; end;
        definition let x,y be set; let r be Route;
        pred EndsDef: endpoints(r,x,y) means r.start = x & r.finish = y; end;
        public theorem Ends: for r being Route holds endpoints(r,r.start,r.finish) by EndsDef;";
    const JOURNEY: &str = "import atlas.origin as Roads;
        public theorem Journey: for s being Route holds Roads.endpoints(s,s.start,s.finish)
        by Roads.Ends;";

    // Compare the actuals even when both selectors have the same type and
    // the cited public symbol stays fixed. Neither goal is discharged here.
    #[test]
    fn structure_consumer_preserves_order_under_a_fixed_citation() {
        use DefinitionExpr::*;
        for (client, first, second) in [
            (JOURNEY.to_owned(), 0, 1),
            (
                JOURNEY.replace("s.start,s.finish", "s.finish,s.start"),
                1,
                0,
            ),
        ] {
            let (owner, graph) = graphs(ROUTES, &client);
            let references = check_module_references(&graph).unwrap();
            let seq = check_comparative_structure_predicates_with_location(&graph, |_, _, _, _| {
                panic!("unexpected comparison refusal")
            })
            .unwrap();
            let [route, ends, law, journey] = seq.items() else {
                panic!("expected three owner items and one consumer")
            };
            assert_eq!(route.symbol.module(), owner.entry());
            assert_eq!(journey.symbol.module(), graph.entry());
            assert_eq!(ends.parameters, [True, True, App(0, vec![Var(2)])]);
            assert_eq!(law.citations, [1]);
            assert_eq!(journey.citations, [2]);
            let mut refs = references.iter();
            for expected in [&ends.symbol, &law.symbol] {
                assert_eq!(expected.module(), owner.entry());
                assert!(matches!(refs.next().unwrap().1.resolution(),
                    NameResolution::Resolved(target) if target.symbol() == expected));
            }
            assert!(refs.next().is_none());
            for (item, a, b) in [(law, 0, 1), (journey, first, second)] {
                let [(True, All(i, body))] = item.cases.as_slice() else {
                    panic!("expected a universally quantified goal")
                };
                let field = |n| Select(0, vec![], n, Var(*i).into());
                let guard = App(0, vec![Var(*i)]);
                let call = App(1, vec![field(a), field(b), Var(*i)]);
                assert_eq!(**body, Implies(guard.into(), call.into()));
            }
        }
    }

    #[test]
    fn structure_owner_private_reference_stops_at_import_replay() {
        let private = "private theorem LocalEnds: for t being Route holds endpoints(t,t.start,t.finish) by EndsDef;";
        let routes = ROUTES
            .replace("by EndsDef;", "by LocalEnds;")
            .replace("public theorem", &format!("{private}\npublic theorem"));
        let (owner, graph) = graphs(&routes, JOURNEY);
        let [origin, entry] = graph.import_views() else {
            panic!("expected one dependency")
        };
        assert_eq!(origin.module(), owner.entry());
        assert_eq!(entry.summaries(), std::slice::from_ref(owner.summary()));
        let (source, env) = graph.source(origin.module()).unwrap();
        let local = check_references(&graph, origin, None, &[], None).unwrap();
        let client = check_module_references(&graph).unwrap();
        let labels = graph.imports().visible_labels().unwrap();
        let mut exported = BTreeMap::new();
        for (_, module, label, path) in labels {
            assert_eq!(module, &owner.summary().module);
            assert_eq!(path, ["Roads", label.label.as_str()]);
            assert!(
                exported
                    .insert(label.label.as_str(), &label.origin_id)
                    .is_none()
            );
        }
        assert_eq!(exported.len(), 2);
        let hidden = env
            .symbols()
            .iter()
            .find(|s| s.primary_spelling() == "LocalEnds")
            .unwrap();
        assert_eq!(hidden.kind(), SymbolKind::Theorem);
        assert_eq!(hidden.visibility(), Visibility::Private);
        let pred = exported["EndsDef"].as_str();
        let law = exported["Ends"].as_str();
        let local_sites = [
            ("endpoints(t,t.start,t.finish)", pred),
            ("EndsDef", pred),
            ("endpoints(r,r.start,r.finish)", pred),
            ("LocalEnds", hidden.symbol().local().as_str()),
        ];
        let client_sites = [
            ("Roads.endpoints(s,s.start,s.finish)", pred),
            ("Roads.Ends", law),
        ];
        for (view, text, table, sites) in [
            (origin, routes.as_str(), local, local_sites.as_slice()),
            (entry, JOURNEY, client, client_sites.as_slice()),
        ] {
            let mut refs = table.iter();
            for &(written, expected) in sites {
                let reference = refs.next().unwrap().1;
                let at = reference.site().range();
                assert_eq!(
                    at.source_id,
                    graph.source(view.module()).unwrap().0.source_id()
                );
                assert_eq!(&text[at.start..at.end], written);
                let NameResolution::Resolved(target) = reference.resolution() else {
                    panic!("expected an original declaration")
                };
                assert_eq!(target.symbol().module(), owner.entry());
                assert_eq!(target.symbol().local().as_str(), expected);
            }
            assert!(refs.next().is_none());
        }
        assert!(owner.public_inventory().is_none());
        let public = owner
            .summary()
            .exported_symbols
            .iter()
            .find(|row| row.origin_id == law)
            .unwrap();
        assert_eq!(public.declaration_kind, "theorem");
        assert!(public.proof_status.is_none());
        assert!(!public.rendered_signature.contains("LocalEnds"));
        assert_eq!(
            check_public_statement(&owner, law).unwrap_err(),
            "unsupported theorem context"
        );
        // Imported definition replay accepts only public visible theorem items.
        let mut refusal = None;
        let result = check_comparative_structure_predicates_with_location(
            &graph,
            |module, _, stage, range| {
                let r = range.unwrap();
                assert_eq!(r.source_id, source.source_id());
                refusal = Some((module, stage, &routes[r.start..r.end]));
            },
        );
        assert_eq!(result.unwrap_err(), invalid());
        assert_eq!(refusal, Some((owner.entry(), "item", private)));

        let (_, leaked) = graphs(&routes, &JOURNEY.replace("Roads.Ends", "Roads.LocalEnds"));
        assert_eq!(
            check_module_references(&leaked).unwrap_err(),
            "name.private: LocalEnds"
        );
    }

    #[test]
    fn structure_consumer_cannot_replace_receiver_with_its_field() {
        let call = "Roads.endpoints(s.start,s.start,s.finish)";
        let client = JOURNEY.replace("Roads.endpoints(s,s.start,s.finish)", call);
        let (_, graph) = graphs(ROUTES, &client);
        assert_eq!(
            check_module_references(&graph).unwrap_err(),
            "checker.operand-type"
        );
        let mut refusal = None;
        let result = check_comparative_structure_predicates_with_location(
            &graph,
            |module, symbol, stage, range| {
                let r = range.unwrap();
                assert_eq!(
                    r.source_id,
                    graph.source(graph.entry()).unwrap().0.source_id()
                );
                assert_eq!(symbol.unwrap().primary_spelling(), "Journey");
                refusal = Some((module, stage, &client[r.start..r.end]));
            },
        );
        assert_eq!(result.unwrap_err(), "checker.definition.operand_type");
        assert_eq!(refusal, Some((graph.entry(), "formula", call)));
    }
}
