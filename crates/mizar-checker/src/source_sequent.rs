//! Checked source semantics for the bounded local subset sequent.

use crate::type_checker::FormulaKind;
use mizar_resolve::{
    env::{DefinitionKind, SymbolEnv, SymbolKind},
    resolved_ast::{
        BuiltinId, NameRefTable, NameResolution, RecoveryState, ResolvedNodeId as Id,
        SurfaceResolvedArena, SymbolId,
    },
};
use mizar_session::{SourceAnchor, SourceRange};
use mizar_syntax::{
    SurfaceFormulaConnective, SurfaceNodeKind as K, SurfaceQuantifierKind, SurfaceTokenKind,
};
use std::collections::BTreeMap;

type Formula = (FormulaKind, SourceRange, Vec<usize>, Vec<usize>);

/// Immutable checked semantics; construction checks the complete bounded source.
#[derive(Debug)]
pub struct SourceSequentCheck<'a> {
    source: &'a SurfaceResolvedArena,
    symbols: (SymbolId, SymbolId),
    ranges: (SourceRange, SourceRange),
    roots: (usize, usize),
    definiens: usize,
    cited: bool,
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
    pub fn symbols(&self) -> (&SymbolId, &SymbolId) {
        (&self.symbols.0, &self.symbols.1)
    }
    pub const fn ranges(&self) -> (SourceRange, SourceRange) {
        self.ranges
    }
    pub const fn roots(&self) -> (usize, usize) {
        self.roots
    }
    pub const fn definiens(&self) -> usize {
        self.definiens
    }
    pub const fn cited(&self) -> bool {
        self.cited
    }
    pub const fn membership(&self) -> &BuiltinId {
        &self.membership
    }
    pub fn parameters(&self) -> &[usize] {
        &self.parameters
    }
    pub fn bindings(&self) -> impl Iterator<Item = (usize, &str, &BuiltinId, SourceRange)> {
        self.bindings
            .iter()
            .enumerate()
            .map(|(id, (name, ty, range))| (id, name.as_str(), ty, *range))
    }
    pub fn terms(&self) -> impl Iterator<Item = (usize, SourceRange, usize)> {
        self.terms
            .iter()
            .enumerate()
            .map(|(id, (range, binding))| (id, *range, *binding))
    }
    pub fn formulas(
        &self,
    ) -> impl Iterator<Item = (usize, FormulaKind, SourceRange, &[usize], &[usize])> {
        self.formulas
            .iter()
            .enumerate()
            .map(|(id, (kind, range, children, args))| {
                (id, *kind, *range, children.as_slice(), args.as_slice())
            })
    }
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
        check: &mut SourceSequentCheck<'_>,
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
        check: &mut SourceSequentCheck<'_>,
        id: Id,
        scope: &BTreeMap<String, usize>,
    ) -> Result<usize, String> {
        let name = self.only(self.only(id, &K::TermExpression)?, &K::TermReference)?;
        let binding = *scope.get(self.identifier(name)?).ok_or_else(invalid)?;
        Ok(check.term(self.range(id)?, binding))
    }
    fn atom(
        &self,
        check: &mut SourceSequentCheck<'_>,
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
        check: &mut SourceSequentCheck<'_>,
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
        check: &mut SourceSequentCheck<'_>,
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

/// Checks bounded applications against the original declarations in a module graph.
/// This returns checked resolution occurrences, without admitting a proof or execution.
pub fn check_module_references(
    resolver: &mizar_resolve::imports::ModuleResolver,
) -> Result<NameRefTable, String> {
    let unsupported = || "checker.unsupported-application".to_owned();
    let operand = || "checker.operand-type".to_owned();
    let check = || {
        let (source, _) = resolver.source(resolver.entry()).ok_or_else(unsupported)?;
        let r = Reader(source);
        let references = resolver.references()?;
        let primitive = |r: &Reader<'_>, ty| {
            let token = r.only(r.only(ty, &K::TypeExpression)?, &K::TypeHead)?;
            let name = r.text(token)?;
            if !matches!(name, "object" | "set") {
                return Err(unsupported());
            }
            r.tokens(&[(token, name)])?;
            BuiltinId::language_core(name)
        };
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
        for (_, reference) in references.iter() {
            if reference.recovery() != RecoveryState::Normal {
                return Err(unsupported());
            }
            let site = reference.site().node();
            let actuals = match r.kind(site)? {
                K::PredicateSegment | K::BuiltinPredicateApplication => {
                    let [left, _, right] = r.parts(site, r.kind(site)?)?;
                    vec![left, right]
                }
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
                    vec![
                        BuiltinId::language_core("object")?,
                        BuiltinId::language_core("set")?,
                    ]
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
                                | (SymbolKind::Theorem, K::TheoremItem)
                        ) {
                            return Err(unsupported());
                        }
                        continue;
                    }
                    let formals = match (symbol.kind(), r.kind(site)?) {
                        (SymbolKind::Predicate, K::PredicateSegment) => {
                            let children = p.children(declaration, &K::PredicateDefinition)?;
                            let pattern = children
                                .into_iter()
                                .find(|id| {
                                    p.kind(*id).is_ok_and(|kind| kind == &K::PredicatePattern)
                                })
                                .ok_or_else(unsupported)?;
                            let [left, _, right] = p.parts(pattern, &K::PredicatePattern)?;
                            vec![left, right]
                        }
                        (SymbolKind::Algorithm, K::ApplicationTerm | K::SelectorAccess) => {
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
                            primitive(p, *result)?;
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
                        types.push(primitive(p, ty)?);
                    }
                    types
                }
                _ => return Err(unsupported()),
            };
            if actuals.len() != expected.len() {
                return Err("checker.arity".to_owned());
            }
            for (actual, expected) in actuals.into_iter().zip(expected) {
                let token = r.only(r.only(actual, &K::TermExpression)?, &K::TermReference)?;
                let name = r.identifier(token)?;
                let ty = resolver
                    .binding_type(source.module(), site, name)?
                    .ok_or_else(operand)?;
                let actual = primitive(&r, ty)?;
                if actual != expected
                    && !(actual == BuiltinId::language_core("set")?
                        && expected == BuiltinId::language_core("object")?)
                {
                    return Err(operand());
                }
            }
        }
        Ok(references)
    };
    check().map_err(|error| {
        if error == invalid() {
            unsupported()
        } else {
            error
        }
    })
}

/// Checks a complete local subset source after edition-bound Frontend intake.
pub fn check_source_sequent<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<SourceSequentCheck<'a>, String> {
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
    let list = r.only(*unit, &K::CompilationUnit)?;
    let [block, theorem] = r.parts(list, &K::ItemList)?;
    let [definition_kw, parameter, definition, end, semi] =
        r.parts(block, &K::DefinitionBlockItem)?;
    r.tokens(&[(definition_kw, "definition"), (end, "end"), (semi, ";")])?;
    let [let_kw, segment, semi] = r.parts(parameter, &K::DefinitionParameter)?;
    r.tokens(&[(let_kw, "let"), (semi, ";")])?;
    let [pred, label, colon, pattern, means, body, semi] =
        r.parts(definition, &K::PredicateDefinition)?;
    r.tokens(&[(pred, "pred"), (colon, ":"), (means, "means"), (semi, ";")])?;
    let label_text = r.identifier(label)?;
    let [left, head, right] = r.parts(pattern, &K::PredicatePattern)?;
    let head_text = r.text(head)?;
    if head_text != "c="
        || !matches!(r.kind(head)?, K::Token(token) if token.kind == SurfaceTokenKind::UserSymbol)
    {
        return Err(invalid());
    }
    let definition_range = r.range(definition)?;
    let theorem_range = r.range(theorem)?;
    let predicate = symbols
        .symbols()
        .iter()
        .find(|entry| {
            entry.kind() == SymbolKind::Predicate
                && entry.origin().anchor() == &SourceAnchor::Range(definition_range)
        })
        .ok_or_else(invalid)?;
    let theorem_symbol = symbols
        .symbols()
        .iter()
        .find(|entry| {
            entry.kind() == SymbolKind::Theorem
                && entry.origin().anchor() == &SourceAnchor::Range(theorem_range)
        })
        .ok_or_else(invalid)?;
    let declared = symbols
        .definitions()
        .by_symbol(predicate.symbol())
        .ok_or_else(invalid)?;
    if symbols.symbols().iter().count() != 2
        || symbols.definitions().iter().count() != 2
        || declared.kind() != DefinitionKind::Predicate
        || declared.conflict().is_some()
        || !predicate.relations().is_empty()
    {
        return Err(invalid());
    }
    let mut checked = SourceSequentCheck {
        source,
        symbols: (predicate.symbol().clone(), theorem_symbol.symbol().clone()),
        ranges: (r.range(definition)?, r.range(theorem)?),
        roots: (0, 0),
        definiens: 0,
        cited: false,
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
    let definition_root = r.quantify(&mut checked, &parameters, equivalence, r.range(definition)?);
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
    let premise = r.condition(&mut checked, premise, &scope, head_text)?;
    let conclusion = r.atom(&mut checked, conclusion, &scope, head_text, false)?;
    let implication = checked.formula(
        FormulaKind::Implication,
        r.range(quantified)?,
        vec![premise, conclusion],
        vec![],
    );
    let goal = r.quantify(&mut checked, &binders, implication, r.range(quantified)?);
    if let Some(justification) = justification {
        let [by, list] = r.parts(justification, &K::JustificationClause)?;
        r.tokens(&[(by, "by")])?;
        let reference = r.only(r.only(list, &K::ReferenceList)?, &K::Reference)?;
        if r.identifier(reference)? != label_text {
            return Err(invalid());
        }
        checked.cited = true;
    }
    if r.range(block)?.end > r.range(theorem)?.start {
        return Err(invalid());
    }
    checked.roots = (definition_root, goal);
    Ok(checked)
}
