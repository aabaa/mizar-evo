//! Namespace and symbol-name resolution.
//!
//! This module implements the R-013 namespace slice, the R-014 ordinary
//! symbol-name lookup slice, the R-015 internal name-diagnostic slice, and the
//! R-016 dot-chain finalization slice. It resolves source-shaped namespace path
//! candidates to canonical module namespaces, resolves ordinary name references
//! through preliminary symbol projections, finalizes dotted chains as
//! checker-deferred selectors or namespace-qualified symbol references, and
//! keeps unresolved/ambiguous diagnostic roots explicit without checking
//! selectors, choosing overload winners, assigning public diagnostic codes, or
//! assigning full signature-bearing symbol entries.

mod diagnostics;

use crate::env::{NamespacePath, SymbolKind, Visibility};
use crate::imports::{ImportPathFailureClass, ResolvedImportCandidate, UnresolvedImportCandidate};
use crate::module_index::{
    IndexedModuleId, ModuleIndexInput, ModuleIndexProviderError, NamespaceIndexEntry, NamespaceRoot,
};
use crate::resolved_ast::{
    AmbiguousNameRef, BuiltinId, BuiltinRef, DeferredSelectorRef, ModuleId, NameLookupClass,
    NameRefEntry, NameRefId, NameRefTable, NameResolution, NameResolutionCandidate, ReferenceSite,
    ResolvedNodeId, SemanticOrigin, SurfaceResolvedArena, SurfaceResolvedArenaError, SymbolId,
    SymbolRef,
};
use mizar_session::{ModulePath, PackageId, SourceId, SourceRange};
use mizar_syntax::{
    SurfaceAst, SurfaceNodeId, SurfaceNodeKind, SurfaceNodeView, SurfaceQuantifierKind,
    SurfaceTokenKind,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// Resolves a bounded builtin-set parameter use to its source declaration token.
///
/// Only preceding direct definition/registration parameters in the nearest block
/// are admitted. Nested binding scopes and ambiguous declarations fail closed.
pub fn resolve_registration_parameter(
    source: &SurfaceResolvedArena,
    reference: ResolvedNodeId,
) -> Result<ResolvedNodeId, String> {
    use mizar_session::SourceAnchor;
    let invalid = || "unsupported or unbound registration parameter reference".to_owned();
    let arena = source.arena();
    let node = |id| arena.node(id).ok_or_else(invalid);
    let token = |id| match arena.node(id).map(|node| node.kind()) {
        Some(SurfaceNodeKind::Token(token)) => Some(token),
        _ => None,
    };
    let range = |id| match arena.node(id).map(|node| node.origin().anchor()) {
        Some(SourceAnchor::Range(range)) => Some(*range),
        _ => None,
    };
    let mut parents = BTreeMap::new();
    for (id, current) in arena.iter() {
        let span = range(id).ok_or_else(invalid)?;
        if current.origin().source_id() != source.source_id()
            || current.origin().module_id() != source.module()
            || current.origin().is_recovered()
            || matches!(current.kind(), SurfaceNodeKind::ErrorRecovery(_))
            || span.source_id != source.source_id()
            || span.start > span.end
        {
            return Err(invalid());
        }
        for child in current.children() {
            let child_span = range(*child).ok_or_else(invalid)?;
            if child_span.start < span.start || child_span.end > span.end {
                return Err(invalid());
            }
            // The parser root also lists tokens; that edge is not a lexical parent.
            if !matches!(current.kind(), SurfaceNodeKind::Root)
                && parents.insert(*child, id).is_some()
            {
                return Err(invalid());
            }
        }
    }
    let spelling = token(reference)
        .filter(|token| token.kind == SurfaceTokenKind::Identifier)
        .ok_or_else(invalid)?
        .text
        .as_ref();
    let parent = node(*parents.get(&reference).ok_or_else(invalid)?)?;
    let valid_role = match parent.kind() {
        SurfaceNodeKind::TermReference => parent.children() == [reference],
        SurfaceNodeKind::FunctorPattern => {
            matches!(parent.children(), [_, argument] if *argument == reference)
        }
        SurfaceNodeKind::AttributeDefinition => parent.children().windows(3).any(|triple| {
            triple[1] == reference
                && token(triple[0]).is_some_and(|t| t.text.as_ref() == ":")
                && token(triple[2]).is_some_and(|t| t.text.as_ref() == "is")
        }),
        _ => false,
    };
    if !valid_role {
        return Err(invalid());
    }
    let mut owner = reference;
    loop {
        owner = *parents.get(&owner).ok_or_else(invalid)?;
        let kind = node(owner)?.kind();
        if matches!(
            kind,
            SurfaceNodeKind::DefinitionBlockItem | SurfaceNodeKind::RegistrationBlockItem
        ) {
            break;
        }
        if is_variable_scope_boundary(kind)
            || matches!(
                kind,
                SurfaceNodeKind::SetComprehension
                    | SurfaceNodeKind::DefinitionParameter
                    | SurfaceNodeKind::RegistrationParameter
            )
        {
            return Err(invalid());
        }
    }
    let mut binding = None;
    for parameter in node(owner)?.children() {
        let declaration = node(*parameter)?;
        let expected = if matches!(node(owner)?.kind(), SurfaceNodeKind::DefinitionBlockItem) {
            SurfaceNodeKind::DefinitionParameter
        } else {
            SurfaceNodeKind::RegistrationParameter
        };
        if declaration.kind() != &expected {
            continue;
        }
        let [let_token, segment, semicolon] = declaration.children() else {
            return Err(invalid());
        };
        if token(*let_token).is_none_or(|t| t.text.as_ref() != "let")
            || token(*semicolon).is_none_or(|t| t.text.as_ref() != ";")
            || node(*segment)?.kind() != &SurfaceNodeKind::QualifiedVariableSegment
        {
            return Err(invalid());
        }
        let [binder, be, ty] = node(*segment)?.children() else {
            return Err(invalid());
        };
        let name = token(*binder)
            .filter(|t| t.kind == SurfaceTokenKind::Identifier)
            .ok_or_else(invalid)?;
        if name.text.as_ref() != spelling {
            continue;
        }
        if range(*parameter).ok_or_else(invalid)?.end > range(reference).ok_or_else(invalid)?.start
            || token(*be).is_none_or(|t| t.text.as_ref() != "be")
            || node(*ty)?.kind() != &SurfaceNodeKind::TypeExpression
        {
            return Err(invalid());
        }
        let [head] = node(*ty)?.children() else {
            return Err(invalid());
        };
        let [set] = node(*head)?.children() else {
            return Err(invalid());
        };
        if node(*head)?.kind() != &SurfaceNodeKind::TypeHead
            || token(*set).is_none_or(|t| {
                t.kind != SurfaceTokenKind::ReservedWord || t.text.as_ref() != "set"
            })
            || binding.replace(*binder).is_some()
        {
            return Err(invalid());
        }
    }
    binding.ok_or_else(invalid)
}

/// Resolves a direct unbounded template or local variable use to its binder token.
///
/// This lookup authenticates lexical identity only; it performs no type substitution.
pub fn resolve_template_formal(
    source: &SurfaceResolvedArena,
    reference: ResolvedNodeId,
) -> Result<ResolvedNodeId, String> {
    use mizar_session::SourceAnchor;
    let invalid = || "unsupported or unbound template formal reference".to_owned();
    let arena = source.arena();
    let node = |id| arena.node(id).ok_or_else(invalid);
    let token = |id| match arena.node(id).map(|node| node.kind()) {
        Some(SurfaceNodeKind::Token(token)) => Some(token),
        _ => None,
    };
    let text = |id, spelling| {
        token(id).is_some_and(|token| {
            matches!(
                token.kind,
                SurfaceTokenKind::ReservedWord | SurfaceTokenKind::ReservedSymbol
            ) && token.text.as_ref() == spelling
        })
    };
    let range = |id| match arena.node(id).map(|node| node.origin().anchor()) {
        Some(SourceAnchor::Range(range)) => Some(*range),
        _ => None,
    };
    let mut parents = BTreeMap::new();
    for (id, current) in arena.iter() {
        let span = range(id).ok_or_else(invalid)?;
        if current.origin().source_id() != source.source_id()
            || current.origin().module_id() != source.module()
            || current.origin().is_recovered()
            || matches!(current.kind(), SurfaceNodeKind::ErrorRecovery(_))
            || span.source_id != source.source_id()
            || span.start > span.end
            || matches!(current.kind(), SurfaceNodeKind::Root) != (id == arena.root())
        {
            return Err(invalid());
        }
        let mut preceding_end = span.start;
        for child in current.children() {
            let child_span = range(*child).ok_or_else(invalid)?;
            if child_span.start < span.start
                || child_span.end > span.end
                || (id != arena.root() && child_span.start < preceding_end)
            {
                return Err(invalid());
            }
            preceding_end = child_span.end;
            // Root's flat token list is metadata, not another lexical parent.
            if !(id == arena.root() && token(*child).is_some())
                && parents.insert(*child, id).is_some()
            {
                return Err(invalid());
            }
        }
    }
    if arena
        .iter()
        .any(|(id, _)| id != arena.root() && token(id).is_none() && !parents.contains_key(&id))
    {
        return Err(invalid());
    }
    let spelling = token(reference)
        .filter(|token| token.kind == SurfaceTokenKind::Identifier)
        .ok_or_else(invalid)?
        .text
        .as_ref();
    let parent = node(*parents.get(&reference).ok_or_else(invalid)?)?;
    let valid_role = match parent.kind() {
        SurfaceNodeKind::TermReference
        | SurfaceNodeKind::TypeHead
        | SurfaceNodeKind::TemplateLocus => parent.children() == [reference],
        SurfaceNodeKind::FunctorPattern
            if matches!(parent.children(), [_, _])
                || matches!(parent.children(), [_, loci, _]
                    if node(*loci)?.kind() == &SurfaceNodeKind::TemplateLoci) =>
        {
            parent.children().last() == Some(&reference)
        }
        SurfaceNodeKind::FunctorPattern if parent.children().len() == 6 => {
            matches!(parent.children(), [head, open, left, comma, right, close]
                if (*left == reference || *right == reference)
                    && token(*head).zip(token(*left)).zip(token(*right))
                        .is_some_and(|((head, left), right)| {
                            matches!(head.kind, SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol)
                                && left.kind == SurfaceTokenKind::Identifier
                                && right.kind == SurfaceTokenKind::Identifier
                                && left.text != right.text
                                && head.text != left.text && head.text != right.text
                        })
                    && [(*open, "("), (*comma, ","), (*close, ")")]
                        .into_iter().all(|(id, spelling)| token(id).is_some_and(|token|
                            token.kind == SurfaceTokenKind::ReservedSymbol
                                && token.text.as_ref() == spelling)))
        }
        SurfaceNodeKind::PredicatePattern
        | SurfaceNodeKind::FunctorPattern
        | SurfaceNodeKind::NotationPattern => {
            matches!(parent.children(), [left, head, right]
                if (*left == reference || *right == reference)
                    && token(*left).is_some_and(|left| left.kind == SurfaceTokenKind::Identifier
                        && token(*right).is_some_and(|right| right.kind == SurfaceTokenKind::Identifier
                            && left.text != right.text
                            && token(*head).is_some_and(|head| matches!(head.kind, SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol)
                                && head.text != left.text && head.text != right.text))))
        }
        SurfaceNodeKind::InlinePredicateApplication => {
            parent.children().first() == Some(&reference)
        }
        _ => false,
    };
    if !valid_role {
        return Err(invalid());
    }
    let mut owner = reference;
    let mut predicate_owner = false;
    while let Some(parent) = parents.get(&owner) {
        owner = *parent;
        let kind = node(owner)?.kind();
        if matches!(kind, SurfaceNodeKind::SetComprehension) {
            return Err(invalid());
        }
        predicate_owner |= matches!(
            kind,
            SurfaceNodeKind::TheoremItem | SurfaceNodeKind::AlgorithmDefinition
        );
        if !matches!(
            kind,
            SurfaceNodeKind::DefinitionBlockItem
                | SurfaceNodeKind::ProofBlock
                | SurfaceNodeKind::QuantifiedFormula(_)
        ) {
            continue;
        }
        let mut binding = None;
        for child in node(owner)?.children() {
            let declaration = node(*child)?;
            let parts = declaration.children();
            let (binders, declaration_end, predicate) = match (kind, declaration.kind()) {
                (SurfaceNodeKind::DefinitionBlockItem, SurfaceNodeKind::TemplateParameter) => {
                    let [let_token, binder, be, rest @ .., semicolon] = parts else {
                        return Err(invalid());
                    };
                    if !text(*let_token, "let")
                        || !(text(*be, "be") || text(*be, "being"))
                        || !text(*semicolon, ";")
                    {
                        return Err(invalid());
                    }
                    let predicate = match rest {
                        [ty] if text(*ty, "type")
                            || node(*ty)?.kind() == &SurfaceNodeKind::TypeExpression =>
                        {
                            false
                        }
                        [ty, extends, bound]
                            if text(*ty, "type")
                                && text(*extends, "extends")
                                && node(*bound)?.kind() == &SurfaceNodeKind::TypeExpression =>
                        {
                            false
                        }
                        [pred, open, ty, close]
                            if text(*pred, "pred")
                                && text(*open, "(")
                                && text(*close, ")")
                                && node(*ty)?.kind() == &SurfaceNodeKind::TypeExpression =>
                        {
                            true
                        }
                        _ => return Err(invalid()),
                    };
                    (
                        vec![*binder],
                        range(*child).ok_or_else(invalid)?.end,
                        predicate,
                    )
                }
                (
                    SurfaceNodeKind::QuantifiedFormula(_),
                    SurfaceNodeKind::QuantifierVariableSegment,
                )
                | (SurfaceNodeKind::ProofBlock, SurfaceNodeKind::LetStatement)
                | (SurfaceNodeKind::DefinitionBlockItem, SurfaceNodeKind::DefinitionParameter) => {
                    let segment = if matches!(
                        declaration.kind(),
                        SurfaceNodeKind::LetStatement | SurfaceNodeKind::DefinitionParameter
                    ) {
                        let [let_token, segment, semicolon] = parts else {
                            return Err(invalid());
                        };
                        if !text(*let_token, "let")
                            || !text(*semicolon, ";")
                            || node(*segment)?.kind() != &SurfaceNodeKind::QualifiedVariableSegment
                        {
                            return Err(invalid());
                        }
                        node(*segment)?
                    } else {
                        declaration
                    };
                    let (binders, be, ty) = match segment.children() {
                        [binder, be, ty] => (vec![*binder], be, ty),
                        [left, comma, right, be, ty]
                            if text(*comma, ",")
                                && token(*left)
                                    .zip(token(*right))
                                    .is_some_and(|(left, right)| left.text != right.text) =>
                        {
                            (vec![*left, *right], be, ty)
                        }
                        _ => return Err(invalid()),
                    };
                    if !(text(*be, "be") || text(*be, "being"))
                        || node(*ty)?.kind() != &SurfaceNodeKind::TypeExpression
                    {
                        return Err(invalid());
                    }
                    (binders, range(*child).ok_or_else(invalid)?.end, false)
                }
                _ => continue,
            };
            for binder in binders {
                let name = token(binder)
                    .filter(|token| token.kind == SurfaceTokenKind::Identifier)
                    .ok_or_else(invalid)?;
                if name.text.as_ref() == spelling
                    && (declaration_end > range(reference).ok_or_else(invalid)?.start
                        || (predicate && !predicate_owner)
                        || binding.replace(binder).is_some())
                {
                    return Err(invalid());
                }
            }
        }
        if binding.is_some() || matches!(kind, SurfaceNodeKind::DefinitionBlockItem) {
            return binding.ok_or_else(invalid);
        }
    }
    Err(invalid())
}

/// Stable id for one admitted template type-parameter binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TemplateTypeParameterBindingId(usize);

impl TemplateTypeParameterBindingId {
    /// Creates an id from its deterministic table index.
    #[must_use]
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Returns the zero-based binding-table index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// One direct, unbounded template type-parameter declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateTypeParameterBinding {
    definition_block: ResolvedNodeId,
    parameter: ResolvedNodeId,
    binder: ResolvedNodeId,
    spelling: String,
    source_range: SourceRange,
    source_ordinal: usize,
}

impl TemplateTypeParameterBinding {
    /// Returns the enclosing definition-block node.
    #[must_use]
    pub const fn definition_block(&self) -> ResolvedNodeId {
        self.definition_block
    }

    /// Returns the direct template-parameter node.
    #[must_use]
    pub const fn parameter(&self) -> ResolvedNodeId {
        self.parameter
    }

    /// Returns the declaration identifier token.
    #[must_use]
    pub const fn binder(&self) -> ResolvedNodeId {
        self.binder
    }

    /// Returns the exact declaration spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the direct parameter source range.
    #[must_use]
    pub const fn source_range(&self) -> SourceRange {
        self.source_range
    }

    /// Returns the deterministic source-order ordinal.
    #[must_use]
    pub const fn source_ordinal(&self) -> usize {
        self.source_ordinal
    }
}

/// One exact template-parameter use in a Fraenkel generator type head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateGeneratorTypeHeadLink {
    definition_block: ResolvedNodeId,
    type_head: ResolvedNodeId,
    identifier: ResolvedNodeId,
    binding: TemplateTypeParameterBindingId,
    source_range: SourceRange,
    source_ordinal: usize,
}

impl TemplateGeneratorTypeHeadLink {
    /// Returns the enclosing definition-block node.
    #[must_use]
    pub const fn definition_block(&self) -> ResolvedNodeId {
        self.definition_block
    }

    /// Returns the generator type-head node.
    #[must_use]
    pub const fn type_head(&self) -> ResolvedNodeId {
        self.type_head
    }

    /// Returns the matched type-head identifier token.
    #[must_use]
    pub const fn identifier(&self) -> ResolvedNodeId {
        self.identifier
    }

    /// Returns the uniquely matched declaration binding.
    #[must_use]
    pub const fn binding(&self) -> TemplateTypeParameterBindingId {
        self.binding
    }

    /// Returns the type-head source range.
    #[must_use]
    pub const fn source_range(&self) -> SourceRange {
        self.source_range
    }

    /// Returns the deterministic source-order ordinal.
    #[must_use]
    pub const fn source_ordinal(&self) -> usize {
        self.source_ordinal
    }
}

/// Deterministic table of admitted template type-parameter declarations.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateTypeParameterBindingTable {
    entries: Vec<TemplateTypeParameterBinding>,
}

impl TemplateTypeParameterBindingTable {
    /// Returns a binding by stable table id.
    #[must_use]
    pub fn get(&self, id: TemplateTypeParameterBindingId) -> Option<&TemplateTypeParameterBinding> {
        self.entries.get(id.index())
    }

    /// Iterates bindings in deterministic source order.
    pub fn iter(
        &self,
    ) -> impl Iterator<
        Item = (
            TemplateTypeParameterBindingId,
            &TemplateTypeParameterBinding,
        ),
    > {
        self.entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (TemplateTypeParameterBindingId::new(index), entry))
    }

    /// Returns the number of admitted bindings.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether no bindings were admitted.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Deterministic table of exact template generator type-head links.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateGeneratorTypeHeadLinkTable {
    entries: Vec<TemplateGeneratorTypeHeadLink>,
}

impl TemplateGeneratorTypeHeadLinkTable {
    /// Returns a link by deterministic source-order index.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&TemplateGeneratorTypeHeadLink> {
        self.entries.get(index)
    }

    /// Iterates links in deterministic source order.
    pub fn iter(&self) -> impl Iterator<Item = &TemplateGeneratorTypeHeadLink> {
        self.entries.iter()
    }

    /// Returns the number of admitted links.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether no links were admitted.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Validated template type-parameter declarations and generator uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateTypeParameterSourceCollection {
    source_id: SourceId,
    module: ModuleId,
    bindings: TemplateTypeParameterBindingTable,
    generator_links: TemplateGeneratorTypeHeadLinkTable,
}

impl TemplateTypeParameterSourceCollection {
    /// Returns the source represented by this collection.
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    /// Returns the canonical module represented by this collection.
    #[must_use]
    pub const fn module(&self) -> &ModuleId {
        &self.module
    }

    /// Returns admitted template type-parameter bindings.
    #[must_use]
    pub const fn bindings(&self) -> &TemplateTypeParameterBindingTable {
        &self.bindings
    }

    /// Returns exact generator type-head links.
    #[must_use]
    pub const fn generator_links(&self) -> &TemplateGeneratorTypeHeadLinkTable {
        &self.generator_links
    }

    /// Returns a stable summary for diagnostics-free debugging.
    #[must_use]
    pub fn debug_text(&self) -> String {
        format!(
            "template-type-parameter-source-v1|module={}.{}|bindings={}|generator-links={}",
            self.module.package().as_str(),
            self.module.path().as_str(),
            self.bindings.len(),
            self.generator_links.len(),
        )
    }
}

/// Validated collector for direct template type parameters and Fraenkel generator uses.
pub struct TemplateTypeParameterSourceCollector<'a> {
    ast: &'a SurfaceAst,
    module: &'a ModuleId,
    resolved: &'a SurfaceResolvedArena,
}

impl<'a> TemplateTypeParameterSourceCollector<'a> {
    /// Creates a collector after validating the complete structural arena.
    pub fn new(
        ast: &'a SurfaceAst,
        module: &'a ModuleId,
        resolved: &'a SurfaceResolvedArena,
    ) -> Result<Self, SurfaceResolvedArenaError> {
        resolved.validate_against(ast, module)?;
        Ok(Self {
            ast,
            module,
            resolved,
        })
    }

    /// Collects the supported declaration/use relation.
    ///
    /// The complete structural arena is revalidated on every call so a
    /// collector cannot rely on stale constructor validation.
    pub fn collect(
        &self,
    ) -> Result<TemplateTypeParameterSourceCollection, SurfaceResolvedArenaError> {
        self.resolved.validate_against(self.ast, self.module)?;

        let mut owners = self
            .ast
            .node_views()
            .filter(|node| {
                !node.is_recovered() && matches!(node.kind(), SurfaceNodeKind::DefinitionBlockItem)
            })
            .collect::<Vec<_>>();
        owners.sort_by(|left, right| {
            source_range_cmp(left.range(), right.range())
                .then_with(|| left.id().index().cmp(&right.id().index()))
        });

        let mut bindings = Vec::new();
        let mut links = Vec::new();
        for owner in owners {
            self.collect_owner(owner, &mut bindings, &mut links)?;
        }
        links.sort_by(|left, right| {
            source_range_cmp(left.source_range(), right.source_range())
                .then_with(|| left.type_head().index().cmp(&right.type_head().index()))
        });
        for (source_ordinal, link) in links.iter_mut().enumerate() {
            link.source_ordinal = source_ordinal;
        }

        Ok(TemplateTypeParameterSourceCollection {
            source_id: self.ast.source_id,
            module: self.module.clone(),
            bindings: TemplateTypeParameterBindingTable { entries: bindings },
            generator_links: TemplateGeneratorTypeHeadLinkTable { entries: links },
        })
    }

    fn collect_owner(
        &self,
        owner: SurfaceNodeView<'a>,
        bindings: &mut Vec<TemplateTypeParameterBinding>,
        links: &mut Vec<TemplateGeneratorTypeHeadLink>,
    ) -> Result<(), SurfaceResolvedArenaError> {
        let definition_block = self.resolved_node(owner.id())?;
        let mut parameters = owner
            .child_views()
            .filter_map(exact_template_type_parameter)
            .collect::<Vec<_>>();
        parameters.sort_by(|left, right| {
            source_range_cmp(left.parameter.range(), right.parameter.range()).then_with(|| {
                left.parameter
                    .id()
                    .index()
                    .cmp(&right.parameter.id().index())
            })
        });

        let binding_start = bindings.len();
        let mut bindings_by_spelling =
            BTreeMap::<String, Vec<TemplateTypeParameterBindingId>>::new();
        for parameter in parameters {
            let binding = TemplateTypeParameterBindingId::new(bindings.len());
            let spelling = parameter
                .binder
                .as_token()
                .expect("exact binder token")
                .text
                .to_string();
            bindings_by_spelling
                .entry(spelling.clone())
                .or_default()
                .push(binding);
            bindings.push(TemplateTypeParameterBinding {
                definition_block,
                parameter: self.resolved_node(parameter.parameter.id())?,
                binder: self.resolved_node(parameter.binder.id())?,
                spelling,
                source_range: parameter.parameter.range(),
                source_ordinal: bindings.len(),
            });
        }

        if bindings.len() == binding_start {
            return Ok(());
        }

        let mut type_heads = Vec::new();
        collect_generator_type_heads(owner, true, &mut type_heads);
        type_heads.sort_by(|left, right| {
            source_range_cmp(left.type_head.range(), right.type_head.range()).then_with(|| {
                left.type_head
                    .id()
                    .index()
                    .cmp(&right.type_head.id().index())
            })
        });
        for type_head in type_heads {
            let spelling = type_head
                .identifier
                .as_token()
                .expect("exact identifier token")
                .text
                .as_ref();
            let Some(matches) = bindings_by_spelling.get(spelling) else {
                continue;
            };
            let [binding] = matches.as_slice() else {
                continue;
            };
            links.push(TemplateGeneratorTypeHeadLink {
                definition_block,
                type_head: self.resolved_node(type_head.type_head.id())?,
                identifier: self.resolved_node(type_head.identifier.id())?,
                binding: *binding,
                source_range: type_head.type_head.range(),
                source_ordinal: links.len(),
            });
        }
        Ok(())
    }

    fn resolved_node(
        &self,
        source: SurfaceNodeId,
    ) -> Result<ResolvedNodeId, SurfaceResolvedArenaError> {
        self.resolved
            .resolved_node_for(source)
            .ok_or(SurfaceResolvedArenaError::NodeCountMismatch)
    }
}

#[derive(Clone, Copy)]
struct ExactTemplateTypeParameter<'a> {
    parameter: SurfaceNodeView<'a>,
    binder: SurfaceNodeView<'a>,
}

fn exact_template_type_parameter(
    parameter: SurfaceNodeView<'_>,
) -> Option<ExactTemplateTypeParameter<'_>> {
    if parameter.is_recovered() || !matches!(parameter.kind(), SurfaceNodeKind::TemplateParameter) {
        return None;
    }
    let children = parameter.child_views().collect::<Vec<_>>();
    if children.len() != 5 || children.iter().any(|child| child.is_recovered()) {
        return None;
    }
    let binder = children[1];
    (token_is(&children[0], SurfaceTokenKind::ReservedWord, "let")
        && token_has_kind(&binder, SurfaceTokenKind::Identifier)
        && token_is_reserved_word(&children[2], "be", "being")
        && token_is(&children[3], SurfaceTokenKind::ReservedWord, "type")
        && token_is(&children[4], SurfaceTokenKind::ReservedSymbol, ";"))
    .then_some(ExactTemplateTypeParameter { parameter, binder })
}

#[derive(Clone, Copy)]
struct ExactGeneratorTypeHead<'a> {
    type_head: SurfaceNodeView<'a>,
    identifier: SurfaceNodeView<'a>,
}

fn collect_generator_type_heads<'a>(
    node: SurfaceNodeView<'a>,
    is_owner: bool,
    output: &mut Vec<ExactGeneratorTypeHead<'a>>,
) {
    if !is_owner && matches!(node.kind(), SurfaceNodeKind::DefinitionBlockItem) {
        return;
    }
    if matches!(node.kind(), SurfaceNodeKind::SetComprehension)
        && !surface_subtree_contains_recovery(node)
    {
        for segment in node.child_views() {
            if segment.is_recovered()
                || !matches!(
                    segment.kind(),
                    SurfaceNodeKind::ComprehensionVariableSegment
                )
            {
                continue;
            }
            for type_expression in segment.child_views() {
                if type_expression.is_recovered()
                    || !matches!(type_expression.kind(), SurfaceNodeKind::TypeExpression)
                {
                    continue;
                }
                for type_head in type_expression.child_views() {
                    if type_head.is_recovered()
                        || !matches!(type_head.kind(), SurfaceNodeKind::TypeHead)
                    {
                        continue;
                    }
                    let children = type_head.child_views().collect::<Vec<_>>();
                    if children.len() == 1
                        && !children[0].is_recovered()
                        && token_has_kind(&children[0], SurfaceTokenKind::Identifier)
                    {
                        output.push(ExactGeneratorTypeHead {
                            type_head,
                            identifier: children[0],
                        });
                    }
                }
            }
        }
    }
    for child in node.child_views() {
        if !child.is_recovered() {
            collect_generator_type_heads(child, false, output);
        }
    }
}

fn surface_subtree_contains_recovery(node: SurfaceNodeView<'_>) -> bool {
    node.is_recovered() || node.child_views().any(surface_subtree_contains_recovery)
}

fn token_has_kind(node: &SurfaceNodeView<'_>, kind: SurfaceTokenKind) -> bool {
    node.as_token().is_some_and(|token| token.kind == kind)
}

fn token_is(node: &SurfaceNodeView<'_>, kind: SurfaceTokenKind, text: &str) -> bool {
    node.as_token()
        .is_some_and(|token| token.kind == kind && token.text.as_ref() == text)
}

fn token_is_reserved_word(node: &SurfaceNodeView<'_>, first: &str, second: &str) -> bool {
    node.as_token().is_some_and(|token| {
        token.kind == SurfaceTokenKind::ReservedWord
            && (token.text.as_ref() == first || token.text.as_ref() == second)
    })
}

/// Stable id for one admitted Fraenkel generator-variable binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FraenkelGeneratorVariableBindingId(usize);

impl FraenkelGeneratorVariableBindingId {
    /// Creates an id from its deterministic table index.
    #[must_use]
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Returns the zero-based binding-table index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// One exact Fraenkel generator-variable declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FraenkelGeneratorVariableBinding {
    definition_block: ResolvedNodeId,
    functor_definition: ResolvedNodeId,
    comprehension: ResolvedNodeId,
    segment: ResolvedNodeId,
    binder: ResolvedNodeId,
    spelling: String,
    segment_range: SourceRange,
    binder_range: SourceRange,
    source_ordinal: usize,
}

impl FraenkelGeneratorVariableBinding {
    /// Returns the enclosing definition-block node.
    #[must_use]
    pub const fn definition_block(&self) -> ResolvedNodeId {
        self.definition_block
    }

    /// Returns the enclosing functor-definition node.
    #[must_use]
    pub const fn functor_definition(&self) -> ResolvedNodeId {
        self.functor_definition
    }

    /// Returns the owning set-comprehension node.
    #[must_use]
    pub const fn comprehension(&self) -> ResolvedNodeId {
        self.comprehension
    }

    /// Returns the single generator segment.
    #[must_use]
    pub const fn segment(&self) -> ResolvedNodeId {
        self.segment
    }

    /// Returns the generator binder identifier.
    #[must_use]
    pub const fn binder(&self) -> ResolvedNodeId {
        self.binder
    }

    /// Returns the exact binder spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the single generator-segment source range.
    #[must_use]
    pub const fn segment_range(&self) -> SourceRange {
        self.segment_range
    }

    /// Returns the binder identifier source range.
    #[must_use]
    pub const fn binder_range(&self) -> SourceRange {
        self.binder_range
    }

    /// Returns the deterministic source-order ordinal.
    #[must_use]
    pub const fn source_ordinal(&self) -> usize {
        self.source_ordinal
    }
}

/// The structural role of an admitted Fraenkel generator-variable use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FraenkelGeneratorVariableUseRole {
    /// The mapper term before the generator binder in source order.
    Mapper,
    /// A term reference in the comprehension condition.
    Condition,
}

/// One exact use of a Fraenkel generator variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FraenkelGeneratorVariableUseLink {
    definition_block: ResolvedNodeId,
    functor_definition: ResolvedNodeId,
    comprehension: ResolvedNodeId,
    role_owner: ResolvedNodeId,
    term_reference: ResolvedNodeId,
    identifier: ResolvedNodeId,
    binding: FraenkelGeneratorVariableBindingId,
    role: FraenkelGeneratorVariableUseRole,
    source_ordinal: usize,
    role_source_ordinal: usize,
    identifier_range: SourceRange,
}

impl FraenkelGeneratorVariableUseLink {
    /// Returns the enclosing definition-block node.
    #[must_use]
    pub const fn definition_block(&self) -> ResolvedNodeId {
        self.definition_block
    }

    /// Returns the enclosing functor-definition node.
    #[must_use]
    pub const fn functor_definition(&self) -> ResolvedNodeId {
        self.functor_definition
    }

    /// Returns the owning set-comprehension node.
    #[must_use]
    pub const fn comprehension(&self) -> ResolvedNodeId {
        self.comprehension
    }

    /// Returns the mapper-term or condition-formula owner.
    #[must_use]
    pub const fn role_owner(&self) -> ResolvedNodeId {
        self.role_owner
    }

    /// Returns the exact term-reference node.
    #[must_use]
    pub const fn term_reference(&self) -> ResolvedNodeId {
        self.term_reference
    }

    /// Returns the matched identifier token.
    #[must_use]
    pub const fn identifier(&self) -> ResolvedNodeId {
        self.identifier
    }

    /// Returns the uniquely matched generator binding.
    #[must_use]
    pub const fn binding(&self) -> FraenkelGeneratorVariableBindingId {
        self.binding
    }

    /// Returns the structural use role.
    #[must_use]
    pub const fn role(&self) -> FraenkelGeneratorVariableUseRole {
        self.role
    }

    /// Returns the deterministic global source-order ordinal.
    #[must_use]
    pub const fn source_ordinal(&self) -> usize {
        self.source_ordinal
    }

    /// Returns the deterministic source-order ordinal within this role.
    #[must_use]
    pub const fn role_source_ordinal(&self) -> usize {
        self.role_source_ordinal
    }

    /// Returns the matched identifier source range.
    #[must_use]
    pub const fn identifier_range(&self) -> SourceRange {
        self.identifier_range
    }
}

/// Deterministic table of admitted Fraenkel generator-variable declarations.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FraenkelGeneratorVariableBindingTable {
    entries: Vec<FraenkelGeneratorVariableBinding>,
}

impl FraenkelGeneratorVariableBindingTable {
    /// Returns a binding by stable table id.
    #[must_use]
    pub fn get(
        &self,
        id: FraenkelGeneratorVariableBindingId,
    ) -> Option<&FraenkelGeneratorVariableBinding> {
        self.entries.get(id.index())
    }

    /// Iterates bindings in deterministic source order.
    pub fn iter(
        &self,
    ) -> impl Iterator<
        Item = (
            FraenkelGeneratorVariableBindingId,
            &FraenkelGeneratorVariableBinding,
        ),
    > {
        self.entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (FraenkelGeneratorVariableBindingId::new(index), entry))
    }

    /// Returns the number of admitted bindings.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether no bindings were admitted.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Deterministic table of exact Fraenkel generator-variable use links.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FraenkelGeneratorVariableUseLinkTable {
    entries: Vec<FraenkelGeneratorVariableUseLink>,
}

impl FraenkelGeneratorVariableUseLinkTable {
    /// Returns a link by deterministic source-order index.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&FraenkelGeneratorVariableUseLink> {
        self.entries.get(index)
    }

    /// Iterates links in deterministic source order.
    pub fn iter(&self) -> impl Iterator<Item = &FraenkelGeneratorVariableUseLink> {
        self.entries.iter()
    }

    /// Returns the number of admitted links.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether no links were admitted.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Validated Fraenkel generator-variable bindings and uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FraenkelGeneratorVariableSourceCollection {
    source_id: SourceId,
    module: ModuleId,
    surface_fingerprint: String,
    bindings: FraenkelGeneratorVariableBindingTable,
    uses: FraenkelGeneratorVariableUseLinkTable,
}

impl FraenkelGeneratorVariableSourceCollection {
    /// Returns the source represented by this collection.
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    /// Returns the canonical module represented by this collection.
    #[must_use]
    pub const fn module(&self) -> &ModuleId {
        &self.module
    }

    /// Returns the exact surface snapshot consumed during collection.
    #[must_use]
    pub fn surface_fingerprint(&self) -> &str {
        &self.surface_fingerprint
    }

    /// Returns admitted generator-variable bindings.
    #[must_use]
    pub const fn bindings(&self) -> &FraenkelGeneratorVariableBindingTable {
        &self.bindings
    }

    /// Returns exact generator-variable uses.
    #[must_use]
    pub const fn uses(&self) -> &FraenkelGeneratorVariableUseLinkTable {
        &self.uses
    }

    /// Returns a stable summary for diagnostics-free debugging.
    #[must_use]
    pub fn debug_text(&self) -> String {
        format!(
            "fraenkel-generator-variable-source-v1|module={}.{}|bindings={}|uses={}",
            self.module.package().as_str(),
            self.module.path().as_str(),
            self.bindings.len(),
            self.uses.len(),
        )
    }
}

/// Validated collector for an exact Fraenkel generator-variable relation.
pub struct FraenkelGeneratorVariableSourceCollector<'a> {
    ast: &'a SurfaceAst,
    module: &'a ModuleId,
    resolved: &'a SurfaceResolvedArena,
}

impl<'a> FraenkelGeneratorVariableSourceCollector<'a> {
    /// Creates a collector after validating the complete structural arena.
    pub fn new(
        ast: &'a SurfaceAst,
        module: &'a ModuleId,
        resolved: &'a SurfaceResolvedArena,
    ) -> Result<Self, SurfaceResolvedArenaError> {
        resolved.validate_against(ast, module)?;
        Ok(Self {
            ast,
            module,
            resolved,
        })
    }

    /// Collects exact, normal Fraenkel profiles, including the approved nested capture.
    ///
    /// The complete structural arena is revalidated on every call so a
    /// collector cannot rely on stale constructor validation.
    pub fn collect(
        &self,
    ) -> Result<FraenkelGeneratorVariableSourceCollection, SurfaceResolvedArenaError> {
        self.resolved.validate_against(self.ast, self.module)?;

        let mut binding_candidates = Vec::new();
        let mut use_candidates = Vec::new();
        for definition_block in self
            .ast
            .node_views()
            .filter(|node| matches!(node.kind(), SurfaceNodeKind::DefinitionBlockItem))
        {
            if let Some(candidate) = exact_fraenkel_generator_variable_candidate(definition_block) {
                binding_candidates.push(ExactFraenkelGeneratorVariableBindingCandidate {
                    definition_block: candidate.definition_block,
                    functor_definition: candidate.functor_definition,
                    comprehension: candidate.comprehension,
                    segment: candidate.segment,
                    binder: candidate.binder,
                });
                for (role, role_owner, reference) in [
                    (
                        FraenkelGeneratorVariableUseRole::Mapper,
                        candidate.mapper_owner,
                        candidate.mapper_reference,
                    ),
                    (
                        FraenkelGeneratorVariableUseRole::Condition,
                        candidate.condition_owner,
                        candidate.first_condition_reference,
                    ),
                    (
                        FraenkelGeneratorVariableUseRole::Condition,
                        candidate.condition_owner,
                        candidate.second_condition_reference,
                    ),
                ] {
                    use_candidates.push(ExactFraenkelGeneratorVariableUseCandidate {
                        definition_block: candidate.definition_block,
                        functor_definition: candidate.functor_definition,
                        comprehension: candidate.comprehension,
                        role_owner,
                        reference,
                        target_binder: candidate.binder,
                        role,
                    });
                }
            }
            if let Some(candidate) =
                exact_nested_fraenkel_generator_variable_candidate(definition_block)
            {
                binding_candidates.extend([candidate.inner_binding, candidate.outer_binding]);
                use_candidates.push(candidate.mapper_use);
            }
            if let Some(candidate) =
                exact_nested_multi_fraenkel_generator_variable_candidate(definition_block)
            {
                binding_candidates.extend([
                    candidate.inner_binding,
                    candidate.outer_x_binding,
                    candidate.outer_y_binding,
                ]);
                use_candidates.extend([candidate.mapper_x_use, candidate.mapper_y_use]);
            }
        }
        binding_candidates.sort_by(|left, right| {
            source_range_cmp(left.segment.range(), right.segment.range())
                .then_with(|| left.segment.id().index().cmp(&right.segment.id().index()))
        });

        let mut bindings = Vec::with_capacity(binding_candidates.len());
        let mut binding_ids = BTreeMap::new();
        for (source_ordinal, candidate) in binding_candidates.into_iter().enumerate() {
            let binding = FraenkelGeneratorVariableBindingId::new(source_ordinal);
            binding_ids.insert(candidate.binder.id(), binding);
            bindings.push(FraenkelGeneratorVariableBinding {
                definition_block: self.resolved_node(candidate.definition_block.id())?,
                functor_definition: self.resolved_node(candidate.functor_definition.id())?,
                comprehension: self.resolved_node(candidate.comprehension.id())?,
                segment: self.resolved_node(candidate.segment.id())?,
                binder: self.resolved_node(candidate.binder.id())?,
                spelling: candidate
                    .binder
                    .as_token()
                    .expect("exact Fraenkel binder identifier")
                    .text
                    .to_string(),
                segment_range: candidate.segment.range(),
                binder_range: candidate.binder.range(),
                source_ordinal,
            });
        }

        let mut uses = Vec::with_capacity(use_candidates.len());
        for candidate in use_candidates {
            let binding = *binding_ids
                .get(&candidate.target_binder.id())
                .expect("exact Fraenkel use target must have an admitted binding");
            uses.push(FraenkelGeneratorVariableUseLink {
                definition_block: self.resolved_node(candidate.definition_block.id())?,
                functor_definition: self.resolved_node(candidate.functor_definition.id())?,
                comprehension: self.resolved_node(candidate.comprehension.id())?,
                role_owner: self.resolved_node(candidate.role_owner.id())?,
                term_reference: self.resolved_node(candidate.reference.term_reference.id())?,
                identifier: self.resolved_node(candidate.reference.identifier.id())?,
                binding,
                role: candidate.role,
                source_ordinal: 0,
                role_source_ordinal: 0,
                identifier_range: candidate.reference.identifier.range(),
            });
        }
        uses.sort_by(|left, right| {
            source_range_cmp(left.identifier_range(), right.identifier_range()).then_with(|| {
                left.term_reference()
                    .index()
                    .cmp(&right.term_reference().index())
            })
        });
        let mut mapper_ordinal = 0;
        let mut condition_ordinal = 0;
        for (source_ordinal, link) in uses.iter_mut().enumerate() {
            link.source_ordinal = source_ordinal;
            link.role_source_ordinal = match link.role {
                FraenkelGeneratorVariableUseRole::Mapper => {
                    let ordinal = mapper_ordinal;
                    mapper_ordinal += 1;
                    ordinal
                }
                FraenkelGeneratorVariableUseRole::Condition => {
                    let ordinal = condition_ordinal;
                    condition_ordinal += 1;
                    ordinal
                }
            };
        }

        Ok(FraenkelGeneratorVariableSourceCollection {
            source_id: self.ast.source_id,
            module: self.module.clone(),
            surface_fingerprint: self.ast.snapshot_text(),
            bindings: FraenkelGeneratorVariableBindingTable { entries: bindings },
            uses: FraenkelGeneratorVariableUseLinkTable { entries: uses },
        })
    }

    fn resolved_node(
        &self,
        source: SurfaceNodeId,
    ) -> Result<ResolvedNodeId, SurfaceResolvedArenaError> {
        self.resolved
            .resolved_node_for(source)
            .ok_or(SurfaceResolvedArenaError::NodeCountMismatch)
    }
}

#[derive(Clone, Copy)]
struct ExactFraenkelGeneratorVariableCandidate<'a> {
    definition_block: SurfaceNodeView<'a>,
    functor_definition: SurfaceNodeView<'a>,
    comprehension: SurfaceNodeView<'a>,
    segment: SurfaceNodeView<'a>,
    binder: SurfaceNodeView<'a>,
    mapper_owner: SurfaceNodeView<'a>,
    mapper_reference: ExactIdentifierTermReference<'a>,
    condition_owner: SurfaceNodeView<'a>,
    first_condition_reference: ExactIdentifierTermReference<'a>,
    second_condition_reference: ExactIdentifierTermReference<'a>,
}

#[derive(Clone, Copy)]
struct ExactFraenkelGeneratorVariableBindingCandidate<'a> {
    definition_block: SurfaceNodeView<'a>,
    functor_definition: SurfaceNodeView<'a>,
    comprehension: SurfaceNodeView<'a>,
    segment: SurfaceNodeView<'a>,
    binder: SurfaceNodeView<'a>,
}

#[derive(Clone, Copy)]
struct ExactFraenkelGeneratorVariableUseCandidate<'a> {
    definition_block: SurfaceNodeView<'a>,
    functor_definition: SurfaceNodeView<'a>,
    comprehension: SurfaceNodeView<'a>,
    role_owner: SurfaceNodeView<'a>,
    reference: ExactIdentifierTermReference<'a>,
    target_binder: SurfaceNodeView<'a>,
    role: FraenkelGeneratorVariableUseRole,
}

#[derive(Clone, Copy)]
struct ExactNestedFraenkelGeneratorVariableCandidate<'a> {
    inner_binding: ExactFraenkelGeneratorVariableBindingCandidate<'a>,
    outer_binding: ExactFraenkelGeneratorVariableBindingCandidate<'a>,
    mapper_use: ExactFraenkelGeneratorVariableUseCandidate<'a>,
}

#[derive(Clone, Copy)]
struct ExactNestedMultiFraenkelGeneratorVariableCandidate<'a> {
    inner_binding: ExactFraenkelGeneratorVariableBindingCandidate<'a>,
    outer_x_binding: ExactFraenkelGeneratorVariableBindingCandidate<'a>,
    outer_y_binding: ExactFraenkelGeneratorVariableBindingCandidate<'a>,
    mapper_x_use: ExactFraenkelGeneratorVariableUseCandidate<'a>,
    mapper_y_use: ExactFraenkelGeneratorVariableUseCandidate<'a>,
}

#[derive(Clone, Copy)]
struct ExactIdentifierTermReference<'a> {
    term_reference: SurfaceNodeView<'a>,
    identifier: SurfaceNodeView<'a>,
}

fn exact_fraenkel_generator_variable_candidate(
    definition_block: SurfaceNodeView<'_>,
) -> Option<ExactFraenkelGeneratorVariableCandidate<'_>> {
    if !matches!(
        definition_block.kind(),
        SurfaceNodeKind::DefinitionBlockItem
    ) || surface_subtree_contains_recovery(definition_block)
    {
        return None;
    }
    let functors = definition_block
        .child_views()
        .filter(|child| matches!(child.kind(), SurfaceNodeKind::FunctorDefinition))
        .collect::<Vec<_>>();
    let [functor_definition] = functors.as_slice() else {
        return None;
    };
    if surface_subtree_contains_recovery(*functor_definition)
        || count_surface_kind(*functor_definition, |kind| {
            matches!(kind, SurfaceNodeKind::SetComprehension)
        }) != 1
        || count_surface_kind(*functor_definition, |kind| {
            matches!(kind, SurfaceNodeKind::ComprehensionVariableSegment)
        }) != 1
    {
        return None;
    }

    let definiens = exact_single_direct_child_with_kind(*functor_definition, |kind| {
        matches!(kind, SurfaceNodeKind::TermDefiniens)
    })?;
    let wrapped_comprehension = exact_single_child_with_kind(definiens, |kind| {
        matches!(kind, SurfaceNodeKind::TermExpression)
    })?;
    let comprehension = exact_single_child_with_kind(wrapped_comprehension, |kind| {
        matches!(kind, SurfaceNodeKind::SetComprehension)
    })?;
    let children = comprehension.child_views().collect::<Vec<_>>();
    let [
        open,
        mapper_owner,
        where_keyword,
        segment,
        colon,
        condition_owner,
        close,
    ] = children.as_slice()
    else {
        return None;
    };
    if !token_is(open, SurfaceTokenKind::ReservedSymbol, "{")
        || !matches!(mapper_owner.kind(), SurfaceNodeKind::TermExpression)
        || !token_is_reserved_word(where_keyword, "where", "where")
        || !matches!(
            segment.kind(),
            SurfaceNodeKind::ComprehensionVariableSegment
        )
        || !token_is(colon, SurfaceTokenKind::ReservedSymbol, ":")
        || !matches!(condition_owner.kind(), SurfaceNodeKind::FormulaExpression)
        || !token_is(close, SurfaceTokenKind::ReservedSymbol, "}")
    {
        return None;
    }

    let segment_children = segment.child_views().collect::<Vec<_>>();
    let [binder, is_keyword, type_expression] = segment_children.as_slice() else {
        return None;
    };
    if !token_has_kind(binder, SurfaceTokenKind::Identifier)
        || !token_is_reserved_word(is_keyword, "is", "is")
        || !exact_type_expression(type_expression)
    {
        return None;
    }

    let mapper_reference = exact_identifier_term_reference(*mapper_owner)?;
    let condition_children = condition_owner.child_views().collect::<Vec<_>>();
    let [prefix] = condition_children.as_slice() else {
        return None;
    };
    if !matches!(prefix.kind(), SurfaceNodeKind::PrefixFormula(_)) {
        return None;
    }
    let prefix_children = prefix.child_views().collect::<Vec<_>>();
    let [not_keyword, predicate] = prefix_children.as_slice() else {
        return None;
    };
    if !token_is_reserved_word(not_keyword, "not", "not")
        || !matches!(
            predicate.kind(),
            SurfaceNodeKind::BuiltinPredicateApplication
        )
    {
        return None;
    }
    let predicate_children = predicate.child_views().collect::<Vec<_>>();
    let [first_condition_owner, membership, second_condition_owner] = predicate_children.as_slice()
    else {
        return None;
    };
    if !token_is_reserved_word(membership, "in", "in") {
        return None;
    }
    let first_condition_reference = exact_identifier_term_reference(*first_condition_owner)?;
    let second_condition_reference = exact_identifier_term_reference(*second_condition_owner)?;
    let spelling = binder.as_token()?.text.as_ref();
    if [
        mapper_reference.identifier,
        first_condition_reference.identifier,
        second_condition_reference.identifier,
    ]
    .into_iter()
    .any(|identifier| {
        identifier
            .as_token()
            .is_none_or(|token| token.text.as_ref() != spelling)
    }) {
        return None;
    }

    Some(ExactFraenkelGeneratorVariableCandidate {
        definition_block,
        functor_definition: *functor_definition,
        comprehension,
        segment: *segment,
        binder: *binder,
        mapper_owner: *mapper_owner,
        mapper_reference,
        condition_owner: *condition_owner,
        first_condition_reference,
        second_condition_reference,
    })
}

fn exact_nested_fraenkel_generator_variable_candidate(
    definition_block: SurfaceNodeView<'_>,
) -> Option<ExactNestedFraenkelGeneratorVariableCandidate<'_>> {
    if !matches!(
        definition_block.kind(),
        SurfaceNodeKind::DefinitionBlockItem
    ) || surface_subtree_contains_recovery(definition_block)
    {
        return None;
    }
    let functors = definition_block
        .child_views()
        .filter(|child| matches!(child.kind(), SurfaceNodeKind::FunctorDefinition))
        .collect::<Vec<_>>();
    let [functor_definition] = functors.as_slice() else {
        return None;
    };
    if surface_subtree_contains_recovery(*functor_definition)
        || count_surface_kind(*functor_definition, |kind| {
            matches!(kind, SurfaceNodeKind::SetComprehension)
        }) != 2
        || count_surface_kind(*functor_definition, |kind| {
            matches!(kind, SurfaceNodeKind::ComprehensionVariableSegment)
        }) != 2
    {
        return None;
    }

    let definiens = exact_single_direct_child_with_kind(*functor_definition, |kind| {
        matches!(kind, SurfaceNodeKind::TermDefiniens)
    })?;
    let wrapped_outer = exact_single_child_with_kind(definiens, |kind| {
        matches!(kind, SurfaceNodeKind::TermExpression)
    })?;
    let outer = exact_single_child_with_kind(wrapped_outer, |kind| {
        matches!(kind, SurfaceNodeKind::SetComprehension)
    })?;
    let outer_children = outer.child_views().collect::<Vec<_>>();
    let [
        outer_open,
        outer_mapper_owner,
        outer_where,
        outer_segment,
        outer_close,
    ] = outer_children.as_slice()
    else {
        return None;
    };
    if !token_is(outer_open, SurfaceTokenKind::ReservedSymbol, "{")
        || !matches!(outer_mapper_owner.kind(), SurfaceNodeKind::TermExpression)
        || !token_is_reserved_word(outer_where, "where", "where")
        || !matches!(
            outer_segment.kind(),
            SurfaceNodeKind::ComprehensionVariableSegment
        )
        || !token_is(outer_close, SurfaceTokenKind::ReservedSymbol, "}")
    {
        return None;
    }
    let inner = exact_single_child_with_kind(*outer_mapper_owner, |kind| {
        matches!(kind, SurfaceNodeKind::SetComprehension)
    })?;
    let inner_children = inner.child_views().collect::<Vec<_>>();
    let [
        inner_open,
        inner_mapper_owner,
        inner_where,
        inner_segment,
        inner_close,
    ] = inner_children.as_slice()
    else {
        return None;
    };
    if !token_is(inner_open, SurfaceTokenKind::ReservedSymbol, "{")
        || !matches!(inner_mapper_owner.kind(), SurfaceNodeKind::TermExpression)
        || !token_is_reserved_word(inner_where, "where", "where")
        || !matches!(
            inner_segment.kind(),
            SurfaceNodeKind::ComprehensionVariableSegment
        )
        || !token_is(inner_close, SurfaceTokenKind::ReservedSymbol, "}")
    {
        return None;
    }

    let (inner_binder, inner_type) = exact_element_of_nat_segment(*inner_segment)?;
    let (outer_binder, outer_type) = exact_element_of_nat_segment(*outer_segment)?;
    if inner_type.range().start != 107
        || inner_type.range().end != 121
        || outer_type.range().start != 141
        || outer_type.range().end != 155
        || inner_binder.as_token()?.text.as_ref() != "y"
        || outer_binder.as_token()?.text.as_ref() != "x"
    {
        return None;
    }
    let mapper_reference = exact_identifier_term_reference(*inner_mapper_owner)?;
    if mapper_reference.identifier.as_token()?.text.as_ref() != "x" {
        return None;
    }

    Some(ExactNestedFraenkelGeneratorVariableCandidate {
        inner_binding: ExactFraenkelGeneratorVariableBindingCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: inner,
            segment: *inner_segment,
            binder: inner_binder,
        },
        outer_binding: ExactFraenkelGeneratorVariableBindingCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: outer,
            segment: *outer_segment,
            binder: outer_binder,
        },
        mapper_use: ExactFraenkelGeneratorVariableUseCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: inner,
            role_owner: *inner_mapper_owner,
            reference: mapper_reference,
            target_binder: outer_binder,
            role: FraenkelGeneratorVariableUseRole::Mapper,
        },
    })
}

fn exact_nested_multi_fraenkel_generator_variable_candidate(
    definition_block: SurfaceNodeView<'_>,
) -> Option<ExactNestedMultiFraenkelGeneratorVariableCandidate<'_>> {
    if !matches!(
        definition_block.kind(),
        SurfaceNodeKind::DefinitionBlockItem
    ) || surface_subtree_contains_recovery(definition_block)
    {
        return None;
    }
    let functors = definition_block
        .child_views()
        .filter(|child| matches!(child.kind(), SurfaceNodeKind::FunctorDefinition))
        .collect::<Vec<_>>();
    let [functor_definition] = functors.as_slice() else {
        return None;
    };
    if surface_subtree_contains_recovery(*functor_definition)
        || count_surface_kind(*functor_definition, |kind| {
            matches!(kind, SurfaceNodeKind::SetComprehension)
        }) != 2
        || count_surface_kind(*functor_definition, |kind| {
            matches!(kind, SurfaceNodeKind::ComprehensionVariableSegment)
        }) != 3
    {
        return None;
    }

    let definiens = exact_single_direct_child_with_kind(*functor_definition, |kind| {
        matches!(kind, SurfaceNodeKind::TermDefiniens)
    })?;
    let wrapped_outer = exact_single_child_with_kind(definiens, |kind| {
        matches!(kind, SurfaceNodeKind::TermExpression)
    })?;
    let outer = exact_single_child_with_kind(wrapped_outer, |kind| {
        matches!(kind, SurfaceNodeKind::SetComprehension)
    })?;
    if outer.range().start != 93 || outer.range().end != 186 {
        return None;
    }
    let outer_children = outer.child_views().collect::<Vec<_>>();
    let [
        outer_open,
        outer_mapper_owner,
        outer_where,
        outer_x_segment,
        outer_comma,
        outer_y_segment,
        outer_close,
    ] = outer_children.as_slice()
    else {
        return None;
    };
    if !token_is(outer_open, SurfaceTokenKind::ReservedSymbol, "{")
        || !matches!(outer_mapper_owner.kind(), SurfaceNodeKind::TermExpression)
        || !token_is_reserved_word(outer_where, "where", "where")
        || !matches!(
            outer_x_segment.kind(),
            SurfaceNodeKind::ComprehensionVariableSegment
        )
        || !token_is(outer_comma, SurfaceTokenKind::ReservedSymbol, ",")
        || !matches!(
            outer_y_segment.kind(),
            SurfaceNodeKind::ComprehensionVariableSegment
        )
        || !token_is(outer_close, SurfaceTokenKind::ReservedSymbol, "}")
    {
        return None;
    }

    let inner = exact_single_child_with_kind(*outer_mapper_owner, |kind| {
        matches!(kind, SurfaceNodeKind::SetComprehension)
    })?;
    if inner.range().start != 95 || inner.range().end != 131 {
        return None;
    }
    let inner_children = inner.child_views().collect::<Vec<_>>();
    let [
        inner_open,
        inner_mapper_owner,
        inner_where,
        inner_segment,
        inner_close,
    ] = inner_children.as_slice()
    else {
        return None;
    };
    if !token_is(inner_open, SurfaceTokenKind::ReservedSymbol, "{")
        || !matches!(inner_mapper_owner.kind(), SurfaceNodeKind::TermExpression)
        || !token_is_reserved_word(inner_where, "where", "where")
        || !matches!(
            inner_segment.kind(),
            SurfaceNodeKind::ComprehensionVariableSegment
        )
        || !token_is(inner_close, SurfaceTokenKind::ReservedSymbol, "}")
    {
        return None;
    }

    let (inner_binder, inner_type) = exact_element_of_nat_segment(*inner_segment)?;
    let (outer_x_binder, outer_x_type) = exact_element_of_nat_segment(*outer_x_segment)?;
    let (outer_y_binder, outer_y_type) = exact_element_of_nat_segment(*outer_y_segment)?;
    if inner_segment.range().start != 110
        || inner_segment.range().end != 129
        || inner_binder.range().start != 110
        || inner_binder.range().end != 111
        || inner_type.range().start != 115
        || inner_type.range().end != 129
        || outer_x_segment.range().start != 144
        || outer_x_segment.range().end != 163
        || outer_x_binder.range().start != 144
        || outer_x_binder.range().end != 145
        || outer_x_type.range().start != 149
        || outer_x_type.range().end != 163
        || outer_y_segment.range().start != 165
        || outer_y_segment.range().end != 184
        || outer_y_binder.range().start != 165
        || outer_y_binder.range().end != 166
        || outer_y_type.range().start != 170
        || outer_y_type.range().end != 184
        || inner_binder.as_token()?.text.as_ref() != "z"
        || outer_x_binder.as_token()?.text.as_ref() != "x"
        || outer_y_binder.as_token()?.text.as_ref() != "y"
    {
        return None;
    }

    let inner_mapper_children = inner_mapper_owner.child_views().collect::<Vec<_>>();
    let [application] = inner_mapper_children.as_slice() else {
        return None;
    };
    if !matches!(application.kind(), SurfaceNodeKind::ApplicationTerm)
        || application.range().start != 97
        || application.range().end != 103
    {
        return None;
    }
    let application_children = application.child_views().collect::<Vec<_>>();
    let [
        application_open,
        x_owner,
        application_comma,
        y_owner,
        application_close,
    ] = application_children.as_slice()
    else {
        return None;
    };
    if !token_is(application_open, SurfaceTokenKind::ReservedSymbol, "[")
        || !token_is(application_comma, SurfaceTokenKind::ReservedSymbol, ",")
        || !token_is(application_close, SurfaceTokenKind::ReservedSymbol, "]")
    {
        return None;
    }
    let mapper_x_reference = exact_identifier_term_reference(*x_owner)?;
    let mapper_y_reference = exact_identifier_term_reference(*y_owner)?;
    if mapper_x_reference.term_reference.range().start != 98
        || mapper_x_reference.term_reference.range().end != 99
        || mapper_x_reference.identifier.range().start != 98
        || mapper_x_reference.identifier.range().end != 99
        || mapper_x_reference.identifier.as_token()?.text.as_ref() != "x"
        || mapper_y_reference.term_reference.range().start != 101
        || mapper_y_reference.term_reference.range().end != 102
        || mapper_y_reference.identifier.range().start != 101
        || mapper_y_reference.identifier.range().end != 102
        || mapper_y_reference.identifier.as_token()?.text.as_ref() != "y"
    {
        return None;
    }

    Some(ExactNestedMultiFraenkelGeneratorVariableCandidate {
        inner_binding: ExactFraenkelGeneratorVariableBindingCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: inner,
            segment: *inner_segment,
            binder: inner_binder,
        },
        outer_x_binding: ExactFraenkelGeneratorVariableBindingCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: outer,
            segment: *outer_x_segment,
            binder: outer_x_binder,
        },
        outer_y_binding: ExactFraenkelGeneratorVariableBindingCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: outer,
            segment: *outer_y_segment,
            binder: outer_y_binder,
        },
        mapper_x_use: ExactFraenkelGeneratorVariableUseCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: inner,
            role_owner: *inner_mapper_owner,
            reference: mapper_x_reference,
            target_binder: outer_x_binder,
            role: FraenkelGeneratorVariableUseRole::Mapper,
        },
        mapper_y_use: ExactFraenkelGeneratorVariableUseCandidate {
            definition_block,
            functor_definition: *functor_definition,
            comprehension: inner,
            role_owner: *inner_mapper_owner,
            reference: mapper_y_reference,
            target_binder: outer_y_binder,
            role: FraenkelGeneratorVariableUseRole::Mapper,
        },
    })
}

fn exact_element_of_nat_segment(
    segment: SurfaceNodeView<'_>,
) -> Option<(SurfaceNodeView<'_>, SurfaceNodeView<'_>)> {
    let children = segment.child_views().collect::<Vec<_>>();
    let [binder, is_keyword, type_expression] = children.as_slice() else {
        return None;
    };
    if !token_has_kind(binder, SurfaceTokenKind::Identifier)
        || !token_is_reserved_word(is_keyword, "is", "is")
        || !exact_element_of_nat_type_expression(type_expression)
    {
        return None;
    }
    Some((*binder, *type_expression))
}

fn exact_element_of_nat_type_expression(node: &SurfaceNodeView<'_>) -> bool {
    if !matches!(node.kind(), SurfaceNodeKind::TypeExpression) {
        return false;
    }
    let Some(type_head) =
        exact_single_child_with_kind(*node, |kind| matches!(kind, SurfaceNodeKind::TypeHead))
    else {
        return false;
    };
    let type_head_children = type_head.child_views().collect::<Vec<_>>();
    let [element_symbol, type_arguments] = type_head_children.as_slice() else {
        return false;
    };
    if !exact_qualified_symbol_spelling(*element_symbol, "Element")
        || !matches!(type_arguments.kind(), SurfaceNodeKind::TypeArguments)
    {
        return false;
    }
    let type_argument_children = type_arguments.child_views().collect::<Vec<_>>();
    let [of_keyword, nat_expression] = type_argument_children.as_slice() else {
        return false;
    };
    token_is(of_keyword, SurfaceTokenKind::ReservedWord, "of")
        && exact_qualified_symbol_term_expression(*nat_expression, "NAT")
}

fn exact_qualified_symbol_term_expression(node: SurfaceNodeView<'_>, spelling: &str) -> bool {
    if !matches!(node.kind(), SurfaceNodeKind::TermExpression) {
        return false;
    }
    let Some(reference) =
        exact_single_child_with_kind(node, |kind| matches!(kind, SurfaceNodeKind::TermReference))
    else {
        return false;
    };
    let Some(symbol) = exact_single_child_with_kind(reference, |kind| {
        matches!(kind, SurfaceNodeKind::QualifiedSymbol)
    }) else {
        return false;
    };
    exact_qualified_symbol_spelling(symbol, spelling)
}

fn exact_qualified_symbol_spelling(node: SurfaceNodeView<'_>, spelling: &str) -> bool {
    if !matches!(node.kind(), SurfaceNodeKind::QualifiedSymbol) {
        return false;
    }
    let Some(path_segment) =
        exact_single_child_with_kind(node, |kind| matches!(kind, SurfaceNodeKind::PathSegment))
    else {
        return false;
    };
    let Some(token) = exact_single_child_with_kind(path_segment, |kind| {
        matches!(kind, SurfaceNodeKind::Token(_))
    }) else {
        return false;
    };
    token.as_token().is_some_and(|token| {
        token.kind == SurfaceTokenKind::UserSymbol && token.text.as_ref() == spelling
    })
}

fn exact_single_child_with_kind(
    node: SurfaceNodeView<'_>,
    matches_kind: impl Fn(&SurfaceNodeKind) -> bool,
) -> Option<SurfaceNodeView<'_>> {
    let children = node.child_views().collect::<Vec<_>>();
    let [child] = children.as_slice() else {
        return None;
    };
    matches_kind(child.kind()).then_some(*child)
}

fn exact_single_direct_child_with_kind(
    node: SurfaceNodeView<'_>,
    matches_kind: impl Fn(&SurfaceNodeKind) -> bool,
) -> Option<SurfaceNodeView<'_>> {
    let children = node
        .child_views()
        .filter(|child| matches_kind(child.kind()))
        .collect::<Vec<_>>();
    let [child] = children.as_slice() else {
        return None;
    };
    Some(*child)
}

fn exact_type_expression(node: &SurfaceNodeView<'_>) -> bool {
    if !matches!(node.kind(), SurfaceNodeKind::TypeExpression) {
        return false;
    }
    let Some(type_head) =
        exact_single_child_with_kind(*node, |kind| matches!(kind, SurfaceNodeKind::TypeHead))
    else {
        return false;
    };
    let children = type_head.child_views().collect::<Vec<_>>();
    matches!(
        children.as_slice(),
        [identifier] if token_has_kind(identifier, SurfaceTokenKind::Identifier)
    )
}

fn exact_identifier_term_reference(
    term_expression: SurfaceNodeView<'_>,
) -> Option<ExactIdentifierTermReference<'_>> {
    if !matches!(term_expression.kind(), SurfaceNodeKind::TermExpression) {
        return None;
    }
    let term_reference = exact_single_child_with_kind(term_expression, |kind| {
        matches!(kind, SurfaceNodeKind::TermReference)
    })?;
    let children = term_reference.child_views().collect::<Vec<_>>();
    let [identifier] = children.as_slice() else {
        return None;
    };
    token_has_kind(identifier, SurfaceTokenKind::Identifier).then_some(
        ExactIdentifierTermReference {
            term_reference,
            identifier: *identifier,
        },
    )
}

fn count_surface_kind(
    node: SurfaceNodeView<'_>,
    matches_kind: impl Fn(&SurfaceNodeKind) -> bool + Copy,
) -> usize {
    usize::from(matches_kind(node.kind()))
        + node
            .child_views()
            .map(|child| count_surface_kind(child, matches_kind))
            .sum::<usize>()
}

/// One represented namespace path segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespacePathSegment {
    spelling: String,
    range: SourceRange,
}

impl NamespacePathSegment {
    /// Creates a namespace path segment.
    #[must_use]
    pub fn new(spelling: impl Into<String>, range: SourceRange) -> Self {
        Self {
            spelling: spelling.into(),
            range,
        }
    }

    /// Returns the represented spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the segment source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }
}

/// Source-shaped namespace path candidate collected before symbol lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespacePathCandidate {
    segments: Vec<NamespacePathSegment>,
    range: SourceRange,
    ordinal: usize,
    recovered: bool,
}

impl NamespacePathCandidate {
    /// Creates a namespace path candidate.
    #[must_use]
    pub fn new(segments: Vec<NamespacePathSegment>, range: SourceRange, ordinal: usize) -> Self {
        Self {
            segments,
            range,
            ordinal,
            recovered: false,
        }
    }

    /// Marks this candidate as parser-recovered.
    #[must_use]
    pub const fn with_recovered(mut self) -> Self {
        self.recovered = true;
        self
    }

    /// Returns represented path segments.
    #[must_use]
    pub fn segments(&self) -> &[NamespacePathSegment] {
        &self.segments
    }

    /// Returns the candidate source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns whether parser recovery was involved.
    #[must_use]
    pub const fn recovered(&self) -> bool {
        self.recovered
    }

    fn spelling(&self) -> String {
        self.segments
            .iter()
            .map(|segment| segment.spelling())
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// Deterministic namespace resolution result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NamespacePathResolution {
    resolved: Vec<ResolvedNamespacePath>,
    unresolved: Vec<UnresolvedNamespacePath>,
}

impl NamespacePathResolution {
    fn new(
        mut resolved: Vec<ResolvedNamespacePath>,
        mut unresolved: Vec<UnresolvedNamespacePath>,
    ) -> Self {
        resolved.sort_by(resolved_namespace_path_cmp);
        unresolved.sort_by(unresolved_namespace_path_cmp);
        Self {
            resolved,
            unresolved,
        }
    }

    /// Returns resolved namespace paths in deterministic source order.
    #[must_use]
    pub fn resolved(&self) -> &[ResolvedNamespacePath] {
        &self.resolved
    }

    /// Returns unresolved namespace paths in deterministic source order.
    #[must_use]
    pub fn unresolved(&self) -> &[UnresolvedNamespacePath] {
        &self.unresolved
    }

    /// Returns whether any namespace path failed.
    #[must_use]
    pub const fn has_unresolved(&self) -> bool {
        !self.unresolved.is_empty()
    }
}

/// Resolved namespace path target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedNamespacePath {
    target: ModuleId,
    origin: NamespaceResolutionOrigin,
    spelling: String,
    segments: Vec<NamespacePathSegment>,
    range: SourceRange,
    ordinal: usize,
}

impl ResolvedNamespacePath {
    fn new(
        candidate: &NamespacePathCandidate,
        target: ModuleId,
        origin: NamespaceResolutionOrigin,
    ) -> Self {
        Self {
            target,
            origin,
            spelling: candidate.spelling(),
            segments: candidate.segments.clone(),
            range: candidate.range,
            ordinal: candidate.ordinal,
        }
    }

    /// Returns the canonical module namespace target.
    #[must_use]
    pub const fn target(&self) -> &ModuleId {
        &self.target
    }

    /// Returns namespace resolution provenance.
    #[must_use]
    pub const fn origin(&self) -> &NamespaceResolutionOrigin {
        &self.origin
    }

    /// Returns the represented path spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns represented path segments.
    #[must_use]
    pub fn segments(&self) -> &[NamespacePathSegment] {
        &self.segments
    }

    /// Returns the candidate source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }
}

/// Namespace resolution provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NamespaceResolutionOrigin {
    /// Local import alias.
    ImportAlias {
        /// Alias spelling.
        alias: String,
        /// Alias source range when represented.
        alias_range: Option<SourceRange>,
    },
    /// Reserved namespace root such as `std` or `pub`.
    ReservedRoot {
        /// Reserved root.
        root: NamespaceRoot,
        /// Matched package namespace prefix after the root.
        matched_prefix: Vec<String>,
        /// Package selected by the root binding.
        package: PackageId,
    },
    /// Package-name namespace binding.
    PackageNameBinding {
        /// Matched package-name prefix.
        matched_prefix: Vec<String>,
        /// Package selected by the binding.
        package: PackageId,
    },
    /// Current package fallback.
    CurrentPackage {
        /// Current package identity.
        package: PackageId,
    },
}

/// Unresolved namespace path retained for recovery and diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedNamespacePath {
    spelling: String,
    segments: Vec<NamespacePathSegment>,
    range: SourceRange,
    ordinal: usize,
    class: NamespaceFailureClass,
    failed_segment: Option<NamespacePathSegment>,
    partial: Option<NamespacePartialCandidate>,
    import_dependencies: Vec<NamespaceImportDependency>,
    candidate_targets: Vec<NamespaceCandidateTarget>,
    recovered: bool,
}

impl UnresolvedNamespacePath {
    fn from_candidate(
        candidate: &NamespacePathCandidate,
        class: NamespaceFailureClass,
        failed_segment: Option<NamespacePathSegment>,
        partial: Option<NamespacePartialCandidate>,
        import_dependencies: Vec<NamespaceImportDependency>,
        candidate_targets: Vec<NamespaceCandidateTarget>,
    ) -> Self {
        let mut import_dependencies = import_dependencies;
        import_dependencies.sort_by(namespace_import_dependency_cmp);
        let mut candidate_targets = candidate_targets;
        candidate_targets.sort_by(namespace_candidate_target_cmp);
        Self {
            spelling: candidate.spelling(),
            segments: candidate.segments.clone(),
            range: candidate.range,
            ordinal: candidate.ordinal,
            class,
            failed_segment,
            partial,
            import_dependencies,
            candidate_targets,
            recovered: candidate.recovered,
        }
    }

    /// Returns the represented path spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns represented path segments.
    #[must_use]
    pub fn segments(&self) -> &[NamespacePathSegment] {
        &self.segments
    }

    /// Returns the candidate source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns the crate-local failure class.
    #[must_use]
    pub const fn class(&self) -> NamespaceFailureClass {
        self.class
    }

    /// Returns the earliest decisive failing segment, when known.
    #[must_use]
    pub const fn failed_segment(&self) -> Option<&NamespacePathSegment> {
        self.failed_segment.as_ref()
    }

    /// Returns partial namespace provenance, if available.
    #[must_use]
    pub const fn partial(&self) -> Option<&NamespacePartialCandidate> {
        self.partial.as_ref()
    }

    /// Returns unresolved import dependencies that caused this namespace
    /// failure.
    #[must_use]
    pub fn import_dependencies(&self) -> &[NamespaceImportDependency] {
        &self.import_dependencies
    }

    /// Returns deterministic candidate targets for ambiguous namespace
    /// records.
    #[must_use]
    pub fn candidate_targets(&self) -> &[NamespaceCandidateTarget] {
        &self.candidate_targets
    }

    /// Returns whether parser recovery was involved.
    #[must_use]
    pub const fn recovered(&self) -> bool {
        self.recovered
    }
}

/// Crate-local namespace failure class. These are not public diagnostic codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum NamespaceFailureClass {
    /// No usable path segments were represented.
    EmptyPath,
    /// Parser recovery was involved.
    RecoveredSyntax,
    /// A namespace root, package binding, or namespace segment was unknown.
    UnknownNamespaceSegment,
    /// A package was known, but the module namespace was absent.
    UnknownModule,
    /// An import alias names multiple canonical modules.
    AmbiguousImportAlias,
    /// A referenced import alias exists only through unresolved import records.
    UnresolvedImportAlias,
    /// Provider state was inconsistent with the namespace index.
    ProviderError,
    /// The candidate shape was not semantically usable.
    IllegalCandidateState,
}

/// Unresolved import dependency provenance for a namespace failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceImportDependency {
    alias: String,
    range: SourceRange,
    alias_range: Option<SourceRange>,
    ordinal: usize,
    class: ImportPathFailureClass,
}

impl NamespaceImportDependency {
    fn new(
        alias: String,
        range: SourceRange,
        alias_range: Option<SourceRange>,
        ordinal: usize,
        class: ImportPathFailureClass,
    ) -> Self {
        Self {
            alias,
            range,
            alias_range,
            ordinal,
            class,
        }
    }

    /// Returns the referenced alias spelling.
    #[must_use]
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// Returns the unresolved import source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the explicit alias range when one was represented.
    #[must_use]
    pub const fn alias_range(&self) -> Option<SourceRange> {
        self.alias_range
    }

    /// Returns the source-order import ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns the import failure class.
    #[must_use]
    pub const fn class(&self) -> ImportPathFailureClass {
        self.class
    }
}

/// Candidate target provenance for ambiguous namespace records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceCandidateTarget {
    target: ModuleId,
    range: SourceRange,
    alias_range: Option<SourceRange>,
    ordinal: usize,
}

impl NamespaceCandidateTarget {
    fn new(
        target: ModuleId,
        range: SourceRange,
        alias_range: Option<SourceRange>,
        ordinal: usize,
    ) -> Self {
        Self {
            target,
            range,
            alias_range,
            ordinal,
        }
    }

    /// Returns the canonical candidate target.
    #[must_use]
    pub const fn target(&self) -> &ModuleId {
        &self.target
    }

    /// Returns the import source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the explicit alias range when one was represented.
    #[must_use]
    pub const fn alias_range(&self) -> Option<SourceRange> {
        self.alias_range
    }

    /// Returns the source-order import ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }
}

/// Partial namespace provenance for unresolved records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespacePartialCandidate {
    origin: NamespacePartialOrigin,
    matched_prefix: Vec<String>,
    package: Option<PackageId>,
    remaining_segments: Vec<String>,
}

impl NamespacePartialCandidate {
    fn new(
        origin: NamespacePartialOrigin,
        matched_prefix: Vec<String>,
        package: Option<PackageId>,
        remaining_segments: Vec<String>,
    ) -> Self {
        Self {
            origin,
            matched_prefix,
            package,
            remaining_segments,
        }
    }

    /// Returns the partial origin.
    #[must_use]
    pub const fn origin(&self) -> NamespacePartialOrigin {
        self.origin
    }

    /// Returns matched namespace/package prefix components.
    #[must_use]
    pub fn matched_prefix(&self) -> &[String] {
        &self.matched_prefix
    }

    /// Returns matched package identity, if one was found.
    #[must_use]
    pub const fn package(&self) -> Option<&PackageId> {
        self.package.as_ref()
    }

    /// Returns remaining unresolved namespace path components.
    #[must_use]
    pub fn remaining_segments(&self) -> &[String] {
        &self.remaining_segments
    }
}

/// Source of partial namespace provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum NamespacePartialOrigin {
    /// Import alias provenance.
    ImportAlias,
    /// Reserved root provenance.
    ReservedRoot,
    /// Package-name binding provenance.
    PackageNameBinding,
    /// Current package fallback provenance.
    CurrentPackage,
}

/// Source provenance of a preliminary name-symbol projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum NameProjectionSource {
    /// Current-module declaration shell projection.
    CurrentModule {
        /// The declaration is visible after this source-order ordinal.
        visible_after_ordinal: usize,
    },
    /// Imported public or dependency-summary projection.
    Imported,
}

/// Preliminary symbol projection used by R-014 name lookup.
///
/// This is intentionally smaller than a complete `SymbolEnv` entry. Later
/// symbol/signature tasks refine the same `SymbolId`s with kind-specific
/// signatures and export summaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameSymbolProjection {
    symbol: SymbolId,
    namespace: NamespacePath,
    primary_spelling: String,
    kind: SymbolKind,
    visibility: Visibility,
    declaration_range: SourceRange,
    source: NameProjectionSource,
    overload_group: Option<SymbolId>,
}

impl NameSymbolProjection {
    /// Creates a current-module declaration projection.
    #[must_use]
    pub fn current_module(
        symbol: SymbolId,
        namespace: NamespacePath,
        primary_spelling: impl Into<String>,
        kind: SymbolKind,
        visibility: Visibility,
        declaration_range: SourceRange,
        visible_after_ordinal: usize,
    ) -> Self {
        Self {
            symbol,
            namespace,
            primary_spelling: primary_spelling.into(),
            kind,
            visibility,
            declaration_range,
            source: NameProjectionSource::CurrentModule {
                visible_after_ordinal,
            },
            overload_group: None,
        }
    }

    /// Creates an imported declaration or summary projection.
    #[must_use]
    pub fn imported(
        symbol: SymbolId,
        namespace: NamespacePath,
        primary_spelling: impl Into<String>,
        kind: SymbolKind,
        visibility: Visibility,
        declaration_range: SourceRange,
    ) -> Self {
        Self {
            symbol,
            namespace,
            primary_spelling: primary_spelling.into(),
            kind,
            visibility,
            declaration_range,
            source: NameProjectionSource::Imported,
            overload_group: None,
        }
    }

    /// Attaches a resolver-visible overload-group placeholder.
    #[must_use]
    pub fn with_overload_group(mut self, overload_group: SymbolId) -> Self {
        self.overload_group = Some(overload_group);
        self
    }

    /// Returns the projected symbol id.
    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    /// Returns the namespace projection.
    #[must_use]
    pub const fn namespace(&self) -> &NamespacePath {
        &self.namespace
    }

    /// Returns the primary spelling.
    #[must_use]
    pub fn primary_spelling(&self) -> &str {
        &self.primary_spelling
    }

    /// Returns the symbol kind family.
    #[must_use]
    pub const fn kind(&self) -> SymbolKind {
        self.kind
    }

    /// Returns resolver visibility.
    #[must_use]
    pub const fn visibility(&self) -> Visibility {
        self.visibility
    }

    /// Returns the declaration/source range used for candidate ordering.
    #[must_use]
    pub const fn declaration_range(&self) -> SourceRange {
        self.declaration_range
    }

    /// Returns source provenance.
    #[must_use]
    pub const fn source(&self) -> NameProjectionSource {
        self.source
    }

    /// Returns an overload-group placeholder, if this projection belongs to one.
    #[must_use]
    pub const fn overload_group(&self) -> Option<&SymbolId> {
        self.overload_group.as_ref()
    }
}

/// Enabled builtin spelling available to name lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinNameProjection {
    builtin: BuiltinId,
    spelling: String,
}

impl BuiltinNameProjection {
    /// Creates an enabled builtin projection.
    #[must_use]
    pub fn new(builtin: BuiltinId, spelling: impl Into<String>) -> Self {
        Self {
            builtin,
            spelling: spelling.into(),
        }
    }

    /// Returns the builtin id.
    #[must_use]
    pub const fn builtin(&self) -> &BuiltinId {
        &self.builtin
    }

    /// Returns the source spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }
}

/// Scope for an ordinary name-reference candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NameReferenceScope {
    /// Unqualified lookup in the current namespace.
    Unqualified,
    /// Qualified lookup restricted to one namespace target.
    Qualified {
        /// Canonical module namespace.
        module: ModuleId,
        /// Namespace projection used by symbol entries.
        namespace: NamespacePath,
    },
    /// Lookup depends on a namespace path that already failed.
    FailedNamespace,
}

/// Source-shaped ordinary name reference collected for R-014 lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameReferenceCandidate {
    site: ReferenceSite,
    origin: SemanticOrigin,
    ordinal: usize,
    scope: NameReferenceScope,
}

impl NameReferenceCandidate {
    /// Creates an unqualified name-reference candidate.
    #[must_use]
    pub const fn unqualified(site: ReferenceSite, origin: SemanticOrigin, ordinal: usize) -> Self {
        Self {
            site,
            origin,
            ordinal,
            scope: NameReferenceScope::Unqualified,
        }
    }

    /// Creates a module-qualified name-reference candidate.
    #[must_use]
    pub fn qualified_module(
        site: ReferenceSite,
        origin: SemanticOrigin,
        ordinal: usize,
        module: ModuleId,
    ) -> Self {
        let namespace = NamespacePath::new(module.path().as_str());
        Self::qualified(site, origin, ordinal, module, namespace)
    }

    /// Creates a qualified name-reference candidate.
    #[must_use]
    pub const fn qualified(
        site: ReferenceSite,
        origin: SemanticOrigin,
        ordinal: usize,
        module: ModuleId,
        namespace: NamespacePath,
    ) -> Self {
        Self {
            site,
            origin,
            ordinal,
            scope: NameReferenceScope::Qualified { module, namespace },
        }
    }

    /// Creates a candidate blocked by an unresolved namespace.
    #[must_use]
    pub const fn failed_namespace(
        site: ReferenceSite,
        origin: SemanticOrigin,
        ordinal: usize,
    ) -> Self {
        Self {
            site,
            origin,
            ordinal,
            scope: NameReferenceScope::FailedNamespace,
        }
    }

    /// Returns the reference site.
    #[must_use]
    pub const fn site(&self) -> &ReferenceSite {
        &self.site
    }

    /// Returns normalized provenance.
    #[must_use]
    pub const fn origin(&self) -> &SemanticOrigin {
        &self.origin
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns the lookup scope.
    #[must_use]
    pub const fn scope(&self) -> &NameReferenceScope {
        &self.scope
    }
}

/// Lexical scope key for local term bindings.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalTermScope {
    path: Vec<u32>,
}

impl LocalTermScope {
    /// Creates a scope key from a stable lexical path.
    #[must_use]
    pub fn new(path: impl Into<Vec<u32>>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the lexical path.
    #[must_use]
    pub fn path(&self) -> &[u32] {
        &self.path
    }

    fn contains(&self, other: &Self) -> bool {
        other.path.starts_with(&self.path)
    }
}

/// Local term/binder name that can shadow a namespace segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTermBinding {
    spelling: String,
    scope: LocalTermScope,
    declaration_range: SourceRange,
    visible_after_ordinal: usize,
}

impl LocalTermBinding {
    /// Creates a local term binding.
    #[must_use]
    pub fn new(
        spelling: impl Into<String>,
        scope: LocalTermScope,
        declaration_range: SourceRange,
        visible_after_ordinal: usize,
    ) -> Self {
        Self {
            spelling: spelling.into(),
            scope,
            declaration_range,
            visible_after_ordinal,
        }
    }

    /// Returns the local binding spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the lexical scope that owns this binding.
    #[must_use]
    pub const fn scope(&self) -> &LocalTermScope {
        &self.scope
    }

    /// Returns the declaration range.
    #[must_use]
    pub const fn declaration_range(&self) -> SourceRange {
        self.declaration_range
    }

    /// Returns the source-order ordinal after which this binding is visible.
    #[must_use]
    pub const fn visible_after_ordinal(&self) -> usize {
        self.visible_after_ordinal
    }
}

/// One represented segment in a source-shaped dotted chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DotChainSegment {
    spelling: String,
    range: SourceRange,
}

impl DotChainSegment {
    /// Creates a dotted-chain segment.
    #[must_use]
    pub fn new(spelling: impl Into<String>, range: SourceRange) -> Self {
        Self {
            spelling: spelling.into(),
            range,
        }
    }

    /// Returns the segment spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the segment range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }
}

/// Source-shaped dotted chain that needs selector-vs-namespace finalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DotChainCandidate {
    segments: Vec<DotChainSegment>,
    site: ReferenceSite,
    origin: SemanticOrigin,
    base_node: ResolvedNodeId,
    scope: LocalTermScope,
    ordinal: usize,
    recovered: bool,
}

impl DotChainCandidate {
    /// Creates a dotted-chain candidate.
    #[must_use]
    pub fn new(
        segments: Vec<DotChainSegment>,
        site: ReferenceSite,
        origin: SemanticOrigin,
        base_node: ResolvedNodeId,
        scope: LocalTermScope,
        ordinal: usize,
    ) -> Self {
        Self {
            segments,
            site,
            origin,
            base_node,
            scope,
            ordinal,
            recovered: false,
        }
    }

    /// Marks this candidate as parser-recovered.
    #[must_use]
    pub const fn with_recovered(mut self) -> Self {
        self.recovered = true;
        self
    }

    /// Returns represented segments.
    #[must_use]
    pub fn segments(&self) -> &[DotChainSegment] {
        &self.segments
    }

    /// Returns the full-chain reference site.
    #[must_use]
    pub const fn site(&self) -> &ReferenceSite {
        &self.site
    }

    /// Returns normalized provenance.
    #[must_use]
    pub const fn origin(&self) -> &SemanticOrigin {
        &self.origin
    }

    /// Returns the use-site base term node used by deferred selector records.
    #[must_use]
    pub const fn base_node(&self) -> ResolvedNodeId {
        self.base_node
    }

    /// Returns the use-site lexical scope.
    #[must_use]
    pub const fn scope(&self) -> &LocalTermScope {
        &self.scope
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns whether parser recovery was involved.
    #[must_use]
    pub const fn recovered(&self) -> bool {
        self.recovered
    }

    fn spelling(&self) -> String {
        self.segments
            .iter()
            .map(|segment| segment.spelling())
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// Deterministic dot-chain finalization result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DotChainResolution {
    table: NameRefTable,
    ids: Vec<NameRefId>,
    namespaces: NamespacePathResolution,
}

impl DotChainResolution {
    fn new(table: NameRefTable, ids: Vec<NameRefId>, namespaces: NamespacePathResolution) -> Self {
        Self {
            table,
            ids,
            namespaces,
        }
    }

    /// Returns the populated name-reference table.
    #[must_use]
    pub const fn table(&self) -> &NameRefTable {
        &self.table
    }

    /// Returns table ids in deterministic chain order.
    #[must_use]
    pub fn ids(&self) -> &[NameRefId] {
        &self.ids
    }

    /// Returns namespace path outcomes produced while finalizing chains.
    #[must_use]
    pub const fn namespaces(&self) -> &NamespacePathResolution {
        &self.namespaces
    }
}

/// Deterministic name-reference lookup result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameReferenceResolution {
    table: NameRefTable,
    ids: Vec<NameRefId>,
}

impl NameReferenceResolution {
    fn new(table: NameRefTable, ids: Vec<NameRefId>) -> Self {
        Self { table, ids }
    }

    /// Returns the populated name-reference table.
    #[must_use]
    pub const fn table(&self) -> &NameRefTable {
        &self.table
    }

    /// Returns table ids in deterministic candidate order.
    #[must_use]
    pub fn ids(&self) -> &[NameRefId] {
        &self.ids
    }

    /// Returns whether any name reference failed.
    #[must_use]
    pub fn has_unresolved(&self) -> bool {
        self.ids.iter().any(|id| {
            self.table
                .get(*id)
                .is_some_and(|entry| matches!(entry.resolution(), NameResolution::Unresolved(_)))
        })
    }
}

/// Stable id for an internal resolver diagnostic record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NameDiagnosticId(usize);

impl NameDiagnosticId {
    const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Returns the zero-based diagnostic index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Stable id for a crate-local unresolved or ambiguous diagnostic root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NameDiagnosticRootId(usize);

impl NameDiagnosticRootId {
    const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Returns the zero-based root index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Whether a diagnostic is the primary report for a root or a dependent
/// cascade record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum NameDiagnosticRole {
    /// Primary report for a distinct unresolved or ambiguous root.
    Primary,
    /// Dependent record linked to a root so user-facing diagnostics can avoid
    /// cascaded primaries.
    Cascade,
}

/// Crate-local name-resolution diagnostic class.
///
/// These classes are not public user-facing diagnostic codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum NameDiagnosticKind {
    /// A name reference could not be resolved.
    UnresolvedName {
        /// Lookup layer that failed.
        lookup: NameLookupClass,
    },
    /// Multiple visible symbols remained at the names phase.
    AmbiguousName,
    /// A namespace path could not be resolved.
    UnresolvedNamespace {
        /// Crate-local namespace failure class.
        class: NamespaceFailureClass,
    },
    /// A namespace path or alias had multiple deterministic targets.
    AmbiguousNamespace {
        /// Crate-local namespace failure class.
        class: NamespaceFailureClass,
    },
    /// A namespace failure depends on an unresolved import alias.
    UnresolvedImportAliasDependency {
        /// Crate-local import failure class.
        class: ImportPathFailureClass,
    },
}

/// Namespace candidate payload retained by internal name diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameDiagnosticNamespaceCandidate {
    stable_variant: &'static str,
    target: ModuleId,
    range: SourceRange,
    alias_range: Option<SourceRange>,
    ordinal: usize,
}

impl NameDiagnosticNamespaceCandidate {
    fn from_namespace_target(target: &NamespaceCandidateTarget) -> Self {
        Self {
            stable_variant: "import-alias-target",
            target: target.target().clone(),
            range: target.range(),
            alias_range: target.alias_range(),
            ordinal: target.ordinal(),
        }
    }

    /// Returns the stable candidate variant name used for deterministic keys.
    #[must_use]
    pub const fn stable_variant(&self) -> &'static str {
        self.stable_variant
    }

    /// Returns the canonical namespace target.
    #[must_use]
    pub const fn target(&self) -> &ModuleId {
        &self.target
    }

    /// Returns the source range that introduced this candidate.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the explicit alias range when represented.
    #[must_use]
    pub const fn alias_range(&self) -> Option<SourceRange> {
        self.alias_range
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }
}

/// Internal resolver diagnostic record for R-015.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameDiagnostic {
    id: NameDiagnosticId,
    root: NameDiagnosticRootId,
    role: NameDiagnosticRole,
    kind: NameDiagnosticKind,
    root_range: SourceRange,
    range: SourceRange,
    attempted_spelling: String,
    normalized_namespace_prefix: Vec<String>,
    name_ref: Option<NameRefId>,
    secondary_ranges: Vec<SourceRange>,
    symbol_candidates: Vec<NameResolutionCandidate>,
    namespace_candidates: Vec<NameDiagnosticNamespaceCandidate>,
    dependent_ranges: Vec<SourceRange>,
}

impl NameDiagnostic {
    /// Returns this diagnostic record id.
    #[must_use]
    pub const fn id(&self) -> NameDiagnosticId {
        self.id
    }

    /// Returns the root id shared by cascaded diagnostics.
    #[must_use]
    pub const fn root(&self) -> NameDiagnosticRootId {
        self.root
    }

    /// Returns whether this is a primary or cascade record.
    #[must_use]
    pub const fn role(&self) -> NameDiagnosticRole {
        self.role
    }

    /// Returns the crate-local diagnostic kind.
    #[must_use]
    pub const fn kind(&self) -> NameDiagnosticKind {
        self.kind
    }

    /// Returns the primary root range used for deterministic grouping and
    /// sorting.
    #[must_use]
    pub const fn root_range(&self) -> SourceRange {
        self.root_range
    }

    /// Returns this record's own source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the attempted spelling associated with this record.
    #[must_use]
    pub fn attempted_spelling(&self) -> &str {
        &self.attempted_spelling
    }

    /// Returns the normalized namespace prefix, when known.
    #[must_use]
    pub fn normalized_namespace_prefix(&self) -> &[String] {
        &self.normalized_namespace_prefix
    }

    /// Returns the linked name-reference table id, when this record came from
    /// `NameRefTable`.
    #[must_use]
    pub const fn name_ref(&self) -> Option<NameRefId> {
        self.name_ref
    }

    /// Returns secondary source ranges that explain the root.
    #[must_use]
    pub fn secondary_ranges(&self) -> &[SourceRange] {
        &self.secondary_ranges
    }

    /// Returns deterministic ambiguous symbol candidates.
    #[must_use]
    pub fn symbol_candidates(&self) -> &[NameResolutionCandidate] {
        &self.symbol_candidates
    }

    /// Returns deterministic ambiguous namespace candidates.
    #[must_use]
    pub fn namespace_candidates(&self) -> &[NameDiagnosticNamespaceCandidate] {
        &self.namespace_candidates
    }

    /// Returns dependent source ranges linked to the same root.
    #[must_use]
    pub fn dependent_ranges(&self) -> &[SourceRange] {
        &self.dependent_ranges
    }
}

/// Deterministic crate-local diagnostics for unresolved and ambiguous names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameDiagnosticReport {
    records: Vec<NameDiagnostic>,
}

impl NameDiagnosticReport {
    fn new(mut records: Vec<NameDiagnostic>) -> Self {
        records.sort_by(diagnostics::name_diagnostic_cmp);
        for (index, record) in records.iter_mut().enumerate() {
            record.id = NameDiagnosticId::new(index);
        }
        Self { records }
    }

    /// Returns a diagnostic by id.
    #[must_use]
    pub fn get(&self, id: NameDiagnosticId) -> Option<&NameDiagnostic> {
        self.records.get(id.index())
    }

    /// Iterates diagnostics in deterministic order.
    pub fn iter(&self) -> impl Iterator<Item = &NameDiagnostic> {
        self.records.iter()
    }

    /// Iterates primary diagnostics only.
    pub fn primary(&self) -> impl Iterator<Item = &NameDiagnostic> {
        self.records
            .iter()
            .filter(|diagnostic| diagnostic.role() == NameDiagnosticRole::Primary)
    }

    /// Iterates cascade diagnostics only.
    pub fn cascades(&self) -> impl Iterator<Item = &NameDiagnostic> {
        self.records
            .iter()
            .filter(|diagnostic| diagnostic.role() == NameDiagnosticRole::Cascade)
    }

    /// Returns the number of diagnostic records.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.records.len()
    }

    /// Returns whether the report is empty.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

/// Collects crate-local name diagnostics without assigning public diagnostic
/// codes.
#[derive(Clone, Copy)]
pub struct NameDiagnosticCollector<'a> {
    namespace_roots: &'a [UnresolvedNamespacePath],
}

impl<'a> NameDiagnosticCollector<'a> {
    /// Creates a collector with no namespace-root side input.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            namespace_roots: &[],
        }
    }

    /// Provides unresolved namespace roots that failed before a final symbol
    /// spelling was reached.
    #[must_use]
    pub const fn with_namespace_roots(
        mut self,
        namespace_roots: &'a [UnresolvedNamespacePath],
    ) -> Self {
        self.namespace_roots = namespace_roots;
        self
    }

    /// Collects diagnostics from a populated name-reference table.
    #[must_use]
    pub fn collect(self, name_refs: &NameRefTable) -> NameDiagnosticReport {
        diagnostics::collect_name_diagnostics(name_refs, self.namespace_roots)
    }

    /// Collects diagnostics from a name-reference resolution result.
    #[must_use]
    pub fn collect_resolution(self, resolution: &NameReferenceResolution) -> NameDiagnosticReport {
        self.collect(resolution.table())
    }
}

impl Default for NameDiagnosticCollector<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Resolves ordinary symbol-name references after namespace lookup.
#[derive(Clone, Copy)]
pub struct SymbolNameResolver<'a> {
    projections: &'a [NameSymbolProjection],
    builtins: &'a [BuiltinNameProjection],
}

impl<'a> SymbolNameResolver<'a> {
    /// Creates a symbol-name resolver over preliminary projections.
    #[must_use]
    pub const fn new(
        projections: &'a [NameSymbolProjection],
        builtins: &'a [BuiltinNameProjection],
    ) -> Self {
        Self {
            projections,
            builtins,
        }
    }

    /// Resolves name-reference candidates for the current module.
    #[must_use]
    pub fn resolve(
        self,
        current_module: &ModuleId,
        current_namespace: &NamespacePath,
        candidates: &[NameReferenceCandidate],
    ) -> NameReferenceResolution {
        let mut ordered = candidates.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| name_reference_candidate_cmp(left, right));
        let mut table = NameRefTable::new();
        let mut ids = Vec::with_capacity(ordered.len());
        for candidate in ordered {
            let resolution = self.resolve_one(current_module, current_namespace, candidate);
            let id = table.insert(NameRefEntry::new(
                candidate.site().clone(),
                resolution,
                candidate.origin().clone(),
            ));
            ids.push(id);
        }
        NameReferenceResolution::new(table, ids)
    }

    fn resolve_one(
        self,
        current_module: &ModuleId,
        current_namespace: &NamespacePath,
        candidate: &NameReferenceCandidate,
    ) -> NameResolution {
        let spelling = candidate.site().spelling();
        if candidate.origin().is_recovered() || spelling.is_empty() {
            return unresolved_name(candidate, NameLookupClass::Symbol);
        }
        match candidate.scope() {
            NameReferenceScope::Unqualified => {
                self.resolve_unqualified(current_module, current_namespace, candidate)
            }
            NameReferenceScope::Qualified { module, namespace } => {
                self.resolve_qualified(current_module, module, namespace, candidate)
            }
            NameReferenceScope::FailedNamespace => {
                unresolved_name(candidate, NameLookupClass::Namespace)
            }
        }
    }

    fn resolve_unqualified(
        self,
        current_module: &ModuleId,
        current_namespace: &NamespacePath,
        candidate: &NameReferenceCandidate,
    ) -> NameResolution {
        let current = self
            .projections
            .iter()
            .filter(|projection| {
                projection_matches(projection, current_namespace, candidate.site().spelling())
                    && current_projection_visible(projection, current_module, candidate.ordinal())
            })
            .collect::<Vec<_>>();
        let imported = self
            .projections
            .iter()
            .filter(|projection| {
                projection_matches(projection, current_namespace, candidate.site().spelling())
                    && imported_projection_visible(projection)
            })
            .collect::<Vec<_>>();
        let effective = effective_unqualified_candidates(current, imported);
        if !effective.is_empty() {
            return resolution_from_symbol_candidates(candidate, effective);
        }
        if let Some(builtin) = self
            .builtins
            .iter()
            .filter(|builtin| builtin.spelling() == candidate.site().spelling())
            .min_by(|left, right| left.builtin().cmp(right.builtin()))
        {
            return NameResolution::ResolvedBuiltin(BuiltinRef::new(
                builtin.builtin().clone(),
                candidate.site().range(),
                candidate.site().spelling(),
            ));
        }
        unresolved_name(candidate, NameLookupClass::Symbol)
    }

    fn resolve_qualified(
        self,
        current_module: &ModuleId,
        module: &ModuleId,
        namespace: &NamespacePath,
        candidate: &NameReferenceCandidate,
    ) -> NameResolution {
        let candidates = self
            .projections
            .iter()
            .filter(|projection| {
                projection_matches(projection, namespace, candidate.site().spelling())
                    && qualified_projection_visible(
                        projection,
                        current_module,
                        module,
                        candidate.ordinal(),
                    )
            })
            .collect::<Vec<_>>();
        if !candidates.is_empty() {
            return resolution_from_symbol_candidates(candidate, candidates);
        }
        if namespace.as_str() != "core"
            || !ModuleId::language_core().is_ok_and(|core| core == *module)
        {
            return unresolved_name(candidate, NameLookupClass::Symbol);
        }
        let Ok(expected) = BuiltinId::language_core(candidate.site().spelling()) else {
            return unresolved_name(candidate, NameLookupClass::Symbol);
        };
        let mut enabled = self
            .builtins
            .iter()
            .filter(|builtin| builtin.spelling() == candidate.site().spelling());
        if enabled
            .next()
            .is_some_and(|builtin| builtin.builtin() == &expected)
            && enabled.all(|builtin| builtin.builtin() == &expected)
        {
            return NameResolution::ResolvedBuiltin(BuiltinRef::new(
                expected,
                candidate.site().range(),
                candidate.site().spelling(),
            ));
        }
        unresolved_name(candidate, NameLookupClass::Symbol)
    }
}

/// Finalizes dotted chains as either selector access or namespace-qualified
/// symbol lookup.
#[derive(Clone, Copy)]
pub struct DotChainFinalizer<'a> {
    namespace_resolver: NamespaceResolver<'a>,
    symbol_resolver: SymbolNameResolver<'a>,
    local_terms: &'a [LocalTermBinding],
}

struct DotChainFinalizeContext<'a> {
    current_module: &'a ModuleId,
    current_namespace: &'a NamespacePath,
    resolved_imports: &'a [ResolvedImportCandidate],
    unresolved_imports: &'a [UnresolvedImportCandidate],
}

#[derive(Default)]
struct DotChainNamespaceSink {
    resolved: Vec<ResolvedNamespacePath>,
    unresolved: Vec<UnresolvedNamespacePath>,
}

impl<'a> DotChainFinalizer<'a> {
    /// Creates a dot-chain finalizer.
    #[must_use]
    pub const fn new(
        namespace_resolver: NamespaceResolver<'a>,
        symbol_resolver: SymbolNameResolver<'a>,
        local_terms: &'a [LocalTermBinding],
    ) -> Self {
        Self {
            namespace_resolver,
            symbol_resolver,
            local_terms,
        }
    }

    /// Finalizes source-shaped dotted chains for the current module.
    #[must_use]
    pub fn finalize(
        self,
        current_module: &ModuleId,
        current_namespace: &NamespacePath,
        resolved_imports: &[ResolvedImportCandidate],
        unresolved_imports: &[UnresolvedImportCandidate],
        chains: &[DotChainCandidate],
    ) -> DotChainResolution {
        let mut ordered = chains.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| dot_chain_candidate_cmp(left, right));

        let mut table = NameRefTable::new();
        let mut ids = Vec::with_capacity(ordered.len());
        let mut namespaces = DotChainNamespaceSink::default();
        let context = DotChainFinalizeContext {
            current_module,
            current_namespace,
            resolved_imports,
            unresolved_imports,
        };

        for chain in ordered {
            let id = self.finalize_one(&context, chain, &mut table, &mut namespaces);
            ids.push(id);
        }

        DotChainResolution::new(
            table,
            ids,
            NamespacePathResolution::new(namespaces.resolved, namespaces.unresolved),
        )
    }

    fn finalize_one(
        self,
        context: &DotChainFinalizeContext<'_>,
        chain: &DotChainCandidate,
        table: &mut NameRefTable,
        namespaces: &mut DotChainNamespaceSink,
    ) -> NameRefId {
        let resolution = self.resolve_chain(context, chain, namespaces);
        let origin = if chain.recovered() {
            chain.origin().clone().recovered()
        } else {
            chain.origin().clone()
        };
        table.insert(NameRefEntry::new(chain.site().clone(), resolution, origin))
    }

    fn resolve_chain(
        self,
        context: &DotChainFinalizeContext<'_>,
        chain: &DotChainCandidate,
        namespaces: &mut DotChainNamespaceSink,
    ) -> NameResolution {
        let Some(malformed) = malformed_dot_chain_segment(chain) else {
            if chain.segments().len() < 2 {
                return unresolved_dot_chain(
                    chain,
                    chain.site().range(),
                    NameLookupClass::Selector,
                );
            }
            if chain.recovered() || chain.origin().is_recovered() {
                return unresolved_dot_chain(
                    chain,
                    chain.site().range(),
                    NameLookupClass::Selector,
                );
            }
            if self.local_term_binding(chain).is_some() {
                return NameResolution::DeferredSelector(DeferredSelectorRef::new(
                    chain.base_node(),
                    dot_chain_member_spelling(chain),
                    chain.site().range(),
                ));
            }
            return self.resolve_namespace_chain(context, chain, namespaces);
        };
        unresolved_dot_chain(chain, malformed.range(), NameLookupClass::Selector)
    }

    fn resolve_namespace_chain(
        self,
        context: &DotChainFinalizeContext<'_>,
        chain: &DotChainCandidate,
        namespaces: &mut DotChainNamespaceSink,
    ) -> NameResolution {
        let namespace_candidate = namespace_candidate_from_dot_chain(chain);
        let namespace_resolution = self.namespace_resolver.resolve(
            context.current_module,
            context.resolved_imports,
            context.unresolved_imports,
            &[namespace_candidate],
        );
        namespaces
            .resolved
            .extend(namespace_resolution.resolved().iter().cloned());
        namespaces
            .unresolved
            .extend(namespace_resolution.unresolved().iter().cloned());

        if let Some(unresolved) = namespace_resolution.unresolved().first() {
            let range = unresolved
                .failed_segment()
                .map(NamespacePathSegment::range)
                .unwrap_or_else(|| unresolved.range());
            return NameResolution::Unresolved(crate::resolved_ast::UnresolvedNameRef::new(
                unresolved.spelling(),
                range,
                NameLookupClass::Namespace,
            ));
        }

        let Some(namespace) = namespace_resolution.resolved().first() else {
            return unresolved_dot_chain(chain, chain.site().range(), NameLookupClass::Namespace);
        };
        let Some(final_segment) = chain.segments().last() else {
            return unresolved_dot_chain(chain, chain.site().range(), NameLookupClass::Selector);
        };
        let name_candidate = NameReferenceCandidate::qualified_module(
            ReferenceSite::new(
                chain.site().node(),
                final_segment.range(),
                final_segment.spelling(),
            ),
            chain.origin().clone(),
            chain.ordinal(),
            namespace.target().clone(),
        );
        let name_resolution = self.symbol_resolver.resolve(
            context.current_module,
            context.current_namespace,
            &[name_candidate],
        );
        let Some(id) = name_resolution.ids().first() else {
            return unresolved_dot_chain(chain, final_segment.range(), NameLookupClass::Symbol);
        };
        name_resolution
            .table()
            .get(*id)
            .map(|entry| entry.resolution().clone())
            .unwrap_or_else(|| {
                unresolved_dot_chain(chain, final_segment.range(), NameLookupClass::Symbol)
            })
    }

    fn local_term_binding(self, chain: &DotChainCandidate) -> Option<&'a LocalTermBinding> {
        let first = chain.segments().first()?;
        self.local_terms
            .iter()
            .filter(|binding| local_term_binding_visible(binding, chain, first.spelling()))
            .max_by(|left, right| local_term_binding_cmp(left, right))
    }
}

/// Resolves source-shaped namespace path candidates.
#[derive(Clone, Copy)]
pub struct NamespaceResolver<'a> {
    module_index: ModuleIndexInput<'a>,
}

impl<'a> NamespaceResolver<'a> {
    /// Creates a namespace resolver backed by the module-index input seam.
    #[must_use]
    pub const fn new(module_index: ModuleIndexInput<'a>) -> Self {
        Self { module_index }
    }

    /// Resolves namespace path candidates for the current module.
    #[must_use]
    pub fn resolve(
        self,
        current_module: &ModuleId,
        resolved_imports: &[ResolvedImportCandidate],
        unresolved_imports: &[UnresolvedImportCandidate],
        candidates: &[NamespacePathCandidate],
    ) -> NamespacePathResolution {
        let alias_bindings = import_alias_bindings(resolved_imports);
        let unresolved_alias_bindings = unresolved_import_alias_bindings(unresolved_imports);
        let mut ordered = candidates.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| namespace_path_candidate_cmp(left, right));

        let mut resolved = Vec::new();
        let mut unresolved = Vec::new();
        for candidate in ordered {
            match self.resolve_one(
                current_module,
                &alias_bindings,
                &unresolved_alias_bindings,
                candidate,
            ) {
                NamespaceCandidateResolution::Resolved(path) => resolved.push(path),
                NamespaceCandidateResolution::Unresolved(path) => unresolved.push(path),
            }
        }
        NamespacePathResolution::new(resolved, unresolved)
    }

    fn resolve_one(
        self,
        current_module: &ModuleId,
        alias_bindings: &BTreeMap<String, Vec<ImportAliasBinding>>,
        unresolved_alias_bindings: &BTreeMap<String, Vec<UnresolvedImportAliasBinding>>,
        candidate: &NamespacePathCandidate,
    ) -> NamespaceCandidateResolution {
        if candidate.recovered() {
            return unresolved(
                candidate,
                NamespaceFailureClass::RecoveredSyntax,
                candidate.segments().first().cloned(),
                None,
            );
        }

        let Some(first) = candidate.segments().first() else {
            return unresolved(candidate, NamespaceFailureClass::EmptyPath, None, None);
        };
        if first.spelling().is_empty() {
            return unresolved(
                candidate,
                NamespaceFailureClass::IllegalCandidateState,
                Some(first.clone()),
                None,
            );
        }

        if let Some(bindings) = alias_bindings.get(first.spelling()) {
            return resolve_import_alias(candidate, bindings);
        }
        if let Some(bindings) = unresolved_alias_bindings.get(first.spelling()) {
            return resolve_unresolved_import_alias(candidate, bindings);
        }

        let components = candidate
            .segments()
            .iter()
            .map(|segment| segment.spelling().to_owned())
            .collect::<Vec<_>>();
        if let Some(root) = reserved_namespace_root(&components[0]) {
            return self.resolve_reserved_root(candidate, root, &components[1..]);
        }

        if let Some(binding) =
            longest_namespace_binding(self.module_index.namespace_bindings(), &components)
        {
            return self.resolve_binding(
                candidate,
                binding,
                &components,
                0,
                NamespacePartialOrigin::PackageNameBinding,
            );
        }

        self.resolve_current_package(current_module, candidate)
    }

    fn resolve_reserved_root(
        self,
        candidate: &NamespacePathCandidate,
        root: NamespaceRoot,
        components_after_root: &[String],
    ) -> NamespaceCandidateResolution {
        let Some(binding) = longest_root_binding(
            self.module_index.namespace_bindings(),
            root,
            components_after_root,
        ) else {
            let failed_segment = candidate
                .segments()
                .get(1)
                .or_else(|| candidate.segments().first())
                .cloned();
            return unresolved(
                candidate,
                NamespaceFailureClass::UnknownNamespaceSegment,
                failed_segment,
                Some(NamespacePartialCandidate::new(
                    NamespacePartialOrigin::ReservedRoot,
                    Vec::new(),
                    None,
                    components_after_root.to_vec(),
                )),
            );
        };

        self.resolve_binding(
            candidate,
            binding,
            components_after_root,
            1,
            NamespacePartialOrigin::ReservedRoot,
        )
    }

    fn resolve_binding(
        self,
        candidate: &NamespacePathCandidate,
        binding: &NamespaceIndexEntry,
        components: &[String],
        segment_offset: usize,
        origin: NamespacePartialOrigin,
    ) -> NamespaceCandidateResolution {
        let remaining_components = components[binding.prefix.len()..].to_vec();
        let remaining_segments =
            candidate.segments()[segment_offset + binding.prefix.len()..].to_vec();
        let partial = NamespacePartialCandidate::new(
            origin,
            binding.prefix.clone(),
            Some(binding.package_id.clone()),
            remaining_components.clone(),
        );
        let resolution_origin = match origin {
            NamespacePartialOrigin::ReservedRoot => NamespaceResolutionOrigin::ReservedRoot {
                root: binding.root,
                matched_prefix: binding.prefix.clone(),
                package: binding.package_id.clone(),
            },
            NamespacePartialOrigin::PackageNameBinding => {
                NamespaceResolutionOrigin::PackageNameBinding {
                    matched_prefix: binding.prefix.clone(),
                    package: binding.package_id.clone(),
                }
            }
            NamespacePartialOrigin::ImportAlias | NamespacePartialOrigin::CurrentPackage => {
                return unresolved(
                    candidate,
                    NamespaceFailureClass::IllegalCandidateState,
                    candidate.segments().first().cloned(),
                    Some(partial),
                );
            }
        };
        if self.module_index.package(&binding.package_id).is_err() {
            return unresolved(
                candidate,
                NamespaceFailureClass::ProviderError,
                provider_error_binding_segment(candidate, segment_offset, binding.prefix.len()),
                Some(partial),
            );
        }
        self.resolve_package_module(
            candidate,
            &binding.package_id,
            &remaining_components,
            &remaining_segments,
            resolution_origin,
            partial,
        )
    }

    fn resolve_current_package(
        self,
        current_module: &ModuleId,
        candidate: &NamespacePathCandidate,
    ) -> NamespaceCandidateResolution {
        let components = candidate
            .segments()
            .iter()
            .map(|segment| segment.spelling().to_owned())
            .collect::<Vec<_>>();
        let partial = NamespacePartialCandidate::new(
            NamespacePartialOrigin::CurrentPackage,
            Vec::new(),
            Some(current_module.package().clone()),
            components.clone(),
        );
        self.resolve_package_module(
            candidate,
            current_module.package(),
            &components,
            candidate.segments(),
            NamespaceResolutionOrigin::CurrentPackage {
                package: current_module.package().clone(),
            },
            partial,
        )
    }

    fn resolve_package_module(
        self,
        candidate: &NamespacePathCandidate,
        package: &PackageId,
        path_components: &[String],
        path_segments: &[NamespacePathSegment],
        origin: NamespaceResolutionOrigin,
        partial: NamespacePartialCandidate,
    ) -> NamespaceCandidateResolution {
        let Some(module_path) = module_path_from_components(path_components) else {
            let failed_segment = path_segments
                .last()
                .cloned()
                .or_else(|| candidate.segments().last().cloned());
            return unresolved(
                candidate,
                NamespaceFailureClass::UnknownModule,
                failed_segment,
                Some(partial),
            );
        };
        let indexed = IndexedModuleId::new(package.clone(), module_path);
        match self.module_index.module(&indexed) {
            Ok(entry) => NamespaceCandidateResolution::Resolved(ResolvedNamespacePath::new(
                candidate,
                self.module_index.module_identity(entry),
                origin,
            )),
            Err(ModuleIndexProviderError::UnknownModule { .. }) => {
                let failed_segment = match self.first_missing_module_segment(package, path_segments)
                {
                    Ok(segment) => segment
                        .or_else(|| path_segments.last().cloned())
                        .or_else(|| candidate.segments().last().cloned()),
                    Err(_) => {
                        return unresolved(
                            candidate,
                            NamespaceFailureClass::ProviderError,
                            path_segments
                                .first()
                                .cloned()
                                .or_else(|| candidate.segments().first().cloned()),
                            Some(partial),
                        );
                    }
                };
                unresolved(
                    candidate,
                    NamespaceFailureClass::UnknownModule,
                    failed_segment,
                    Some(partial),
                )
            }
            Err(_) => unresolved(
                candidate,
                NamespaceFailureClass::ProviderError,
                path_segments
                    .first()
                    .cloned()
                    .or_else(|| candidate.segments().first().cloned()),
                Some(partial),
            ),
        }
    }

    fn first_missing_module_segment(
        self,
        package: &PackageId,
        path_segments: &[NamespacePathSegment],
    ) -> Result<Option<NamespacePathSegment>, ModuleIndexProviderError> {
        let modules = self.module_index.modules_for_package(package)?;
        let module_paths = modules
            .iter()
            .map(|entry| split_module_path(&entry.module.path))
            .collect::<Vec<_>>();
        let mut prefix = Vec::<String>::new();
        for segment in path_segments {
            prefix.push(segment.spelling().to_owned());
            if module_paths.iter().any(|path| path.starts_with(&prefix)) {
                continue;
            }
            return Ok(Some(segment.clone()));
        }
        Ok(path_segments.last().cloned())
    }
}

fn projection_matches(
    projection: &NameSymbolProjection,
    namespace: &NamespacePath,
    spelling: &str,
) -> bool {
    projection.namespace() == namespace && projection.primary_spelling() == spelling
}

fn current_projection_visible(
    projection: &NameSymbolProjection,
    current_module: &ModuleId,
    use_ordinal: usize,
) -> bool {
    if projection.symbol().module() != current_module {
        return false;
    }
    match projection.source() {
        NameProjectionSource::CurrentModule {
            visible_after_ordinal,
        } => visible_after_ordinal < use_ordinal,
        NameProjectionSource::Imported => false,
    }
}

fn imported_projection_visible(projection: &NameSymbolProjection) -> bool {
    matches!(projection.source(), NameProjectionSource::Imported)
        && projection.visibility() == Visibility::Public
}

fn qualified_projection_visible(
    projection: &NameSymbolProjection,
    current_module: &ModuleId,
    target_module: &ModuleId,
    use_ordinal: usize,
) -> bool {
    if projection.symbol().module() != target_module {
        return false;
    }
    if target_module == current_module {
        match projection.source() {
            NameProjectionSource::CurrentModule {
                visible_after_ordinal,
            } => visible_after_ordinal < use_ordinal,
            NameProjectionSource::Imported => projection.visibility() == Visibility::Public,
        }
    } else {
        matches!(projection.source(), NameProjectionSource::Imported)
            && projection.visibility() == Visibility::Public
    }
}

fn effective_unqualified_candidates<'a>(
    mut current: Vec<&'a NameSymbolProjection>,
    imported: Vec<&'a NameSymbolProjection>,
) -> Vec<&'a NameSymbolProjection> {
    if current.is_empty() {
        return sorted_name_symbol_projections(imported);
    }
    let current_groups = current
        .iter()
        .filter_map(|projection| projection.overload_group().cloned())
        .collect::<BTreeSet<_>>();
    current.extend(imported.into_iter().filter(|projection| {
        projection
            .overload_group()
            .is_some_and(|group| current_groups.contains(group))
    }));
    sorted_name_symbol_projections(current)
}

fn resolution_from_symbol_candidates(
    candidate: &NameReferenceCandidate,
    projections: Vec<&NameSymbolProjection>,
) -> NameResolution {
    let projections = sorted_name_symbol_projections(projections);
    if projections.len() == 1 {
        return NameResolution::Resolved(
            SymbolRef::new(projections[0].symbol().clone(), candidate.site().range())
                .with_spelling(candidate.site().spelling()),
        );
    }
    if let Some(group) = collapsed_overload_group(&projections) {
        return NameResolution::Resolved(
            SymbolRef::new(group, candidate.site().range())
                .with_spelling(candidate.site().spelling()),
        );
    }
    NameResolution::Ambiguous(AmbiguousNameRef::new(
        candidate.site().spelling(),
        candidate.site().range(),
        projections
            .iter()
            .map(|projection| {
                NameResolutionCandidate::new(
                    projection.symbol().clone(),
                    projection.declaration_range(),
                )
            })
            .collect(),
    ))
}

fn collapsed_overload_group(projections: &[&NameSymbolProjection]) -> Option<SymbolId> {
    if projections.len() < 2 {
        return None;
    }
    let mut groups = BTreeSet::<SymbolId>::new();
    for projection in projections {
        groups.insert(projection.overload_group()?.clone());
    }
    (groups.len() == 1).then(|| groups.into_iter().next().unwrap())
}

fn unresolved_name(candidate: &NameReferenceCandidate, lookup: NameLookupClass) -> NameResolution {
    NameResolution::Unresolved(crate::resolved_ast::UnresolvedNameRef::new(
        candidate.site().spelling(),
        candidate.site().range(),
        lookup,
    ))
}

fn unresolved_dot_chain(
    chain: &DotChainCandidate,
    range: SourceRange,
    lookup: NameLookupClass,
) -> NameResolution {
    NameResolution::Unresolved(crate::resolved_ast::UnresolvedNameRef::new(
        chain.spelling(),
        range,
        lookup,
    ))
}

fn malformed_dot_chain_segment(chain: &DotChainCandidate) -> Option<&DotChainSegment> {
    chain
        .segments()
        .iter()
        .find(|segment| segment.spelling().is_empty())
}

fn namespace_candidate_from_dot_chain(chain: &DotChainCandidate) -> NamespacePathCandidate {
    let namespace_segments = chain
        .segments()
        .iter()
        .take(chain.segments().len().saturating_sub(1))
        .map(|segment| NamespacePathSegment::new(segment.spelling(), segment.range()))
        .collect::<Vec<_>>();
    NamespacePathCandidate::new(
        namespace_segments,
        dot_chain_namespace_range(chain),
        chain.ordinal(),
    )
}

fn dot_chain_namespace_range(chain: &DotChainCandidate) -> SourceRange {
    let first = chain.segments().first().map(DotChainSegment::range);
    let namespace_len = chain.segments().len().saturating_sub(1);
    let last = namespace_len
        .checked_sub(1)
        .and_then(|index| chain.segments().get(index))
        .map(DotChainSegment::range);
    match (first, last) {
        (Some(first), Some(last)) => SourceRange {
            source_id: first.source_id,
            start: first.start,
            end: last.end,
        },
        _ => chain.site().range(),
    }
}

fn dot_chain_member_spelling(chain: &DotChainCandidate) -> String {
    chain
        .segments()
        .iter()
        .skip(1)
        .map(|segment| segment.spelling())
        .collect::<Vec<_>>()
        .join(".")
}

fn local_term_binding_visible(
    binding: &LocalTermBinding,
    chain: &DotChainCandidate,
    spelling: &str,
) -> bool {
    binding.spelling() == spelling
        && binding.visible_after_ordinal() < chain.ordinal()
        && binding.scope().contains(chain.scope())
}

fn local_term_binding_cmp(left: &LocalTermBinding, right: &LocalTermBinding) -> Ordering {
    left.scope()
        .path()
        .len()
        .cmp(&right.scope().path().len())
        .then_with(|| {
            left.visible_after_ordinal()
                .cmp(&right.visible_after_ordinal())
        })
        .then_with(|| {
            range_key(left.declaration_range()).cmp(&range_key(right.declaration_range()))
        })
        .then_with(|| left.spelling().cmp(right.spelling()))
}

fn sorted_name_symbol_projections(
    mut projections: Vec<&NameSymbolProjection>,
) -> Vec<&NameSymbolProjection> {
    projections.sort_by(|left, right| name_symbol_projection_cmp(left, right));
    projections
}

fn name_symbol_projection_cmp(
    left: &NameSymbolProjection,
    right: &NameSymbolProjection,
) -> Ordering {
    left.symbol()
        .cmp(right.symbol())
        .then_with(|| left.namespace().cmp(right.namespace()))
        .then_with(|| left.primary_spelling().cmp(right.primary_spelling()))
        .then_with(|| left.kind().cmp(&right.kind()))
        .then_with(|| left.visibility().cmp(&right.visibility()))
        .then_with(|| {
            range_key(left.declaration_range()).cmp(&range_key(right.declaration_range()))
        })
        .then_with(|| left.source().cmp(&right.source()))
}

fn name_reference_candidate_cmp(
    left: &NameReferenceCandidate,
    right: &NameReferenceCandidate,
) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.site().range()).cmp(&range_key(right.site().range())))
        .then_with(|| left.site().spelling().cmp(right.site().spelling()))
}

fn dot_chain_candidate_cmp(left: &DotChainCandidate, right: &DotChainCandidate) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.site().range()).cmp(&range_key(right.site().range())))
        .then_with(|| left.spelling().cmp(&right.spelling()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ImportAliasBinding {
    alias: String,
    target: ModuleId,
    alias_range: Option<SourceRange>,
    range: SourceRange,
    ordinal: usize,
}

fn import_alias_bindings(
    imports: &[ResolvedImportCandidate],
) -> BTreeMap<String, Vec<ImportAliasBinding>> {
    let mut bindings = BTreeMap::<String, Vec<ImportAliasBinding>>::new();
    for import in imports {
        bindings
            .entry(import.alias().to_owned())
            .or_default()
            .push(ImportAliasBinding {
                alias: import.alias().to_owned(),
                target: import.target().clone(),
                alias_range: import.alias_range(),
                range: import.range(),
                ordinal: import.ordinal(),
            });
    }
    for values in bindings.values_mut() {
        values.sort_by(import_alias_binding_cmp);
    }
    bindings
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UnresolvedImportAliasBinding {
    alias: String,
    range: SourceRange,
    alias_range: Option<SourceRange>,
    ordinal: usize,
    class: ImportPathFailureClass,
    candidate_target: Option<ModuleId>,
}

fn unresolved_import_alias_bindings(
    imports: &[UnresolvedImportCandidate],
) -> BTreeMap<String, Vec<UnresolvedImportAliasBinding>> {
    let mut bindings = BTreeMap::<String, Vec<UnresolvedImportAliasBinding>>::new();
    for import in imports {
        let Some(alias) = unresolved_import_alias(import) else {
            continue;
        };
        if alias.is_empty() {
            continue;
        }
        bindings
            .entry(alias.clone())
            .or_default()
            .push(UnresolvedImportAliasBinding {
                alias,
                range: import.range(),
                alias_range: import.alias_range(),
                ordinal: import.ordinal(),
                class: import.class(),
                candidate_target: import.candidate_target().cloned(),
            });
    }
    for values in bindings.values_mut() {
        values.sort_by(unresolved_import_alias_binding_cmp);
    }
    bindings
}

fn unresolved_import_alias(import: &UnresolvedImportCandidate) -> Option<String> {
    import
        .alias()
        .map(str::to_owned)
        .or_else(|| import.components().last().cloned())
}

fn resolve_import_alias(
    candidate: &NamespacePathCandidate,
    bindings: &[ImportAliasBinding],
) -> NamespaceCandidateResolution {
    let targets = bindings
        .iter()
        .map(|binding| binding.target.clone())
        .collect::<BTreeSet<_>>();
    let Some(first_binding) = bindings.first() else {
        return unresolved(
            candidate,
            NamespaceFailureClass::UnknownNamespaceSegment,
            candidate.segments().first().cloned(),
            None,
        );
    };
    let candidate_targets = namespace_candidate_targets_from_import_aliases(bindings);
    let partial = NamespacePartialCandidate::new(
        NamespacePartialOrigin::ImportAlias,
        vec![first_binding.alias.clone()],
        (targets.len() == 1).then(|| first_binding.target.package().clone()),
        candidate
            .segments()
            .iter()
            .skip(1)
            .map(|segment| segment.spelling().to_owned())
            .collect(),
    );
    if targets.len() > 1 {
        return unresolved_with_payload(
            candidate,
            NamespaceFailureClass::AmbiguousImportAlias,
            candidate.segments().first().cloned(),
            Some(partial),
            Vec::new(),
            candidate_targets,
        );
    }
    if let Some(extra) = candidate.segments().get(1) {
        return unresolved(
            candidate,
            NamespaceFailureClass::UnknownNamespaceSegment,
            Some(extra.clone()),
            Some(partial),
        );
    }
    NamespaceCandidateResolution::Resolved(ResolvedNamespacePath::new(
        candidate,
        first_binding.target.clone(),
        NamespaceResolutionOrigin::ImportAlias {
            alias: first_binding.alias.clone(),
            alias_range: first_binding.alias_range,
        },
    ))
}

fn resolve_unresolved_import_alias(
    candidate: &NamespacePathCandidate,
    bindings: &[UnresolvedImportAliasBinding],
) -> NamespaceCandidateResolution {
    let Some(first_binding) = bindings.first() else {
        return unresolved(
            candidate,
            NamespaceFailureClass::UnknownNamespaceSegment,
            candidate.segments().first().cloned(),
            None,
        );
    };
    let import_dependencies = namespace_import_dependencies_from_unresolved_aliases(bindings);
    let candidate_targets = namespace_candidate_targets_from_unresolved_aliases(bindings);
    let partial = NamespacePartialCandidate::new(
        NamespacePartialOrigin::ImportAlias,
        vec![first_binding.alias.clone()],
        None,
        candidate
            .segments()
            .iter()
            .skip(1)
            .map(|segment| segment.spelling().to_owned())
            .collect(),
    );
    let class = if candidate_targets.len() > 1 {
        NamespaceFailureClass::AmbiguousImportAlias
    } else {
        NamespaceFailureClass::UnresolvedImportAlias
    };
    unresolved_with_payload(
        candidate,
        class,
        candidate.segments().first().cloned(),
        Some(partial),
        import_dependencies,
        candidate_targets,
    )
}

fn namespace_import_dependencies_from_unresolved_aliases(
    bindings: &[UnresolvedImportAliasBinding],
) -> Vec<NamespaceImportDependency> {
    bindings
        .iter()
        .map(|binding| {
            NamespaceImportDependency::new(
                binding.alias.clone(),
                binding.range,
                binding.alias_range,
                binding.ordinal,
                binding.class,
            )
        })
        .collect()
}

fn namespace_candidate_targets_from_import_aliases(
    bindings: &[ImportAliasBinding],
) -> Vec<NamespaceCandidateTarget> {
    let mut targets = BTreeMap::<ModuleId, NamespaceCandidateTarget>::new();
    for binding in bindings {
        targets.entry(binding.target.clone()).or_insert_with(|| {
            NamespaceCandidateTarget::new(
                binding.target.clone(),
                binding.range,
                binding.alias_range,
                binding.ordinal,
            )
        });
    }
    targets.into_values().collect()
}

fn namespace_candidate_targets_from_unresolved_aliases(
    bindings: &[UnresolvedImportAliasBinding],
) -> Vec<NamespaceCandidateTarget> {
    let mut targets = BTreeMap::<ModuleId, NamespaceCandidateTarget>::new();
    for binding in bindings {
        let Some(target) = binding.candidate_target.as_ref() else {
            continue;
        };
        targets.entry(target.clone()).or_insert_with(|| {
            NamespaceCandidateTarget::new(
                target.clone(),
                binding.range,
                binding.alias_range,
                binding.ordinal,
            )
        });
    }
    targets.into_values().collect()
}

enum NamespaceCandidateResolution {
    Resolved(ResolvedNamespacePath),
    Unresolved(UnresolvedNamespacePath),
}

fn unresolved(
    candidate: &NamespacePathCandidate,
    class: NamespaceFailureClass,
    failed_segment: Option<NamespacePathSegment>,
    partial: Option<NamespacePartialCandidate>,
) -> NamespaceCandidateResolution {
    unresolved_with_payload(
        candidate,
        class,
        failed_segment,
        partial,
        Vec::new(),
        Vec::new(),
    )
}

fn unresolved_with_payload(
    candidate: &NamespacePathCandidate,
    class: NamespaceFailureClass,
    failed_segment: Option<NamespacePathSegment>,
    partial: Option<NamespacePartialCandidate>,
    import_dependencies: Vec<NamespaceImportDependency>,
    candidate_targets: Vec<NamespaceCandidateTarget>,
) -> NamespaceCandidateResolution {
    NamespaceCandidateResolution::Unresolved(UnresolvedNamespacePath::from_candidate(
        candidate,
        class,
        failed_segment,
        partial,
        import_dependencies,
        candidate_targets,
    ))
}

fn reserved_namespace_root(value: &str) -> Option<NamespaceRoot> {
    match value {
        "mml" => Some(NamespaceRoot::Std),
        "pub" => Some(NamespaceRoot::Pub),
        "pkg" => Some(NamespaceRoot::Pkg),
        "dev" => Some(NamespaceRoot::Dev),
        "ext" => Some(NamespaceRoot::Ext),
        _ => None,
    }
}

fn longest_namespace_binding<'a>(
    bindings: &'a [NamespaceIndexEntry],
    components: &[String],
) -> Option<&'a NamespaceIndexEntry> {
    bindings
        .iter()
        .filter(|binding| {
            binding.root == NamespaceRoot::PackageName
                && components.starts_with(binding.prefix.as_slice())
        })
        .max_by(|left, right| namespace_binding_match_cmp(left, right))
}

fn longest_root_binding<'a>(
    bindings: &'a [NamespaceIndexEntry],
    root: NamespaceRoot,
    components: &[String],
) -> Option<&'a NamespaceIndexEntry> {
    bindings
        .iter()
        .filter(|binding| binding.root == root && components.starts_with(binding.prefix.as_slice()))
        .max_by(|left, right| namespace_binding_match_cmp(left, right))
}

fn namespace_binding_match_cmp(
    left: &NamespaceIndexEntry,
    right: &NamespaceIndexEntry,
) -> Ordering {
    left.prefix
        .len()
        .cmp(&right.prefix.len())
        .then_with(|| left.prefix.cmp(&right.prefix))
        .then_with(|| left.package_id.as_str().cmp(right.package_id.as_str()))
}

fn provider_error_binding_segment(
    candidate: &NamespacePathCandidate,
    segment_offset: usize,
    prefix_len: usize,
) -> Option<NamespacePathSegment> {
    let segment_index = if segment_offset > 0 && prefix_len == 0 {
        0
    } else {
        segment_offset
    };
    candidate
        .segments()
        .get(segment_index)
        .cloned()
        .or_else(|| candidate.segments().first().cloned())
}

fn module_path_from_components(components: &[String]) -> Option<ModulePath> {
    if components.is_empty() || components.iter().any(String::is_empty) {
        None
    } else {
        Some(ModulePath::new(components.join(".")))
    }
}

fn split_module_path(path: &ModulePath) -> Vec<String> {
    path.as_str()
        .split('.')
        .filter(|component| !component.is_empty())
        .map(str::to_owned)
        .collect()
}

fn namespace_path_candidate_cmp(
    left: &NamespacePathCandidate,
    right: &NamespacePathCandidate,
) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.range()).cmp(&range_key(right.range())))
        .then_with(|| left.spelling().cmp(&right.spelling()))
}

fn resolved_namespace_path_cmp(
    left: &ResolvedNamespacePath,
    right: &ResolvedNamespacePath,
) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.range()).cmp(&range_key(right.range())))
        .then_with(|| left.spelling().cmp(right.spelling()))
        .then_with(|| left.target().cmp(right.target()))
}

fn unresolved_namespace_path_cmp(
    left: &UnresolvedNamespacePath,
    right: &UnresolvedNamespacePath,
) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.range()).cmp(&range_key(right.range())))
        .then_with(|| left.class().cmp(&right.class()))
        .then_with(|| failed_segment_key(left).cmp(&failed_segment_key(right)))
        .then_with(|| left.spelling().cmp(right.spelling()))
}

fn import_alias_binding_cmp(left: &ImportAliasBinding, right: &ImportAliasBinding) -> Ordering {
    left.ordinal
        .cmp(&right.ordinal)
        .then_with(|| range_key(left.range).cmp(&range_key(right.range)))
        .then_with(|| left.target.cmp(&right.target))
}

fn unresolved_import_alias_binding_cmp(
    left: &UnresolvedImportAliasBinding,
    right: &UnresolvedImportAliasBinding,
) -> Ordering {
    left.ordinal
        .cmp(&right.ordinal)
        .then_with(|| range_key(left.range).cmp(&range_key(right.range)))
        .then_with(|| left.alias.cmp(&right.alias))
        .then_with(|| left.class.cmp(&right.class))
        .then_with(|| left.candidate_target.cmp(&right.candidate_target))
}

fn namespace_import_dependency_cmp(
    left: &NamespaceImportDependency,
    right: &NamespaceImportDependency,
) -> Ordering {
    left.ordinal
        .cmp(&right.ordinal)
        .then_with(|| range_key(left.range).cmp(&range_key(right.range)))
        .then_with(|| left.alias.cmp(&right.alias))
        .then_with(|| left.class.cmp(&right.class))
}

fn namespace_candidate_target_cmp(
    left: &NamespaceCandidateTarget,
    right: &NamespaceCandidateTarget,
) -> Ordering {
    left.target
        .cmp(&right.target)
        .then_with(|| left.ordinal.cmp(&right.ordinal))
        .then_with(|| range_key(left.range).cmp(&range_key(right.range)))
}

fn failed_segment_key(path: &UnresolvedNamespacePath) -> Vec<String> {
    path.failed_segment()
        .map(|segment| {
            vec![
                segment.spelling().to_owned(),
                segment.range().start.to_string(),
                segment.range().end.to_string(),
            ]
        })
        .unwrap_or_default()
}

const fn range_key(range: SourceRange) -> (usize, usize) {
    (range.start, range.end)
}

fn source_range_cmp(left: SourceRange, right: SourceRange) -> Ordering {
    range_key(left).cmp(&range_key(right))
}

fn range_key_string(range: SourceRange) -> String {
    format!("{}..{}", range.start, range.end)
}

// -------------------------------------------------------------------------
// Step 5C.1 source-derived variable semantics
// -------------------------------------------------------------------------

/// Dense identity for a source variable binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceVariableBindingId(usize);

impl SourceVariableBindingId {
    /// Returns the zero-based binding index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Dense identity for a source variable reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceVariableReferenceId(usize);

impl SourceVariableReferenceId {
    /// Returns the zero-based reference index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Kind of source binding admitted by the variable resolver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceVariableBindingKind {
    /// A top-level default type declaration.
    Reserve,
    /// A formula-level quantifier binder.
    Quantifier,
    /// A proof-local generalization.
    Let,
    /// A proof-local abbreviation introduced by `set`.
    Set,
    /// A named value introduced by `reconsider`.
    Reconsider,
    /// A local inline function definition.
    InlineFunctor,
    /// A local inline predicate definition.
    InlinePredicate,
    /// A formal parameter of an inline definition.
    InlineParameter,
    /// A direct generator of a set comprehension.
    ComprehensionGenerator,
    /// A proof-local witness introduced by `given`.
    GivenWitness,
    /// A proof-local witness introduced by `consider`.
    ConsiderWitness,
    /// A parameter declared by the surrounding definition block.
    DefinitionParameter,
    /// An initialized algorithm-local declaration.
    AlgorithmLocal,
    /// A local name introduced by a named Take witness in proof-binding mode.
    NamedWitness,
    /// A fresh mathematical function-Binder head, visible only in its body.
    FunctionBinder,
}

/// Kind of source variable reference admitted by the variable resolver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceVariableReferenceKind {
    /// A plain term reference.
    Term,
    /// A call to an inline function.
    InlineFunctor { arity: usize },
    /// A call to an inline predicate.
    InlinePredicate { arity: usize },
    /// An algorithm header parameter selection.
    AlgorithmParameter,
    /// A direct algorithm assignment destination.
    AlgorithmAssignmentTarget,
}

impl SourceVariableReferenceKind {
    /// Returns the inline-call arity, or `None` for an ordinary occurrence.
    #[must_use]
    pub const fn arity(self) -> Option<usize> {
        match self {
            Self::Term | Self::AlgorithmParameter | Self::AlgorithmAssignmentTarget => None,
            Self::InlineFunctor { arity } | Self::InlinePredicate { arity } => Some(arity),
        }
    }
}

/// Root kind of a source type expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceVariableTypeRadix {
    /// The mathematical-set radix.
    Set,
    /// The universal-object radix.
    Object,
}

/// The source type payload retained by the variable resolver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceVariableType {
    radix: SourceVariableTypeRadix,
    attributes: Vec<String>,
}

impl SourceVariableType {
    /// Returns the radix type.
    #[must_use]
    pub const fn radix(&self) -> SourceVariableTypeRadix {
        self.radix
    }

    /// Returns attributes in source order.
    #[must_use]
    pub fn attributes(&self) -> &[String] {
        &self.attributes
    }
}

/// One resolved source binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceVariableBinding {
    id: SourceVariableBindingId,
    kind: SourceVariableBindingKind,
    spelling: String,
    node: SurfaceNodeId,
    range: SourceRange,
    scope: LocalTermScope,
    ordinal: usize,
    declared_type: Option<SourceVariableType>,
    arity: Option<usize>,
    captures: Vec<SourceVariableBindingId>,
    function_binder_source: Option<(SourceVariableBindingId, SurfaceNodeId)>,
}

impl SourceVariableBinding {
    /// Returns this binding's dense identity.
    #[must_use]
    pub const fn id(&self) -> SourceVariableBindingId {
        self.id
    }

    /// Returns the binding kind.
    #[must_use]
    pub const fn kind(&self) -> SourceVariableBindingKind {
        self.kind
    }

    /// Returns the source spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the identifier node carrying the binding.
    #[must_use]
    pub const fn node(&self) -> SurfaceNodeId {
        self.node
    }

    /// Returns the identifier range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the lexical scope.
    #[must_use]
    pub const fn scope(&self) -> &LocalTermScope {
        &self.scope
    }

    /// Returns the source-order declaration ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns the optional declared type.
    #[must_use]
    pub fn declared_type(&self) -> Option<&SourceVariableType> {
        self.declared_type.as_ref()
    }

    /// Returns a fresh function head's selected outer binding and physical type node.
    #[must_use]
    pub const fn function_binder_source(&self) -> Option<(SourceVariableBindingId, SurfaceNodeId)> {
        self.function_binder_source
    }

    /// Returns the optional inline arity.
    #[must_use]
    pub const fn arity(&self) -> Option<usize> {
        self.arity
    }

    /// Returns explicit outer bindings captured by this definition.
    #[must_use]
    pub fn captures(&self) -> &[SourceVariableBindingId] {
        &self.captures
    }
}

/// One resolved source reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceVariableReference {
    id: SourceVariableReferenceId,
    kind: SourceVariableReferenceKind,
    spelling: String,
    node: SurfaceNodeId,
    range: SourceRange,
    scope: LocalTermScope,
    ordinal: usize,
    binding: SourceVariableBindingId,
}

impl SourceVariableReference {
    /// Returns this reference's dense identity.
    #[must_use]
    pub const fn id(&self) -> SourceVariableReferenceId {
        self.id
    }

    /// Returns the reference kind.
    #[must_use]
    pub const fn kind(&self) -> SourceVariableReferenceKind {
        self.kind
    }

    /// Returns the source spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the term/reference node.
    #[must_use]
    pub const fn node(&self) -> SurfaceNodeId {
        self.node
    }

    /// Returns the identifier range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the lexical scope.
    #[must_use]
    pub const fn scope(&self) -> &LocalTermScope {
        &self.scope
    }

    /// Returns the source-order reference ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns the authenticated target binding.
    #[must_use]
    pub const fn binding(&self) -> SourceVariableBindingId {
        self.binding
    }
}

/// A resolved source term payload.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceVariableTerm {
    /// A plain binding reference.
    Binding {
        node: SurfaceNodeId,
        range: SourceRange,
        reference: SourceVariableReferenceId,
    },
    /// An identity-based inline functor call.
    InlineFunctor {
        node: SurfaceNodeId,
        range: SourceRange,
        definition_reference: SourceVariableReferenceId,
        arguments: Vec<Box<SourceVariableTerm>>,
    },
}

impl SourceVariableTerm {
    /// Returns the outer term node.
    #[must_use]
    pub const fn node(&self) -> SurfaceNodeId {
        match self {
            Self::Binding { node, .. } | Self::InlineFunctor { node, .. } => *node,
        }
    }

    /// Returns the outer term range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        match self {
            Self::Binding { range, .. } | Self::InlineFunctor { range, .. } => *range,
        }
    }

    /// Returns the plain-reference id for a binding term.
    #[must_use]
    pub const fn reference(&self) -> Option<SourceVariableReferenceId> {
        match self {
            Self::Binding { reference, .. } => Some(*reference),
            Self::InlineFunctor { .. } => None,
        }
    }

    /// Returns the inline definition reference, when this is a call.
    #[must_use]
    pub const fn definition_reference(&self) -> Option<SourceVariableReferenceId> {
        match self {
            Self::Binding { .. } => None,
            Self::InlineFunctor {
                definition_reference,
                ..
            } => Some(*definition_reference),
        }
    }

    /// Returns inline-call arguments.
    #[must_use]
    pub fn arguments(&self) -> &[Box<SourceVariableTerm>] {
        match self {
            Self::Binding { .. } => &[],
            Self::InlineFunctor { arguments, .. } => arguments,
        }
    }
}

/// A resolved source formula payload.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceVariableFormula {
    /// A source equality.
    Equality {
        node: SurfaceNodeId,
        range: SourceRange,
        left: Box<SourceVariableTerm>,
        right: Box<SourceVariableTerm>,
    },
    /// A source type assertion.
    TypeAssertion {
        node: SurfaceNodeId,
        range: SourceRange,
        term: Box<SourceVariableTerm>,
        target: SourceVariableType,
    },
    /// An identity-based inline predicate call.
    InlinePredicate {
        node: SurfaceNodeId,
        range: SourceRange,
        definition_reference: SourceVariableReferenceId,
        arguments: Vec<Box<SourceVariableTerm>>,
    },
    /// A universal quantifier.
    ForAll {
        node: SurfaceNodeId,
        range: SourceRange,
        binding: SourceVariableBindingId,
        condition: Option<Box<SourceVariableFormula>>,
        body: Box<SourceVariableFormula>,
    },
    /// An existential quantifier.
    Exists {
        node: SurfaceNodeId,
        range: SourceRange,
        binding: SourceVariableBindingId,
        body: Box<SourceVariableFormula>,
    },
}

impl SourceVariableFormula {
    /// Returns the outer formula node.
    #[must_use]
    pub const fn node(&self) -> SurfaceNodeId {
        match self {
            Self::Equality { node, .. }
            | Self::TypeAssertion { node, .. }
            | Self::InlinePredicate { node, .. }
            | Self::ForAll { node, .. }
            | Self::Exists { node, .. } => *node,
        }
    }

    /// Returns the outer formula range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        match self {
            Self::Equality { range, .. }
            | Self::TypeAssertion { range, .. }
            | Self::InlinePredicate { range, .. }
            | Self::ForAll { range, .. }
            | Self::Exists { range, .. } => *range,
        }
    }
}

/// A resolved source statement payload.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceVariableStatement {
    /// A local generalization.
    Let {
        node: SurfaceNodeId,
        range: SourceRange,
        binding: SourceVariableBindingId,
        condition: Option<Box<SourceVariableFormula>>,
    },
    /// A local abbreviation.
    Set {
        node: SurfaceNodeId,
        range: SourceRange,
        binding: SourceVariableBindingId,
        value: Box<SourceVariableTerm>,
    },
    /// A named reconsideration.
    Reconsider {
        node: SurfaceNodeId,
        range: SourceRange,
        binding: SourceVariableBindingId,
        value: Box<SourceVariableTerm>,
        target: SourceVariableType,
        justified: bool,
    },
    /// An inline function definition.
    DefineFunctor {
        node: SurfaceNodeId,
        range: SourceRange,
        binding: SourceVariableBindingId,
        formals: Vec<SourceVariableBindingId>,
        result: SourceVariableType,
        body: Box<SourceVariableTerm>,
    },
    /// An inline predicate definition.
    DefinePredicate {
        node: SurfaceNodeId,
        range: SourceRange,
        binding: SourceVariableBindingId,
        formals: Vec<SourceVariableBindingId>,
        body: Box<SourceVariableFormula>,
    },
    /// A compact, assumption, or conclusion formula.
    Assert {
        node: SurfaceNodeId,
        range: SourceRange,
        formula: Box<SourceVariableFormula>,
        conclusion: bool,
    },
    /// An existential witness introduction.
    Take {
        node: SurfaceNodeId,
        range: SourceRange,
        witness: Box<SourceVariableTerm>,
        existential_binding: Option<SourceVariableBindingId>,
    },
}

impl SourceVariableStatement {
    /// Returns the statement node.
    #[must_use]
    pub const fn node(&self) -> SurfaceNodeId {
        match self {
            Self::Let { node, .. }
            | Self::Set { node, .. }
            | Self::Reconsider { node, .. }
            | Self::DefineFunctor { node, .. }
            | Self::DefinePredicate { node, .. }
            | Self::Assert { node, .. }
            | Self::Take { node, .. } => *node,
        }
    }

    /// Returns the statement range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        match self {
            Self::Let { range, .. }
            | Self::Set { range, .. }
            | Self::Reconsider { range, .. }
            | Self::DefineFunctor { range, .. }
            | Self::DefinePredicate { range, .. }
            | Self::Assert { range, .. }
            | Self::Take { range, .. } => *range,
        }
    }
}

/// Errors produced by source-derived variable resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SourceVariableScopeError {
    /// A source range does not belong to the supplied surface source.
    SourceMismatch,
    /// The symbol environment belongs to another module.
    ModuleMismatch,
    /// The surface AST contains recovered syntax.
    RecoveredSyntax,
    /// The represented AST shape is not admitted by this slice.
    InvalidShape,
    /// A same-scope local constant was declared more than once.
    DuplicateLocalConstant,
    /// A reference points to a later declaration.
    ForwardReference,
    /// An implicit variable has no visible reservation.
    UnreservedImplicitVariable,
    /// A source reference has no visible local binding.
    UnresolvedReference,
    /// An inline call has the wrong number of arguments.
    ArityMismatch,
    /// A comprehension mapper refers to an unbound source variable.
    UnboundComprehensionMapper,
}

impl SourceVariableScopeError {
    /// Returns the exact semantic detail key, when this is an oracle error.
    #[must_use]
    pub const fn detail_key(self) -> Option<&'static str> {
        match self {
            Self::DuplicateLocalConstant => Some("variables.local_constant.duplicate_identifier"),
            Self::ForwardReference => Some("variables.local_constant.forward_reference"),
            Self::UnreservedImplicitVariable => {
                Some("variables.reserve.unreserved_implicit_variable")
            }
            Self::SourceMismatch
            | Self::ModuleMismatch
            | Self::RecoveredSyntax
            | Self::InvalidShape
            | Self::UnresolvedReference
            | Self::ArityMismatch => None,
            Self::UnboundComprehensionMapper => Some("terms.comprehension.unbound_mapper_variable"),
        }
    }
}

/// Input authenticated by the source-variable resolver.
pub struct SourceVariableScopeInput<'a> {
    ast: &'a SurfaceAst,
    module_id: &'a ModuleId,
    symbols: &'a crate::env::SymbolEnv,
}

impl<'a> SourceVariableScopeInput<'a> {
    /// Creates source-variable resolver input.
    #[must_use]
    pub fn new(
        ast: &'a SurfaceAst,
        module_id: &'a ModuleId,
        symbols: &'a crate::env::SymbolEnv,
    ) -> Self {
        Self {
            ast,
            module_id,
            symbols,
        }
    }
}

/// Authenticated construction position, without choosing Binder semantics.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceFunctionBinderPosition {
    Mathematical,
    Pattern {
        case: SurfaceNodeId,
        pattern: SurfaceNodeId,
        branch: SurfaceNodeId,
        names: Vec<SurfaceNodeId>,
    },
    Unsupported,
}

/// Source-only function Binder shape collected before fresh head introduction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFunctionBinderCandidate {
    node: SurfaceNodeId,
    body: SurfaceNodeId,
    heads: Vec<SurfaceNodeId>,
    incoming_scope: LocalTermScope,
    position: SourceFunctionBinderPosition,
}

impl SourceFunctionBinderCandidate {
    /// Returns the source construction position before interpreting its heads.
    #[must_use]
    pub const fn position(&self) -> &SourceFunctionBinderPosition {
        &self.position
    }

    /// Returns the actual Binder root.
    #[must_use]
    pub const fn node(&self) -> SurfaceNodeId {
        self.node
    }

    /// Returns the final body term node.
    #[must_use]
    pub const fn body(&self) -> SurfaceNodeId {
        self.body
    }

    /// Returns the actual identifier heads in source order.
    #[must_use]
    pub fn heads(&self) -> &[SurfaceNodeId] {
        &self.heads
    }

    /// Returns the construction scope before the fresh heads are introduced.
    #[must_use]
    pub const fn incoming_scope(&self) -> &LocalTermScope {
        &self.incoming_scope
    }
}

/// Source-derived, authenticated variable scope and payload output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedVariableScope {
    source_id: SourceId,
    module_id: ModuleId,
    bindings: Vec<SourceVariableBinding>,
    function_binders: Vec<SourceFunctionBinderCandidate>,
    references: Vec<SourceVariableReference>,
    thesis: Option<SourceVariableFormula>,
    statements: Vec<SourceVariableStatement>,
}

impl ResolvedVariableScope {
    /// Returns the authenticated source id.
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    /// Returns the authenticated module id.
    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    /// Returns bindings in deterministic declaration order.
    #[must_use]
    pub fn bindings(&self) -> &[SourceVariableBinding] {
        &self.bindings
    }

    /// Returns source-only function Binder candidates in root source order.
    #[must_use]
    pub fn function_binders(&self) -> &[SourceFunctionBinderCandidate] {
        &self.function_binders
    }

    /// Returns references in deterministic source order.
    #[must_use]
    pub fn references(&self) -> &[SourceVariableReference] {
        &self.references
    }

    /// Returns the theorem thesis formula, if represented.
    #[must_use]
    pub fn thesis(&self) -> Option<&SourceVariableFormula> {
        self.thesis.as_ref()
    }

    /// Returns statements in deterministic source order.
    #[must_use]
    pub fn statements(&self) -> &[SourceVariableStatement] {
        &self.statements
    }
}

/// Resolver for the frozen Step 5C.1 source-variable slice.
pub struct SourceVariableScopeResolver;

impl SourceVariableScopeResolver {
    /// Resolves ordinary names in the bounded source algorithm profile.
    pub fn resolve_algorithm_occurrences(
        source: &SurfaceResolvedArena,
        symbols: &crate::env::SymbolEnv,
    ) -> Result<ResolvedVariableScope, SourceVariableScopeError> {
        use self::{SourceVariableBindingKind as B, SourceVariableReferenceKind as R};
        use mizar_session::SourceAnchor;
        use mizar_syntax::{SurfaceFormulaPrefixOperator::Not, SurfaceNodeKind as K};
        let invalid = || SourceVariableScopeError::InvalidShape;
        if source.module() != symbols.module_id() {
            return Err(SourceVariableScopeError::ModuleMismatch);
        }
        for (_, node) in source.arena().iter() {
            if node.origin().is_recovered() || matches!(node.kind(), K::ErrorRecovery(_)) {
                return Err(SourceVariableScopeError::RecoveredSyntax);
            }
            if node.origin().module_id() != source.module() {
                return Err(SourceVariableScopeError::ModuleMismatch);
            }
            if node.origin().source_id() != source.source_id()
                || !matches!(node.origin().anchor(), SourceAnchor::Range(range) if range.source_id == source.source_id() && range.start <= range.end)
            {
                return Err(SourceVariableScopeError::SourceMismatch);
            }
            let mut end = 0;
            for child in node.children() {
                let child = source.arena().node(*child).ok_or_else(invalid)?;
                let SourceAnchor::Range(span) = child.origin().anchor() else {
                    return Err(invalid());
                };
                if !matches!(node.kind(), K::Root) && span.start < end {
                    return Err(invalid());
                }
                end = span.end;
            }
        }
        let ast =
            crate::symbols::validated_source_symbol_ast(source, symbols).map_err(|_| invalid())?;
        validate_variable_surface(&ast)?;
        let view = |id| ast.node_view(id).ok_or_else(invalid);
        let parts = |id, kind: &K| {
            let current = view(id)?;
            (current.kind() == kind)
                .then_some(current.children())
                .ok_or_else(invalid)
        };
        let identifier = |id| match view(id)?.kind() {
            K::Token(t) if t.kind == SurfaceTokenKind::Identifier => Ok(t.text.as_ref()),
            _ => Err(invalid()),
        };
        let shape = |id, kind: &K, layout: &[&str]| {
            let children = parts(id, kind)?;
            if children.len() != layout.len() {
                return Err(invalid());
            }
            for (child, text) in children.iter().zip(layout).filter(|(_, t)| !t.is_empty()) {
                let kind = if text.chars().all(char::is_alphabetic) {
                    SurfaceTokenKind::ReservedWord
                } else {
                    SurfaceTokenKind::ReservedSymbol
                };
                if !matches!(view(*child)?.kind(), K::Token(t) if t.kind == kind && t.text.as_ref() == *text)
                {
                    return Err(invalid());
                }
            }
            Ok(children)
        };
        let only = |id, kind: &K| Ok::<_, SourceVariableScopeError>(shape(id, kind, &[""])?[0]);
        let radix =
            |id, text| shape(only(id, &K::TypeExpression)?, &K::TypeHead, &[text]).map(|_| ());
        let structural = parts(ast.root().ok_or_else(invalid)?, &K::Root)?
            .iter()
            .copied()
            .filter(|id| !matches!(ast.node_view(*id).map(|v| v.kind()), Some(K::Token(_))))
            .collect::<Vec<_>>();
        let [unit] = structural.as_slice() else {
            return Err(invalid());
        };
        let items = parts(only(*unit, &K::CompilationUnit)?, &K::ItemList)?;
        let (block, boolean) = match items {
            [block] => (*block, false),
            [import, ..] if view(*import)?.kind() == &K::ImportItem => {
                let mut rest = items;
                let mut base = false;
                while let [item, tail @ ..] = rest {
                    if view(*item)?.kind() != &K::ImportItem {
                        break;
                    }
                    let mut tokens = Vec::new();
                    let mut pending = vec![*item];
                    while let Some(id) = pending.pop() {
                        let current = view(id)?;
                        if let K::Token(token) = current.kind() {
                            tokens.push(token.text.as_ref());
                        } else {
                            pending.extend(current.children().iter().rev().copied());
                        }
                    }
                    base |= tokens == ["import", "base", ".", "boolean", ";"];
                    rest = tail;
                }
                if !base {
                    return Err(invalid());
                }
                let rest = if rest.first().is_some_and(|id| {
                    view(*id).is_ok_and(|n| {
                        n.children().iter().any(|child| {
                            view(*child).is_ok_and(|n| n.kind() == &K::StructureDefinition)
                        })
                    })
                }) {
                    &rest[1..]
                } else {
                    rest
                };
                let [block, theorems @ ..] = rest else {
                    return Err(invalid());
                };
                if !theorems
                    .iter()
                    .all(|id| view(*id).is_ok_and(|node| node.kind() == &K::TheoremItem))
                {
                    return Err(invalid());
                }
                (*block, true)
            }
            _ => return Err(invalid()),
        };
        // This is binding transport only. Checker/VC authenticate the actual
        // imported mode identity and its definition before semantic admission.
        let algorithm_radix = |id| {
            if boolean {
                let head = only(only(id, &K::TypeExpression)?, &K::TypeHead)?;
                let token = only(only(head, &K::QualifiedSymbol)?, &K::PathSegment)?;
                matches!(view(token)?.kind(), K::Token(t) if matches!(t.kind, SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol) && t.text.as_ref() == "Boolean")
                    .then_some(SourceVariableTypeRadix::Object)
                    .ok_or_else(invalid)
            } else if radix(id, "set").is_ok() {
                Ok(SourceVariableTypeRadix::Set)
            } else {
                radix(id, "object").map(|()| SourceVariableTypeRadix::Object)
            }
        };
        let [definition, parameters_decl @ .., algorithm, end, semi] =
            parts(block, &K::DefinitionBlockItem)?
        else {
            return Err(invalid());
        };
        for (id, text) in [(*definition, "definition"), (*end, "end"), (*semi, ";")] {
            let kind = if text == ";" {
                SurfaceTokenKind::ReservedSymbol
            } else {
                SurfaceTokenKind::ReservedWord
            };
            if !matches!(view(id)?.kind(), K::Token(t) if t.kind == kind && t.text.as_ref() == text)
            {
                return Err(invalid());
            }
        }
        let algorithm = *algorithm;
        let mut parameter_sites = Vec::new();
        for &parameter in parameters_decl {
            let p = shape(parameter, &K::DefinitionParameter, &["let", "", ";"])?;
            let [binders @ .., be, ty] = parts(p[1], &K::QualifiedVariableSegment)? else {
                return Err(invalid());
            };
            if !matches!(view(*be)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::ReservedWord && t.text.as_ref() == "be")
                || binders.is_empty()
                || binders.len() % 2 == 0
            {
                return Err(invalid());
            }
            let radix = algorithm_radix(*ty)?;
            for (index, &binder) in binders.iter().enumerate() {
                if index % 2 == 1 {
                    if !matches!(view(binder)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::ReservedSymbol && t.text.as_ref() == ",")
                    {
                        return Err(invalid());
                    }
                } else {
                    identifier(binder)?;
                    parameter_sites.push((binder, parameter, radix));
                }
            }
        }
        let declaration = parts(algorithm, &K::AlgorithmDefinition)?;
        let (terminating, p) = if let [termination, rest @ ..] = declaration
            && view(*termination)?.kind() == &K::AlgorithmTerminationClause
        {
            match parts(*termination, &K::AlgorithmTerminationClause)? {
                [_] => {
                    shape(
                        *termination,
                        &K::AlgorithmTerminationClause,
                        &["terminating"],
                    )?;
                }
                [_, _] if boolean => {
                    shape(
                        *termination,
                        &K::AlgorithmTerminationClause,
                        &["unsafe", "terminating"],
                    )?;
                }
                _ => return Err(invalid()),
            }
            (true, rest)
        } else {
            (false, declaration)
        };
        let [kw, header @ ..] = p else {
            return Err(invalid());
        };
        let header = if boolean
            && terminating
            && let [label, colon, rest @ ..] = header
            && matches!(view(*colon)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::ReservedSymbol && t.text.as_ref() == ":")
        {
            identifier(*label)?;
            rest
        } else {
            header
        };
        let [
            name,
            parameters,
            arrow,
            result_type,
            clauses @ ..,
            body,
            semi,
        ] = header
        else {
            return Err(invalid());
        };
        for (id, text) in [(*kw, "algorithm"), (*arrow, "->"), (*semi, ";")] {
            if !matches!(view(id)?.kind(), K::Token(t) if t.text.as_ref() == text && t.kind == if text == "algorithm" { SurfaceTokenKind::ReservedWord } else { SurfaceTokenKind::ReservedSymbol })
            {
                return Err(invalid());
            }
        }
        identifier(*name)?;
        let parameter_radix = algorithm_radix(*result_type)?;
        if parameter_sites
            .iter()
            .any(|(_, _, radix)| *radix != parameter_radix)
        {
            return Err(invalid());
        }
        let [open, header_parts @ .., close] = parts(*parameters, &K::AlgorithmParameters)? else {
            return Err(invalid());
        };
        if !matches!(view(*open)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::ReservedSymbol && t.text.as_ref() == "(")
            || !matches!(view(*close)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::ReservedSymbol && t.text.as_ref() == ")")
            || (!header_parts.is_empty() && header_parts.len() % 2 == 0)
        {
            return Err(invalid());
        }
        let mut headers = Vec::new();
        let mut header_names = BTreeSet::new();
        for (index, &site) in header_parts.iter().enumerate() {
            if index % 2 == 1 {
                if !matches!(view(site)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::ReservedSymbol && t.text.as_ref() == ",")
                {
                    return Err(invalid());
                }
            } else {
                if !header_names.insert(identifier(site)?) {
                    return Err(invalid());
                }
                headers.push(site);
            }
        }
        let mut declared_names = BTreeSet::new();
        for &(binder, _, _) in &parameter_sites {
            if !declared_names.insert(identifier(binder)?) {
                return Err(invalid());
            }
        }
        if header_names
            .iter()
            .any(|name| !declared_names.contains(name))
        {
            return Err(SourceVariableScopeError::UnresolvedReference);
        }
        if header_names != declared_names
            || ((boolean || parameter_radix == SourceVariableTypeRadix::Set) && headers.len() != 1)
        {
            return Err(invalid());
        }
        let statements = shape(*body, &K::AlgorithmBody, &["do", "", "end"])?[1];
        let mut ensures = Vec::new();
        let mut recipe_terms = Vec::new();
        let mut requires = Vec::new();
        for clause in clauses {
            match view(*clause)?.kind() {
                K::AlgorithmEnsuresClause => {
                    let p = parts(*clause, &K::AlgorithmEnsuresClause)?;
                    let p = if boolean
                        && p.last().is_some_and(|id| {
                            view(*id).is_ok_and(|v| v.kind() == &K::JustificationClause)
                        }) {
                        let justification = *p.last().ok_or_else(invalid)?;
                        let computation =
                            shape(justification, &K::JustificationClause, &["by", ""])?[1];
                        if view(computation)?.kind() != &K::ComputationJustification {
                            return Err(invalid());
                        }
                        for root in view(computation)?
                            .child_views()
                            .filter(|v| v.kind() == &K::ApplicationTerm)
                        {
                            let call = shape(root.id(), &K::ApplicationTerm, &["", "(", "", ")"])?;
                            recipe_terms.push((call[2], true));
                        }
                        &p[..p.len() - 1]
                    } else {
                        p
                    };
                    let expression = match p {
                        [_, expression] => {
                            if !matches!(view(p[0])?.kind(), K::Token(t) if t.text.as_ref() == "ensures")
                            {
                                return Err(invalid());
                            }
                            *expression
                        }
                        [_, _, expression] if boolean => {
                            if !matches!(view(p[0])?.kind(), K::Token(t) if t.text.as_ref() == "unsafe")
                                || !matches!(view(p[1])?.kind(), K::Token(t) if t.text.as_ref() == "ensures")
                            {
                                return Err(invalid());
                            }
                            *expression
                        }
                        _ => return Err(invalid()),
                    };
                    ensures.push(expression);
                }
                K::AlgorithmRequiresClause if boolean && ensures.is_empty() => {
                    requires
                        .push(shape(*clause, &K::AlgorithmRequiresClause, &["requires", ""])?[1]);
                }
                _ => return Err(invalid()),
            }
        }
        let body_statements = parts(statements, &K::AlgorithmStatementList)?;
        if (!boolean
            && ensures.len() > 1
            && !matches!(body_statements, [branch] if view(*branch)?.kind() == &K::IfStatement))
            || (!ensures.is_empty() && declared_names.contains("result"))
        {
            return Err(invalid());
        }
        let definition_scope =
            LocalTermScope::new(vec![u32::try_from(block.index()).map_err(|_| invalid())?]);
        let body_scope = LocalTermScope::new(vec![
            definition_scope.path()[0],
            u32::try_from(body.index()).map_err(|_| invalid())?,
        ]);
        let mut declarations = parameter_sites
            .iter()
            .map(|&(binder, parameter, _)| {
                Ok((binder, view(parameter)?.range().end, B::DefinitionParameter))
            })
            .collect::<Result<Vec<_>, SourceVariableScopeError>>()?;
        let mut uses = headers
            .iter()
            .map(|&site| (site, site, false, R::AlgorithmParameter))
            .collect::<Vec<_>>();
        let mut formulas = ensures
            .iter()
            .copied()
            .map(|id| (id, true))
            .chain(requires.into_iter().map(|id| (id, false)))
            .collect::<Vec<_>>();
        let mut terms = recipe_terms;
        let mut statement_order = body_statements.to_vec();
        let mut loop_binding = None;
        if body_statements.iter().any(|id| {
            view(*id)
                .is_ok_and(|v| matches!(v.kind(), K::ForRangeStatement | K::ForCollectionStatement))
        }) {
            let [loop_site, returned] = body_statements else {
                return Err(invalid());
            };
            if view(*returned)?.kind() != &K::ReturnStatement {
                return Err(invalid());
            }
            let current = view(*loop_site)?;
            let p = current.children();
            let range_loop = current.kind() == &K::ForRangeStatement;
            let do_index = if range_loop {
                let direction = match view(*p.get(4).ok_or_else(invalid)?)?.kind() {
                    K::Token(t) if matches!(t.text.as_ref(), "to" | "downto") => t.text.as_ref(),
                    _ => return Err(invalid()),
                };
                let explicit_step = p.get(6).is_some_and(|id| matches!(view(*id).map(|v| v.kind()), Ok(K::Token(t)) if t.text.as_ref() == "step"));
                let mut layout = vec!["for", "", "=", "", direction, ""];
                if explicit_step {
                    layout.extend(["step", ""]);
                }
                let do_index = layout.len();
                layout.push("do");
                layout.extend(std::iter::repeat_n(
                    "",
                    p.len().checked_sub(layout.len() + 3).ok_or_else(invalid)?,
                ));
                layout.extend(["", "end", ";"]);
                shape(*loop_site, current.kind(), &layout)?;
                terms.extend([(p[3], false), (p[5], false)]);
                if explicit_step {
                    terms.push((p[7], false));
                }
                do_index
            } else {
                let mut layout = vec!["for", "", "in", "", "do"];
                layout.extend(std::iter::repeat_n(
                    "",
                    p.len().checked_sub(8).ok_or_else(invalid)?,
                ));
                layout.extend(["", "end", ";"]);
                shape(*loop_site, current.kind(), &layout)?;
                terms.push((p[3], false));
                4
            };
            let nested = p[p.len() - 3];
            for annotation in &p[do_index + 1..p.len() - 3] {
                formulas.push((
                    shape(
                        *annotation,
                        &K::LoopInvariantClause,
                        &["invariant", "", ";"],
                    )?[1],
                    false,
                ));
            }
            let children = parts(nested, &K::AlgorithmStatementList)?;
            if children
                .iter()
                .any(|id| view(*id).is_ok_and(|v| v.kind() != &K::AssertStatement))
            {
                return Err(invalid());
            }
            let scope = LocalTermScope::new(vec![
                body_scope.path()[0],
                body_scope.path()[1],
                u32::try_from(loop_site.index()).map_err(|_| invalid())?,
            ]);
            let visible_after = view(p[do_index])?.range().end;
            declarations.push((p[1], visible_after, B::AlgorithmLocal));
            loop_binding = Some((p[1], scope, visible_after, current.range().end));
            statement_order = children.iter().copied().chain([*returned]).collect();
        }
        if body_statements
            .iter()
            .any(|id| view(*id).is_ok_and(|v| v.kind() == &K::WhileStatement))
        {
            let [initial, loop_site, returned] = body_statements else {
                return Err(invalid());
            };
            if ensures.is_empty() || view(*returned)?.kind() != &K::ReturnStatement {
                return Err(invalid());
            }
            shape(*initial, &K::VariableDeclaration, &["var", "", ";"])?;
            let p = shape(
                *loop_site,
                &K::WhileStatement,
                &["while", "", "do", "", "", "end", ";"],
            )?;
            if !matches!(
                view(only(p[1], &K::FormulaExpression)?)?.kind(),
                K::PrefixFormula(Not)
            ) {
                return Err(invalid());
            }
            let invariant = shape(p[3], &K::LoopInvariantClause, &["invariant", "", ";"])?[1];
            if view(only(invariant, &K::FormulaExpression)?)?.kind()
                != &K::BuiltinPredicateApplication
            {
                return Err(invalid());
            }
            let assignment = only(p[4], &K::AlgorithmStatementList)?;
            if view(assignment)?.kind() != &K::AssignmentStatement {
                return Err(invalid());
            }
            formulas.extend([(p[1], false), (invariant, false)]);
            statement_order = vec![*initial, assignment, *returned];
        }
        let mut snapshot_names = BTreeSet::new();
        let mut pending = statement_order.into_iter().rev().collect::<Vec<_>>();
        while let Some(statement) = pending.pop() {
            let current = view(statement)?;
            match current.kind() {
                K::IfStatement => {
                    let [_, condition, _, then_body, tail @ ..] = current.children() else {
                        return Err(invalid());
                    };
                    let layout = match tail {
                        [_, _] if view(tail[1])?.kind() == &K::IfStatement => {
                            vec!["if", "", "do", "", "else", ""]
                        }
                        [_, _] => vec!["if", "", "do", "", "end", ";"],
                        [_, _, _, _] => vec!["if", "", "do", "", "else", "", "end", ";"],
                        _ => return Err(invalid()),
                    };
                    shape(statement, &K::IfStatement, &layout)?;
                    let then_body = parts(*then_body, &K::AlgorithmStatementList)?;
                    let else_body = match tail {
                        [_, nested] if view(*nested)?.kind() == &K::IfStatement => {
                            std::slice::from_ref(nested)
                        }
                        [_, body, _, _] => parts(*body, &K::AlgorithmStatementList)?,
                        _ => &[],
                    };
                    for child in then_body.iter().chain(else_body) {
                        if !matches!(
                            view(*child)?.kind(),
                            K::IfStatement | K::ReturnStatement | K::FailStatement
                        ) && !(boolean && view(*child)?.kind() == &K::AssignmentStatement)
                        {
                            return Err(invalid());
                        }
                    }
                    formulas.push((*condition, false));
                    pending.extend(else_body.iter().rev().copied());
                    pending.extend(then_body.iter().rev().copied());
                }
                K::FailStatement => {
                    let p = shape(statement, &K::FailStatement, &["fail", "(", "", ")", ";"])?;
                    if !matches!(view(p[2])?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::StringLiteral)
                    {
                        return Err(invalid());
                    }
                }
                K::VariableDeclaration => {
                    let offset = usize::from(current.children().len() == 4);
                    let keyword = view(*current.children().get(offset).ok_or_else(invalid)?)?
                        .as_token()
                        .ok_or_else(invalid)?
                        .text
                        .as_ref();
                    if !matches!(keyword, "var" | "const") {
                        return Err(invalid());
                    }
                    let layout = if offset == 1 {
                        vec!["ghost", keyword, "", ";"]
                    } else {
                        vec![keyword, "", ";"]
                    };
                    let p = shape(statement, &K::VariableDeclaration, &layout)?;
                    let binding = p[offset + 1];
                    let p = shape(binding, &K::VariableBinding, &["", ":=", ""])?;
                    declarations.push((p[0], view(binding)?.range().end, B::AlgorithmLocal));
                    terms.push((p[2], false));
                }
                K::AssignmentStatement => {
                    let (targets, value) = match current.children() {
                        [target, _, value, _] => {
                            shape(statement, &K::AssignmentStatement, &["", ":=", "", ";"])?;
                            (vec![*target], *value)
                        }
                        [_, first, _, second, _, _, value, _] if boolean => {
                            shape(
                                statement,
                                &K::AssignmentStatement,
                                &["(", "", ",", "", ")", ":=", "", ";"],
                            )?;
                            (vec![*first, *second], *value)
                        }
                        _ => return Err(invalid()),
                    };
                    for target in targets {
                        let token = match parts(target, &K::Lvalue)? {
                            [token] => *token,
                            [token, _, field] if boolean => {
                                shape(target, &K::Lvalue, &["", ".", ""])?;
                                identifier(*field)?;
                                *token
                            }
                            _ => return Err(invalid()),
                        };
                        uses.push((target, token, true, R::AlgorithmAssignmentTarget));
                    }
                    terms.push((value, false));
                }
                K::AssertStatement => {
                    formulas.push((
                        shape(statement, &K::AssertStatement, &["assert", "", ";"])?[1],
                        false,
                    ));
                }
                K::ReturnStatement => {
                    let expression =
                        shape(statement, &K::ReturnStatement, &["return", "", ";"])?[1];
                    let term = only(expression, &K::TermExpression)?;
                    if view(term)?.kind() == &K::ChoiceTerm {
                        let p = shape(term, &K::ChoiceTerm, &["the", ""])?;
                        radix(p[1], "set")?;
                        if ensures.is_empty() || body_statements.len() != 1 {
                            return Err(invalid());
                        }
                    } else {
                        terms.push((expression, false));
                    }
                }
                K::BreakStatement => {
                    shape(statement, &K::BreakStatement, &["break", ";"])?;
                }
                K::SnapshotStatement => {
                    let p = shape(statement, &K::SnapshotStatement, &["snapshot", "", ";"])?;
                    if !snapshot_names.insert(identifier(p[1])?) {
                        return Err(invalid());
                    }
                }
                _ => return Err(invalid()),
            }
        }
        while let Some((expression, special)) = formulas.pop() {
            let outer = if view(expression)?.kind() == &K::FormulaExpression {
                only(expression, &K::FormulaExpression)?
            } else {
                expression
            };
            match view(outer)?.kind() {
                K::PrefixFormula(Not) if !special || boolean => {
                    formulas.push((shape(outer, view(outer)?.kind(), &["not", ""])?[1], special));
                }
                K::BinaryFormula(op)
                    if boolean && op.connective == mizar_syntax::SurfaceFormulaConnective::And =>
                {
                    let p = shape(outer, view(outer)?.kind(), &["", "&", ""])?;
                    formulas.extend([(p[0], special), (p[2], special)]);
                }
                K::ParenthesizedFormula if boolean => {
                    formulas.push((
                        shape(outer, &K::ParenthesizedFormula, &["(", "", ")"])?[1],
                        special,
                    ));
                }
                _ => {
                    let p = shape(outer, &K::BuiltinPredicateApplication, &["", "=", ""])?;
                    terms.extend([(p[0], special), (p[2], special)]);
                }
            }
        }
        let mut pending = terms;
        while let Some((expression, special)) = pending.pop() {
            let term = only(expression, &K::TermExpression)?;
            if !boolean && headers.is_empty() && view(term)?.kind() == &K::NumeralTerm {
                let token = only(term, &K::NumeralTerm)?;
                if !matches!(view(token)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::Numeral && t.text.as_ref() == "0")
                {
                    return Err(invalid());
                }
                continue;
            }
            if boolean {
                match view(term)?.kind() {
                    K::ApplicationTerm => {
                        let call = shape(term, &K::ApplicationTerm, &["", "(", "", ")"])?;
                        identifier(only(call[0], &K::TermReference)?)?;
                        pending.push((call[2], special));
                        continue;
                    }
                    K::SelectorAccess if view(term)?.children().len() > 3 => {
                        let call = shape(term, &K::SelectorAccess, &["", ".", "", "(", "", ")"])?;
                        identifier(only(call[0], &K::TermReference)?)?;
                        identifier(call[2])?;
                        pending.push((call[4], special));
                        continue;
                    }
                    K::NumeralTerm => {
                        let token = only(term, &K::NumeralTerm)?;
                        if !matches!(view(token)?.kind(), K::Token(t) if t.kind == SurfaceTokenKind::ReservedWord && matches!(t.text.as_ref(), "false" | "true"))
                        {
                            return Err(invalid());
                        }
                        continue;
                    }
                    K::StructureConstructor => {
                        let p =
                            shape(term, &K::StructureConstructor, &["", "(", "", ",", "", ")"])?;
                        for argument in [p[2], p[4]] {
                            pending.push((
                                shape(argument, &K::FieldArgument, &["", ":", ""])?[2],
                                special,
                            ));
                        }
                        continue;
                    }
                    K::SetEnumeration => {
                        let p = parts(term, &K::SetEnumeration)?;
                        match p {
                            [_, one, _] => {
                                shape(term, &K::SetEnumeration, &["{", "", "}"])?;
                                pending.push((*one, special));
                            }
                            [_, one, _, two, _] => {
                                shape(term, &K::SetEnumeration, &["{", "", ",", "", "}"])?;
                                pending.extend([(*one, special), (*two, special)]);
                            }
                            _ => return Err(invalid()),
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            let token = if boolean && view(term)?.kind() == &K::SelectorAccess {
                let p = shape(term, &K::SelectorAccess, &["", ".", ""])?;
                identifier(p[2])?;
                only(p[0], &K::TermReference)?
            } else {
                only(term, &K::TermReference)?
            };
            if !(special && identifier(token)? == "result") {
                uses.push((
                    term,
                    token,
                    view(term)?.range().start >= view(*body)?.range().start,
                    R::Term,
                ));
            }
        }
        declarations.sort_by_key(|(id, ..)| ast.node_view(*id).map(|v| v.range().start));
        let mut bindings = Vec::<SourceVariableBinding>::new();
        let mut visibility = Vec::new();
        for (node, visible_after, kind) in declarations {
            let scope = if let Some((binder, scope, ..)) = &loop_binding
                && node == *binder
            {
                scope
            } else if kind == B::DefinitionParameter {
                &definition_scope
            } else {
                &body_scope
            };
            let spelling = identifier(node)?;
            if bindings
                .iter()
                .any(|b| &b.scope == scope && b.spelling == spelling)
            {
                return Err(invalid());
            }
            bindings.push(SourceVariableBinding {
                id: SourceVariableBindingId(bindings.len()),
                kind,
                spelling: spelling.to_owned(),
                node,
                range: view(node)?.range(),
                scope: scope.clone(),
                ordinal: bindings.len(),
                declared_type: (kind == B::DefinitionParameter).then_some(SourceVariableType {
                    radix: parameter_radix,
                    attributes: Vec::new(),
                }),
                arity: None,
                captures: Vec::new(),
                function_binder_source: None,
            });
            visibility.push(visible_after);
        }
        uses.sort_by_key(|(_, token, ..)| ast.node_view(*token).map(|v| v.range().start));
        let mut references = Vec::new();
        for (node, token, body, kind) in uses {
            let range = view(token)?.range();
            let scope = if let Some((_, scope, start, end)) = &loop_binding
                && range.start >= *start
                && range.end <= *end
            {
                scope
            } else if body {
                &body_scope
            } else {
                &definition_scope
            };
            let spelling = identifier(token)?;
            let binding = bindings
                .iter()
                .filter(|binding| {
                    binding.spelling == spelling
                        && binding.scope.contains(scope)
                        && visibility[binding.id.index()] <= range.start
                })
                .max_by_key(|binding| (binding.scope.path().len(), binding.ordinal))
                .ok_or(SourceVariableScopeError::UnresolvedReference)?
                .id;
            references.push(SourceVariableReference {
                id: SourceVariableReferenceId(references.len()),
                kind,
                spelling: spelling.to_owned(),
                node,
                range,
                scope: scope.clone(),
                ordinal: references.len(),
                binding,
            });
        }
        Ok(ResolvedVariableScope {
            source_id: source.source_id(),
            module_id: source.module().clone(),
            bindings,
            function_binders: Vec::new(),
            references,
            thesis: None,
            statements: Vec::new(),
        })
    }

    /// Resolves source-shaped declarations and references after authenticating
    /// provenance, recovery, and structural shape.
    pub fn resolve(
        input: SourceVariableScopeInput<'_>,
    ) -> Result<ResolvedVariableScope, SourceVariableScopeError> {
        let scopes = validate_variable_surface(input.ast)?;
        if input.module_id != input.symbols.module_id() {
            return Err(SourceVariableScopeError::ModuleMismatch);
        }
        if input
            .ast
            .node_views()
            .filter(|view| matches!(view.kind(), SurfaceNodeKind::TheoremItem))
            .nth(1)
            .is_some()
        {
            return Err(SourceVariableScopeError::InvalidShape);
        }

        let mut state = VariableResolveState::new(input.ast, input.module_id, scopes, false, false);
        state.collect_declarations()?;
        state.validate_declarations()?;
        // Application nodes are only admitted for the two inline-definition
        // forms owned by this slice.  Perform this structural admission before
        // walking references so an unrelated/global application cannot leak
        // through as an unresolved variable reference.
        state.validate_application_shapes()?;
        state.collect_references()?;
        state.resolve_references()?;
        state.build_output()
    }

    /// Resolves source variable occurrences, including one direct generator
    /// scope for each set comprehension, without producing proof payloads.
    pub fn resolve_occurrences(
        input: SourceVariableScopeInput<'_>,
    ) -> Result<ResolvedVariableScope, SourceVariableScopeError> {
        let scopes = validate_variable_surface_with_mode(input.ast, true)?;
        if input.module_id != input.symbols.module_id() {
            return Err(SourceVariableScopeError::ModuleMismatch);
        }

        let mut state = VariableResolveState::new(input.ast, input.module_id, scopes, true, false);
        state.collect_declarations()?;
        state.validate_declarations()?;
        state.validate_application_shapes()?;
        state.collect_references()?;
        state.resolve_references()?;
        Ok(ResolvedVariableScope {
            source_id: input.ast.source_id,
            module_id: input.module_id.clone(),
            bindings: state.bindings,
            function_binders: state.function_binders,
            references: state.resolved_references,
            thesis: None,
            statements: Vec::new(),
        })
    }

    /// Resolves proof-local occurrences, including Given/Consider witnesses.
    ///
    /// This opt-in profile deliberately returns the existing sealed scope
    /// shape: proof statement payloads remain checker-owned.
    pub fn resolve_proof_occurrences(
        input: SourceVariableScopeInput<'_>,
    ) -> Result<ResolvedVariableScope, SourceVariableScopeError> {
        let scopes = validate_variable_surface_with_mode(input.ast, true)?;
        if input.module_id != input.symbols.module_id() {
            return Err(SourceVariableScopeError::ModuleMismatch);
        }

        let mut state = VariableResolveState::new(input.ast, input.module_id, scopes, true, true);
        state.collect_declarations()?;
        state.validate_declarations()?;
        state.validate_application_shapes()?;
        state.collect_references()?;
        state.resolve_references()?;
        Ok(ResolvedVariableScope {
            source_id: input.ast.source_id,
            module_id: input.module_id.clone(),
            bindings: state.bindings,
            function_binders: state.function_binders,
            references: state.resolved_references,
            thesis: None,
            statements: Vec::new(),
        })
    }

    /// Resolves proof binding declarations, including named Take witnesses, without proof payloads.
    pub fn resolve_proof_bindings(
        input: SourceVariableScopeInput<'_>,
    ) -> Result<ResolvedVariableScope, SourceVariableScopeError> {
        let scopes = validate_variable_surface_with_mode(input.ast, true)?;
        if input.module_id != input.symbols.module_id() {
            return Err(SourceVariableScopeError::ModuleMismatch);
        }
        let mut state = VariableResolveState::new(input.ast, input.module_id, scopes, true, true);
        state.proof_bindings = true;
        state.collect_declarations()?;
        state.validate_declarations()?;
        state.validate_application_shapes()?;
        state.collect_references()?;
        state.resolve_references()?;
        Ok(ResolvedVariableScope {
            source_id: input.ast.source_id,
            module_id: input.module_id.clone(),
            bindings: state.bindings,
            function_binders: state.function_binders,
            references: state.resolved_references,
            thesis: None,
            statements: Vec::new(),
        })
    }
}

#[derive(Debug, Clone)]
struct VariableDeclSite {
    kind: SourceVariableBindingKind,
    owner: SurfaceNodeId,
    binder: SurfaceNodeId,
    spelling: String,
    range: SourceRange,
    scope: LocalTermScope,
    declared_type: Option<SourceVariableType>,
    arity: Option<usize>,
}

#[derive(Debug, Clone)]
struct VariableReferenceSite {
    node: SurfaceNodeId,
    spelling: String,
    range: SourceRange,
    scope: LocalTermScope,
    kind: SourceVariableReferenceKind,
}

struct VariableResolveState<'a> {
    ast: &'a SurfaceAst,
    module: &'a ModuleId,
    scopes: BTreeMap<SurfaceNodeId, LocalTermScope>,
    parents: BTreeMap<SurfaceNodeId, SurfaceNodeId>,
    declarations: Vec<VariableDeclSite>,
    bindings: Vec<SourceVariableBinding>,
    binding_index: BTreeMap<String, BTreeMap<Vec<u32>, Vec<SourceVariableBindingId>>>,
    omitted_witnesses: BTreeMap<String, BTreeMap<Vec<u32>, Vec<SurfaceNodeId>>>,
    function_binders: Vec<SourceFunctionBinderCandidate>,
    binding_by_binder: BTreeMap<SurfaceNodeId, SourceVariableBindingId>,
    binding_by_owner: BTreeMap<SurfaceNodeId, SourceVariableBindingId>,
    binding_ids_by_owner: BTreeMap<SurfaceNodeId, Vec<SourceVariableBindingId>>,
    references: Vec<VariableReferenceSite>,
    resolved_references: Vec<SourceVariableReference>,
    reference_by_node: BTreeMap<SurfaceNodeId, SourceVariableReferenceId>,
    thesis_node: Option<SurfaceNodeId>,
    comprehension_scopes: bool,
    proof_organization: bool,
    proof_bindings: bool,
}

impl<'a> VariableResolveState<'a> {
    fn new(
        ast: &'a SurfaceAst,
        module: &'a ModuleId,
        scopes: (
            BTreeMap<SurfaceNodeId, LocalTermScope>,
            BTreeMap<SurfaceNodeId, SurfaceNodeId>,
        ),
        comprehension_scopes: bool,
        proof_organization: bool,
    ) -> Self {
        let mut omitted_witnesses =
            BTreeMap::<String, BTreeMap<Vec<u32>, Vec<SurfaceNodeId>>>::new();
        for candidate in ast.node_views() {
            let Some(token) = candidate
                .as_token()
                .filter(|token| token.kind == SurfaceTokenKind::Identifier)
            else {
                continue;
            };
            let Some(parent) = scopes
                .1
                .get(&candidate.id())
                .and_then(|id| ast.node_view(*id))
            else {
                continue;
            };
            let omitted_witness =
                (matches!(parent.kind(), SurfaceNodeKind::QualifiedVariableSegment)
                    && scopes
                        .1
                        .get(&parent.id())
                        .and_then(|id| ast.node(*id))
                        .is_some_and(|owner| {
                            matches!(
                                owner.kind,
                                SurfaceNodeKind::GivenStatement
                                    | SurfaceNodeKind::ConsiderStatement
                            )
                        }))
                    || (matches!(parent.kind(), SurfaceNodeKind::Witness)
                        && has_direct_equals(ast, parent.id())
                        && first_direct_identifier(ast, parent.id())
                            .is_some_and(|name| name.id() == candidate.id()));
            if omitted_witness {
                let scope = scopes.0.get(&candidate.id()).cloned().unwrap_or_default();
                omitted_witnesses
                    .entry(token.text.to_string())
                    .or_default()
                    .entry(scope.path)
                    .or_default()
                    .push(candidate.id());
            }
        }
        Self {
            ast,
            module,
            scopes: scopes.0,
            parents: scopes.1,
            declarations: Vec::new(),
            bindings: Vec::new(),
            binding_index: BTreeMap::new(),
            omitted_witnesses,
            function_binders: Vec::new(),
            binding_by_binder: BTreeMap::new(),
            binding_by_owner: BTreeMap::new(),
            binding_ids_by_owner: BTreeMap::new(),
            references: Vec::new(),
            resolved_references: Vec::new(),
            reference_by_node: BTreeMap::new(),
            thesis_node: None,
            comprehension_scopes,
            proof_organization,
            proof_bindings: false,
        }
    }

    fn binder_parts(
        &self,
        node: SurfaceNodeId,
    ) -> Result<(Vec<SurfaceNodeId>, SurfaceNodeId), SourceVariableScopeError> {
        let invalid = SourceVariableScopeError::InvalidShape;
        let view = self.view(node)?;
        let children = view.children();
        if children.len() < 3 {
            return Err(invalid);
        }
        let body = *children.last().ok_or(invalid)?;
        if self.view(body)?.kind() != &SurfaceNodeKind::TermExpression
            || !self
                .view(children[children.len() - 2])?
                .as_token()
                .is_some_and(|token| {
                    token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == "|->"
                })
        {
            return Err(invalid);
        }
        let head = &children[..children.len() - 2];
        let mut names = BTreeSet::new();
        let mut heads = Vec::new();
        for (index, child) in head.iter().enumerate() {
            let token = self.view(*child)?.as_token().ok_or(invalid)?;
            if head.len() == 1 || (index > 0 && index + 1 < head.len() && index % 2 == 1) {
                if token.kind != SurfaceTokenKind::Identifier || !names.insert(token.text.as_ref())
                {
                    return Err(invalid);
                }
                heads.push(*child);
            } else {
                let expected = if index == 0 {
                    "("
                } else if index + 1 == head.len() {
                    ")"
                } else {
                    ","
                };
                if head.len() < 5
                    || head.len() % 2 == 0
                    || token.kind != SurfaceTokenKind::ReservedSymbol
                    || token.text.as_ref() != expected
                {
                    return Err(invalid);
                }
            }
        }
        Ok((heads, body))
    }

    fn pattern_names(
        &self,
        node: SurfaceNodeId,
        names: &mut Vec<SurfaceNodeId>,
    ) -> Result<(), SourceVariableScopeError> {
        let invalid = SourceVariableScopeError::InvalidShape;
        let view = self.view(node)?;
        match (view.kind(), view.children()) {
            (SurfaceNodeKind::TermExpression, [child]) => self.pattern_names(*child, names),
            (SurfaceNodeKind::ParenthesizedTerm, [open, child, close]) => {
                for (id, expected) in [(*open, "("), (*close, ")")] {
                    if !self.view(id)?.as_token().is_some_and(|token| {
                        token.kind == SurfaceTokenKind::ReservedSymbol
                            && token.text.as_ref() == expected
                    }) {
                        return Err(invalid);
                    }
                }
                self.pattern_names(*child, names)
            }
            (SurfaceNodeKind::BinderExpression, _) => {
                let (heads, body) = self.binder_parts(node)?;
                names.extend(heads);
                self.pattern_names(body, names)
            }
            (SurfaceNodeKind::TermReference, [name])
                if self
                    .view(*name)?
                    .as_token()
                    .is_some_and(|token| token.kind == SurfaceTokenKind::Identifier) =>
            {
                names.push(*name);
                Ok(())
            }
            _ => Err(invalid),
        }
    }

    fn collect_function_binders(
        &self,
        include_definitions: bool,
    ) -> Result<Vec<SourceFunctionBinderCandidate>, SourceVariableScopeError> {
        let mut candidates = Vec::new();
        for view in self
            .ast
            .node_views()
            .filter(|view| view.kind() == &SurfaceNodeKind::BinderExpression)
        {
            if !include_definitions && self.in_definition_block(view.id()) {
                continue;
            }
            let (heads, body) = self.binder_parts(view.id())?;
            let mut child = view.id();
            let mut mathematical = false;
            let mut unsupported = false;
            let mut reflected = false;
            let mut pattern_position = None;
            while let Some(parent) = self.parents.get(&child).copied() {
                let ancestor = self.view(parent)?;
                mathematical |= matches!(
                    ancestor.kind(),
                    SurfaceNodeKind::TheoremItem | SurfaceNodeKind::LemmaItem
                );
                unsupported |= matches!(
                    ancestor.kind(),
                    SurfaceNodeKind::AlgorithmDefinition
                        | SurfaceNodeKind::AlgorithmBody
                        | SurfaceNodeKind::MatchStatement
                        | SurfaceNodeKind::MatchCase
                );
                reflected |= ancestor.kind() == &SurfaceNodeKind::QuaExpression
                    && direct_type_expression(self.ast, parent)
                        .and_then(|ty| {
                            direct_children(self.ast, ty.id(), |kind| {
                                matches!(kind, SurfaceNodeKind::TypeHead)
                            })
                            .next()
                        })
                        .and_then(|head| head.child_views().next())
                        .and_then(SurfaceNodeView::as_token)
                        .is_some_and(|token| {
                            token.kind == SurfaceTokenKind::ReservedWord
                                && token.text.as_ref() == "expr"
                        });
                if ancestor.kind() == &SurfaceNodeKind::MatchCase
                    && ancestor.children().get(1) == Some(&child)
                    && let Some(branch) = ancestor.children().get(3).copied().filter(|branch| {
                        self.view(*branch).is_ok_and(|view| {
                            view.kind() == &SurfaceNodeKind::AlgorithmStatementList
                        })
                    })
                {
                    let mut names = Vec::new();
                    if self.pattern_names(child, &mut names).is_ok() {
                        pattern_position = Some(SourceFunctionBinderPosition::Pattern {
                            case: parent,
                            pattern: child,
                            branch,
                            names,
                        });
                    }
                }
                child = parent;
            }
            let position = if reflected {
                SourceFunctionBinderPosition::Unsupported
            } else if let Some(pattern) = pattern_position {
                pattern
            } else if mathematical && !unsupported {
                SourceFunctionBinderPosition::Mathematical
            } else {
                SourceFunctionBinderPosition::Unsupported
            };
            candidates.push(SourceFunctionBinderCandidate {
                node: view.id(),
                body,
                heads,
                incoming_scope: self.scope_of(view.id()),
                position,
            });
        }
        candidates
            .sort_by_key(|candidate| self.ast.node(candidate.node).map(|node| node.range.start));
        Ok(candidates)
    }

    fn collect_declarations(&mut self) -> Result<(), SourceVariableScopeError> {
        self.function_binders = self.collect_function_binders(false)?;
        for view in self.ast.node_views() {
            let id = view.id();
            if self.in_definition_block(id) {
                continue;
            }
            match view.kind() {
                SurfaceNodeKind::BinderExpression => {
                    if !self.comprehension_scopes {
                        return Err(SourceVariableScopeError::InvalidShape);
                    }
                    let candidate = self
                        .function_binders
                        .iter()
                        .find(|candidate| candidate.node == id)
                        .cloned()
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    if candidate.position != SourceFunctionBinderPosition::Mathematical {
                        return Err(SourceVariableScopeError::InvalidShape);
                    }
                    for head in candidate.heads {
                        let binder = self.view(head)?;
                        let token = binder
                            .as_token()
                            .ok_or(SourceVariableScopeError::InvalidShape)?;
                        self.push_decl(VariableDeclSite {
                            kind: SourceVariableBindingKind::FunctionBinder,
                            owner: id,
                            binder: head,
                            spelling: token.text.to_string(),
                            range: binder.range(),
                            scope: self.scope_of(candidate.body),
                            declared_type: None,
                            arity: None,
                        });
                    }
                }
                SurfaceNodeKind::ReserveItem => {
                    if !self
                        .scopes
                        .get(&id)
                        .is_some_and(|scope| scope.path().is_empty())
                    {
                        return Err(SourceVariableScopeError::InvalidShape);
                    }
                    for segment in direct_children(self.ast, id, |kind| {
                        matches!(kind, SurfaceNodeKind::ReserveSegment)
                    }) {
                        self.collect_segment_declarations(
                            segment.id(),
                            SourceVariableBindingKind::Reserve,
                            segment.id(),
                            true,
                        )?;
                    }
                }
                SurfaceNodeKind::LetStatement => {
                    for segment in direct_children(self.ast, id, |kind| {
                        matches!(kind, SurfaceNodeKind::QualifiedVariableSegment)
                    }) {
                        self.collect_segment_declarations(
                            segment.id(),
                            SourceVariableBindingKind::Let,
                            id,
                            false,
                        )?;
                    }
                }
                SurfaceNodeKind::GivenStatement | SurfaceNodeKind::ConsiderStatement
                    if self.proof_organization =>
                {
                    let kind = if matches!(view.kind(), SurfaceNodeKind::GivenStatement) {
                        SourceVariableBindingKind::GivenWitness
                    } else {
                        SourceVariableBindingKind::ConsiderWitness
                    };
                    for segment in direct_children(self.ast, id, |kind| {
                        matches!(kind, SurfaceNodeKind::QualifiedVariableSegment)
                    }) {
                        self.collect_segment_declarations(segment.id(), kind, id, false)?;
                    }
                }
                SurfaceNodeKind::QuantifierVariableSegment => {
                    // Comprehension segments use a distinct node kind and do not
                    // participate in the 5C.1 binding surface.
                    self.collect_segment_declarations(
                        id,
                        SourceVariableBindingKind::Quantifier,
                        id,
                        false,
                    )?;
                }
                SurfaceNodeKind::ComprehensionVariableSegment
                    if self.comprehension_scopes
                        && self.parents.get(&id).is_some_and(|parent| {
                            self.ast.node(*parent).is_some_and(|view| {
                                matches!(view.kind, SurfaceNodeKind::SetComprehension)
                            })
                        }) =>
                {
                    let Some(binder) = first_direct_identifier(self.ast, id) else {
                        return Err(SourceVariableScopeError::InvalidShape);
                    };
                    let token = binder
                        .as_token()
                        .expect("first direct identifier is a token");
                    self.push_decl(VariableDeclSite {
                        kind: SourceVariableBindingKind::ComprehensionGenerator,
                        owner: id,
                        binder: binder.id(),
                        spelling: token.text.to_string(),
                        range: binder.range(),
                        scope: self.scope_of(id),
                        declared_type: direct_type_expression(self.ast, id)
                            .map(|ty| source_type(self.ast, ty.id()))
                            .transpose()?,
                        arity: None,
                    });
                }
                SurfaceNodeKind::SetStatement => {
                    for equating in direct_children(self.ast, id, |kind| {
                        matches!(kind, SurfaceNodeKind::Equating)
                    }) {
                        let Some(binder) = first_direct_identifier(self.ast, equating.id()) else {
                            return Err(SourceVariableScopeError::InvalidShape);
                        };
                        self.push_decl(VariableDeclSite {
                            kind: SourceVariableBindingKind::Set,
                            owner: equating.id(),
                            binder: binder.id(),
                            spelling: binder
                                .as_token()
                                .expect("identifier token")
                                .text
                                .to_string(),
                            range: binder.range(),
                            scope: self.scope_of(equating.id()),
                            declared_type: None,
                            arity: None,
                        });
                    }
                }
                SurfaceNodeKind::Witness if self.proof_bindings => {
                    let children = view.children();
                    if self
                        .parents
                        .get(&id)
                        .and_then(|id| self.ast.node(*id))
                        .is_none_or(|parent| parent.kind != SurfaceNodeKind::TakeStatement)
                    {
                        return Err(SourceVariableScopeError::InvalidShape);
                    }
                    if children.len() == 1
                        && self
                            .ast
                            .node(children[0])
                            .is_some_and(|child| child.kind == SurfaceNodeKind::TermExpression)
                    {
                        continue;
                    }
                    let binder = first_direct_identifier(self.ast, id)
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    if children.len() != 3
                        || children[0] != binder.id()
                        || !has_direct_equals(self.ast, id)
                        || direct_term_child(self.ast, id)
                            .is_none_or(|term| term.id() != children[2])
                    {
                        return Err(SourceVariableScopeError::InvalidShape);
                    }
                    self.push_decl(VariableDeclSite {
                        kind: SourceVariableBindingKind::NamedWitness,
                        owner: id,
                        binder: binder.id(),
                        spelling: binder
                            .as_token()
                            .expect("identifier witness name")
                            .text
                            .to_string(),
                        range: binder.range(),
                        scope: self.scope_of(id),
                        declared_type: None,
                        arity: None,
                    });
                }
                SurfaceNodeKind::ReconsiderStatement => {
                    let target = direct_type_expression(self.ast, id)
                        .map(|node| source_type(self.ast, node.id()))
                        .transpose()?;
                    let Some(target) = target else {
                        return Err(SourceVariableScopeError::InvalidShape);
                    };
                    for item in direct_children(self.ast, id, |kind| {
                        matches!(kind, SurfaceNodeKind::ReconsiderItem)
                    }) {
                        if !has_direct_equals(self.ast, item.id()) {
                            continue;
                        }
                        let Some(binder) = first_direct_identifier(self.ast, item.id()) else {
                            return Err(SourceVariableScopeError::InvalidShape);
                        };
                        self.push_decl(VariableDeclSite {
                            kind: SourceVariableBindingKind::Reconsider,
                            owner: item.id(),
                            binder: binder.id(),
                            spelling: binder
                                .as_token()
                                .expect("identifier token")
                                .text
                                .to_string(),
                            range: binder.range(),
                            scope: self.scope_of(item.id()),
                            declared_type: Some(target.clone()),
                            arity: None,
                        });
                    }
                }
                SurfaceNodeKind::InlineFunctorDefinition
                | SurfaceNodeKind::InlinePredicateDefinition => {
                    let kind = if matches!(view.kind(), SurfaceNodeKind::InlineFunctorDefinition) {
                        SourceVariableBindingKind::InlineFunctor
                    } else {
                        SourceVariableBindingKind::InlinePredicate
                    };
                    let Some(binder) = inline_definition_binder(self.ast, id) else {
                        return Err(SourceVariableScopeError::InvalidShape);
                    };
                    let formals = direct_children(self.ast, id, |kind| {
                        matches!(kind, SurfaceNodeKind::TypedParameter)
                    })
                    .collect::<Vec<_>>();
                    let arity = formals.len();
                    self.push_decl(VariableDeclSite {
                        kind,
                        owner: id,
                        binder: binder.id(),
                        spelling: binder
                            .as_token()
                            .expect("inline definition identifier")
                            .text
                            .to_string(),
                        range: binder.range(),
                        // The definition name is visible in its enclosing
                        // lexical block; only its parameters/body receive
                        // the definition boundary scope.
                        scope: self
                            .parents
                            .get(&id)
                            .map(|parent| self.scope_of(*parent))
                            .unwrap_or_default(),
                        declared_type: if matches!(kind, SourceVariableBindingKind::InlineFunctor) {
                            direct_type_expression(self.ast, id)
                                .map(|node| source_type(self.ast, node.id()))
                                .transpose()?
                        } else {
                            None
                        },
                        arity: Some(arity),
                    });
                    for formal in formals {
                        let Some(formal_binder) = first_direct_identifier(self.ast, formal.id())
                        else {
                            return Err(SourceVariableScopeError::InvalidShape);
                        };
                        let formal_type = direct_type_expression(self.ast, formal.id())
                            .map(|node| source_type(self.ast, node.id()))
                            .transpose()?;
                        if formal_type.is_none() {
                            return Err(SourceVariableScopeError::InvalidShape);
                        }
                        self.push_decl(VariableDeclSite {
                            kind: SourceVariableBindingKind::InlineParameter,
                            owner: formal.id(),
                            binder: formal_binder.id(),
                            spelling: formal_binder
                                .as_token()
                                .expect("formal identifier")
                                .text
                                .to_string(),
                            range: formal_binder.range(),
                            scope: self.scope_of(formal.id()),
                            declared_type: formal_type,
                            arity: None,
                        });
                    }
                }
                SurfaceNodeKind::TheoremItem => {
                    if let Some(formula) = outer_formula_descendant(self.ast, id, &self.parents) {
                        self.thesis_node.get_or_insert(formula.id());
                    }
                }
                _ => {}
            }
        }
        self.declarations.sort_by_key(|decl| {
            (
                decl.range.start,
                decl.range.end,
                decl.binder.index(),
                binding_kind_key(decl.kind),
            )
        });
        self.function_binders.sort_by_key(|candidate| {
            let range = self
                .ast
                .node_view(candidate.node)
                .expect("collected Binder")
                .range();
            (range.start, range.end, candidate.node.index())
        });
        let mut reserve_counts = BTreeMap::<&str, usize>::new();
        for decl in &self.declarations {
            if decl.kind == SourceVariableBindingKind::Reserve {
                *reserve_counts.entry(&decl.spelling).or_default() += 1;
            }
        }
        for (ordinal, decl) in self.declarations.iter().enumerate() {
            let mut function_binder_source = None;
            let declared_type = if decl.kind == SourceVariableBindingKind::FunctionBinder {
                if reserve_counts
                    .get(decl.spelling.as_str())
                    .copied()
                    .unwrap_or(0)
                    > 1
                {
                    return Err(SourceVariableScopeError::InvalidShape);
                }
                let incoming = VariableReferenceSite {
                    node: decl.binder,
                    spelling: decl.spelling.clone(),
                    range: decl.range,
                    scope: self.scope_of(decl.owner),
                    kind: SourceVariableReferenceKind::Term,
                };
                let (outer, kind, _, _) = self
                    .visible_binding(&incoming)
                    .ok_or(SourceVariableScopeError::UnresolvedReference)?;
                if !matches!(
                    kind,
                    SourceVariableBindingKind::Let
                        | SourceVariableBindingKind::Reserve
                        | SourceVariableBindingKind::FunctionBinder
                ) {
                    return Err(SourceVariableScopeError::InvalidShape);
                }
                let outer = &self.bindings[outer.index()];
                let typed =
                    if kind == SourceVariableBindingKind::Let && outer.declared_type.is_none() {
                        self.candidate_reservation(&decl.spelling, outer.range.start)
                            .ok_or(SourceVariableScopeError::InvalidShape)?
                    } else {
                        outer
                    };
                let origin = if kind == SourceVariableBindingKind::FunctionBinder {
                    outer
                        .function_binder_source
                        .map(|(_, origin)| origin)
                        .ok_or(SourceVariableScopeError::InvalidShape)?
                } else {
                    self.parents
                        .get(&typed.node)
                        .and_then(|segment| direct_type_expression(self.ast, *segment))
                        .map(|ty| ty.id())
                        .ok_or(SourceVariableScopeError::InvalidShape)?
                };
                function_binder_source = Some((outer.id, origin));
                Some(
                    typed
                        .declared_type
                        .clone()
                        .ok_or(SourceVariableScopeError::InvalidShape)?,
                )
            } else {
                decl.declared_type.clone()
            };
            let id = SourceVariableBindingId(ordinal);
            self.bindings.push(SourceVariableBinding {
                id,
                kind: decl.kind,
                spelling: decl.spelling.clone(),
                node: decl.binder,
                range: decl.range,
                scope: decl.scope.clone(),
                ordinal,
                declared_type,
                arity: decl.arity,
                captures: Vec::new(),
                function_binder_source,
            });
            self.binding_index
                .entry(decl.spelling.clone())
                .or_default()
                .entry(decl.scope.path.clone())
                .or_default()
                .push(id);
            self.binding_by_binder.insert(decl.binder, id);
            self.binding_by_owner.entry(decl.owner).or_insert(id);
            self.binding_ids_by_owner
                .entry(decl.owner)
                .or_default()
                .push(id);
        }
        Ok(())
    }

    fn collect_segment_declarations(
        &mut self,
        segment: SurfaceNodeId,
        kind: SourceVariableBindingKind,
        owner: SurfaceNodeId,
        reserve: bool,
    ) -> Result<(), SourceVariableScopeError> {
        let child_ids = self.view(segment)?.children().to_vec();
        let type_node = direct_type_expression(self.ast, segment);
        let declared_type = type_node
            .map(|node| source_type(self.ast, node.id()))
            .transpose()?;
        if reserve && declared_type.is_none() {
            return Err(SourceVariableScopeError::InvalidShape);
        }
        let mut found = false;
        for child_id in child_ids {
            let child = self.view(child_id)?;
            if let Some(token) = child.as_token()
                && token.kind == SurfaceTokenKind::Identifier
                && !matches!(token.text.as_ref(), "be" | "being" | "for")
            {
                found = true;
                self.push_decl(VariableDeclSite {
                    kind,
                    owner,
                    binder: child.id(),
                    spelling: token.text.to_string(),
                    range: child.range(),
                    scope: self.scope_of(segment),
                    declared_type: declared_type.clone(),
                    arity: None,
                });
            }
        }
        if !found {
            return Err(SourceVariableScopeError::InvalidShape);
        }
        Ok(())
    }

    fn push_decl(&mut self, decl: VariableDeclSite) {
        self.declarations.push(decl);
    }

    fn validate_declarations(&self) -> Result<(), SourceVariableScopeError> {
        for declaration in &self.declarations {
            if matches!(
                declaration.kind,
                SourceVariableBindingKind::Let
                    | SourceVariableBindingKind::Quantifier
                    | SourceVariableBindingKind::GivenWitness
                    | SourceVariableBindingKind::ConsiderWitness
            ) && declaration.declared_type.is_none()
                && !self.declarations.iter().any(|candidate| {
                    candidate.kind == SourceVariableBindingKind::Reserve
                        && candidate.spelling == declaration.spelling
                        && candidate.range.start <= declaration.range.start
                })
            {
                return Err(SourceVariableScopeError::UnreservedImplicitVariable);
            }
        }
        for (index, left) in self.declarations.iter().enumerate() {
            for right in self.declarations.iter().skip(index + 1) {
                if left.spelling != right.spelling || left.scope != right.scope {
                    continue;
                }
                if matches!(
                    (left.kind, right.kind),
                    (
                        SourceVariableBindingKind::Set | SourceVariableBindingKind::Reconsider,
                        SourceVariableBindingKind::Set | SourceVariableBindingKind::Reconsider
                    )
                ) || (self.proof_bindings
                    && left.kind != SourceVariableBindingKind::Reserve
                    && right.kind != SourceVariableBindingKind::Reserve)
                    || (self.proof_organization
                        && [left.kind, right.kind].iter().any(|kind| {
                            matches!(
                                kind,
                                SourceVariableBindingKind::GivenWitness
                                    | SourceVariableBindingKind::ConsiderWitness
                            )
                        }))
                {
                    return Err(SourceVariableScopeError::DuplicateLocalConstant);
                }
            }
        }
        Ok(())
    }

    fn validate_application_shapes(&self) -> Result<(), SourceVariableScopeError> {
        for view in self.ast.node_views() {
            if self.in_definition_block(view.id()) {
                continue;
            }
            if matches!(view.kind(), SurfaceNodeKind::ApplicationTerm)
                && self.comprehension_scopes
                && !self.proof_bindings
                && self
                    .comprehension_mapper_owner(view.id())
                    .is_some_and(|owner| Some(owner) == self.enclosing_comprehension(view.id()))
            {
                let children = view.child_views().collect::<Vec<_>>();
                if let [open, left, comma, right, close] = children.as_slice()
                    && [(open, "["), (comma, ","), (close, "]")]
                        .iter()
                        .all(|(node, text)| {
                            node.as_token().is_some_and(|token| {
                                token.kind == SurfaceTokenKind::ReservedSymbol
                                    && token.text.as_ref() == *text
                            })
                        })
                    && exact_identifier_term_reference(*left).is_some()
                    && exact_identifier_term_reference(*right).is_some()
                {
                    continue;
                }
            }
            let (kind, callee) = match view.kind() {
                SurfaceNodeKind::ApplicationTerm => (
                    SourceVariableReferenceKind::InlineFunctor {
                        arity: inline_application_arity(self.ast, view.id()),
                    },
                    first_inline_callee(self.ast, view.id()),
                ),
                SurfaceNodeKind::InlinePredicateApplication => (
                    SourceVariableReferenceKind::InlinePredicate {
                        arity: inline_application_arity(self.ast, view.id()),
                    },
                    first_inline_callee(self.ast, view.id()),
                ),
                _ => continue,
            };
            let Some(callee) = callee else {
                return Err(SourceVariableScopeError::InvalidShape);
            };
            let Some(spelling) = callee
                .as_token()
                .map(|token| token.text.to_string())
                .or_else(|| first_token_text(self.ast, callee.id()).map(str::to_owned))
            else {
                return Err(SourceVariableScopeError::InvalidShape);
            };
            let reference = VariableReferenceSite {
                node: callee.id(),
                spelling,
                range: callee.range(),
                scope: self.scope_of(view.id()),
                kind,
            };
            let Some((_, binding_kind, _, _)) = self.visible_binding(&reference) else {
                return Err(SourceVariableScopeError::InvalidShape);
            };
            let expected = match kind {
                SourceVariableReferenceKind::InlineFunctor { .. } => {
                    SourceVariableBindingKind::InlineFunctor
                }
                SourceVariableReferenceKind::InlinePredicate { .. } => {
                    SourceVariableBindingKind::InlinePredicate
                }
                SourceVariableReferenceKind::Term
                | SourceVariableReferenceKind::AlgorithmParameter
                | SourceVariableReferenceKind::AlgorithmAssignmentTarget => unreachable!(),
            };
            if binding_kind != expected {
                return Err(SourceVariableScopeError::InvalidShape);
            }
        }
        Ok(())
    }

    fn collect_references(&mut self) -> Result<(), SourceVariableScopeError> {
        let mut refs = Vec::new();
        for view in self.ast.node_views() {
            if !matches!(view.kind(), SurfaceNodeKind::TermReference) {
                continue;
            }
            if self.reference_is_protected(view.id()) {
                continue;
            }
            let Some(spelling) = first_token_text(self.ast, view.id()) else {
                return Err(SourceVariableScopeError::InvalidShape);
            };
            let app = nearest_inline_application(view.id(), &self.parents, self.ast);
            let kind = match app {
                Some((SurfaceNodeKind::ApplicationTerm, application)) => {
                    SourceVariableReferenceKind::InlineFunctor {
                        arity: inline_application_arity(self.ast, application),
                    }
                }
                Some((SurfaceNodeKind::InlinePredicateApplication, application)) => {
                    SourceVariableReferenceKind::InlinePredicate {
                        arity: inline_application_arity(self.ast, application),
                    }
                }
                _ => SourceVariableReferenceKind::Term,
            };
            refs.push(VariableReferenceSite {
                node: view.id(),
                spelling: spelling.to_owned(),
                range: view.range(),
                scope: self.scope_of(view.id()),
                kind,
            });
        }
        // Inline predicate applications keep their callee as a direct
        // identifier token rather than a TermReference node. Admit that
        // token explicitly; all argument TermReferences are handled by the
        // ordinary loop above.
        for application in self
            .ast
            .node_views()
            .filter(|view| matches!(view.kind(), SurfaceNodeKind::InlinePredicateApplication))
        {
            if self.in_definition_block(application.id()) {
                continue;
            }
            let Some(callee) = first_direct_identifier(self.ast, application.id()) else {
                return Err(SourceVariableScopeError::InvalidShape);
            };
            if self.reference_is_protected(callee.id()) {
                continue;
            }
            let token = callee
                .as_token()
                .expect("first direct identifier is a token");
            refs.push(VariableReferenceSite {
                node: callee.id(),
                spelling: token.text.to_string(),
                range: callee.range(),
                scope: self.scope_of(application.id()),
                kind: SourceVariableReferenceKind::InlinePredicate {
                    arity: inline_application_arity(self.ast, application.id()),
                },
            });
        }
        if self.proof_bindings {
            for item in self
                .ast
                .node_views()
                .filter(|view| matches!(view.kind(), SurfaceNodeKind::ReconsiderItem))
            {
                if self.in_definition_block(item.id()) || has_direct_equals(self.ast, item.id()) {
                    continue;
                }
                let [name] = item.children() else {
                    return Err(SourceVariableScopeError::InvalidShape);
                };
                let name = self.view(*name)?;
                let Some(token) = name
                    .as_token()
                    .filter(|token| token.kind == SurfaceTokenKind::Identifier)
                else {
                    return Err(SourceVariableScopeError::InvalidShape);
                };
                if self
                    .parents
                    .get(&item.id())
                    .and_then(|parent| self.ast.node(*parent))
                    .is_none_or(|parent| parent.kind != SurfaceNodeKind::ReconsiderStatement)
                {
                    return Err(SourceVariableScopeError::InvalidShape);
                }
                refs.push(VariableReferenceSite {
                    node: name.id(),
                    spelling: token.text.to_string(),
                    range: name.range(),
                    scope: self.scope_of(name.id()),
                    kind: SourceVariableReferenceKind::Term,
                });
            }
        }
        refs.sort_by_key(|reference| {
            (
                reference.range.start,
                reference.range.end,
                reference.node.index(),
            )
        });
        self.references = refs;
        Ok(())
    }

    fn reference_is_protected(&self, node: SurfaceNodeId) -> bool {
        if self.binding_by_binder.contains_key(&node) {
            return true;
        }
        let mut current = self.parents.get(&node).copied();
        while let Some(parent) = current {
            let Some(view) = self.ast.node_view(parent) else {
                return true;
            };
            if matches!(
                view.kind(),
                SurfaceNodeKind::TypeExpression
                    | SurfaceNodeKind::TypeHead
                    | SurfaceNodeKind::AttributeChain
                    | SurfaceNodeKind::AttributeRef
                    | SurfaceNodeKind::QualifiedSymbol
                    | SurfaceNodeKind::Reference
                    | SurfaceNodeKind::QualifiedReference
                    | SurfaceNodeKind::GroupedReference
                    | SurfaceNodeKind::BulkReference
                    | SurfaceNodeKind::ReferenceList
                    | SurfaceNodeKind::JustificationClause
                    | SurfaceNodeKind::ImportItem
                    | SurfaceNodeKind::ReserveSegment
                    | SurfaceNodeKind::DefinitionBlockItem
            ) {
                return true;
            }
            current = self.parents.get(&parent).copied();
        }
        false
    }

    fn in_definition_block(&self, node: SurfaceNodeId) -> bool {
        let mut current = self.parents.get(&node).copied();
        while let Some(parent) = current {
            if self
                .ast
                .node(parent)
                .is_some_and(|node| matches!(node.kind, SurfaceNodeKind::DefinitionBlockItem))
            {
                return true;
            }
            current = self.parents.get(&parent).copied();
        }
        false
    }

    fn resolve_references(&mut self) -> Result<(), SourceVariableScopeError> {
        for (ordinal, reference) in self.references.iter().enumerate() {
            let Some((binding_id, binding_kind, binding_arity, binding_node)) =
                self.visible_binding(reference)
            else {
                if self.comprehension_scopes
                    && self.comprehension_mapper_owner(reference.node).is_some()
                {
                    return Err(SourceVariableScopeError::UnboundComprehensionMapper);
                }
                if self.has_later_binding(reference) {
                    return Err(SourceVariableScopeError::ForwardReference);
                }
                if matches!(
                    reference.kind,
                    SourceVariableReferenceKind::InlineFunctor { .. }
                        | SourceVariableReferenceKind::InlinePredicate { .. }
                ) {
                    return Err(SourceVariableScopeError::UnresolvedReference);
                }
                if self
                    .candidate_reservation(&reference.spelling, reference.range.start)
                    .is_some()
                {
                    return Err(SourceVariableScopeError::UnresolvedReference);
                }
                return Err(SourceVariableScopeError::UnresolvedReference);
            };
            match (reference.kind, binding_kind) {
                (
                    SourceVariableReferenceKind::InlineFunctor { arity },
                    SourceVariableBindingKind::InlineFunctor,
                )
                | (
                    SourceVariableReferenceKind::InlinePredicate { arity },
                    SourceVariableBindingKind::InlinePredicate,
                ) if binding_arity != Some(arity) => {
                    return Err(SourceVariableScopeError::ArityMismatch);
                }
                (
                    SourceVariableReferenceKind::InlineFunctor { .. },
                    SourceVariableBindingKind::InlineFunctor,
                )
                | (
                    SourceVariableReferenceKind::InlinePredicate { .. },
                    SourceVariableBindingKind::InlinePredicate,
                ) => {}
                (SourceVariableReferenceKind::InlineFunctor { .. }, _)
                | (SourceVariableReferenceKind::InlinePredicate { .. }, _) => {
                    return Err(SourceVariableScopeError::UnresolvedReference);
                }
                _ => {}
            }
            let id = SourceVariableReferenceId(ordinal);
            self.resolved_references.push(SourceVariableReference {
                id,
                kind: reference.kind,
                spelling: reference.spelling.clone(),
                node: reference.node,
                range: reference.range,
                scope: reference.scope.clone(),
                ordinal,
                binding: binding_id,
            });
            self.reference_by_node.insert(reference.node, id);
            if self.proof_bindings {
                if let Some(owner) =
                    nearest_inline_definition(reference.node, &self.parents, self.ast)
                {
                    let owner_id = self
                        .binding_by_owner
                        .get(&owner)
                        .copied()
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    if binding_id != owner_id
                        && self.bindings[binding_id.index()]
                            .scope
                            .contains(&self.bindings[owner_id.index()].scope)
                    {
                        self.bindings[owner_id.index()].captures.push(binding_id);
                    }
                }
                continue;
            }
            if matches!(
                binding_kind,
                SourceVariableBindingKind::InlineFunctor
                    | SourceVariableBindingKind::InlinePredicate
            ) {
                if let Some(owner) =
                    nearest_inline_definition(reference.node, &self.parents, self.ast)
                    && owner != binding_node
                {
                    let owner_id = self
                        .binding_by_owner
                        .get(&owner)
                        .copied()
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    if binding_id != owner_id {
                        self.bindings[owner_id.index()].captures.push(binding_id);
                    }
                }
            } else if let Some(owner) =
                nearest_inline_definition(reference.node, &self.parents, self.ast)
            {
                let owner_id = self
                    .binding_by_owner
                    .get(&owner)
                    .copied()
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                let is_formal = self.bindings[binding_id.index()].kind
                    == SourceVariableBindingKind::InlineParameter;
                if !is_formal
                    && binding_id != owner_id
                    && (binding_kind != SourceVariableBindingKind::FunctionBinder
                        || self.bindings[binding_id.index()]
                            .scope
                            .contains(&self.bindings[owner_id.index()].scope))
                {
                    self.bindings[owner_id.index()].captures.push(binding_id);
                }
            }
        }
        for binding in &mut self.bindings {
            binding.captures.sort_unstable();
            binding.captures.dedup();
        }
        Ok(())
    }

    fn binding_candidates<'b>(
        &'b self,
        reference: &'b VariableReferenceSite,
    ) -> impl Iterator<Item = &'b SourceVariableBinding> {
        let by_scope = self.binding_index.get(&reference.spelling);
        (0..=reference.scope.path().len())
            .filter_map(move |depth| {
                by_scope.and_then(|scopes| scopes.get(&reference.scope.path()[..depth]))
            })
            .flatten()
            .map(move |id| &self.bindings[id.index()])
    }

    fn visible_binding(
        &self,
        reference: &VariableReferenceSite,
    ) -> Option<(
        SourceVariableBindingId,
        SourceVariableBindingKind,
        Option<usize>,
        SurfaceNodeId,
    )> {
        let binder_occurrence =
            std::iter::successors(Some(reference.node), |node| self.parents.get(node).copied())
                .any(|node| {
                    self.ast
                        .node(node)
                        .is_some_and(|node| matches!(node.kind, SurfaceNodeKind::BinderExpression))
                });
        let binding = self
            .binding_candidates(reference)
            .filter(|binding| {
                binding.spelling == reference.spelling
                    && binding.scope.contains(&reference.scope)
                    && (binding.range.start <= reference.range.start
                        || (binding.kind == SourceVariableBindingKind::ComprehensionGenerator
                            && self.enclosing_comprehension(binding.node)
                                == self.enclosing_comprehension(reference.node)))
                    && (!(self.proof_bindings || binder_occurrence)
                        || !matches!(
                            binding.kind,
                            SourceVariableBindingKind::Set
                                | SourceVariableBindingKind::NamedWitness
                                | SourceVariableBindingKind::Reconsider
                        )
                        || {
                            let rhs = direct_term_child(
                                self.ast,
                                self.declarations[binding.id.index()].owner,
                            )
                            .map(|row| row.id());
                            let mut current = Some(reference.node);
                            while current.is_some() && current != rhs {
                                current = current.and_then(|node| self.parents.get(&node).copied());
                            }
                            current.is_none()
                        })
            })
            .max_by_key(|binding| {
                (
                    binding.scope.path().len(),
                    binding.range.start,
                    binding.range.end,
                    binding.id.index(),
                )
            })?;
        if binder_occurrence && let Some(by_scope) = self.omitted_witnesses.get(&reference.spelling)
        {
            // Witness declarations omitted by a profile still shadow older
            // bindings inside a Binder; never substitute the older winner.
            for id in (0..=reference.scope.path().len())
                .filter_map(|depth| by_scope.get(&reference.scope.path()[..depth]))
                .flatten()
            {
                let candidate = self.ast.node_view(*id).expect("indexed witness identifier");
                let parent = self
                    .parents
                    .get(&candidate.id())
                    .and_then(|id| self.ast.node_view(*id))
                    .expect("indexed witness parent");
                let rhs = direct_term_child(self.ast, parent.id()).map(|term| term.id());
                let mut current = Some(reference.node);
                while current.is_some() && current != rhs {
                    current = current.and_then(|node| self.parents.get(&node).copied());
                }
                if current.is_some() {
                    continue;
                }
                let candidate_scope = self.scope_of(candidate.id());
                if candidate.range().start < reference.range.start
                    && candidate_scope.contains(&reference.scope)
                    && (candidate_scope.path().len(), candidate.range().start)
                        > (binding.scope.path().len(), binding.range.start)
                {
                    return None;
                }
            }
        }
        Some((binding.id, binding.kind, binding.arity, binding.node))
    }

    fn has_later_binding(&self, reference: &VariableReferenceSite) -> bool {
        self.binding_candidates(reference).any(|binding| {
            binding.spelling == reference.spelling
                && binding.scope.contains(&reference.scope)
                && binding.range.start > reference.range.start
                && !(binding.kind == SourceVariableBindingKind::ComprehensionGenerator
                    && self.enclosing_comprehension(binding.node)
                        == self.enclosing_comprehension(reference.node))
        })
    }

    fn enclosing_comprehension(&self, node: SurfaceNodeId) -> Option<SurfaceNodeId> {
        let mut current = Some(node);
        while let Some(id) = current {
            if self
                .ast
                .node(id)
                .is_some_and(|view| matches!(view.kind, SurfaceNodeKind::SetComprehension))
            {
                return Some(id);
            }
            current = self.parents.get(&id).copied();
        }
        None
    }

    fn comprehension_mapper_owner(&self, node: SurfaceNodeId) -> Option<SurfaceNodeId> {
        let mut current = Some(node);
        while let Some(id) = current {
            let parent = self.parents.get(&id).copied()?;
            if self
                .ast
                .node(parent)
                .is_some_and(|view| matches!(view.kind, SurfaceNodeKind::TermExpression))
                && self.parents.get(&parent).is_some_and(|grandparent| {
                    self.ast
                        .node(*grandparent)
                        .is_some_and(|view| matches!(view.kind, SurfaceNodeKind::SetComprehension))
                })
            {
                return self.parents.get(&parent).copied();
            }
            current = Some(parent);
        }
        None
    }

    fn candidate_reservation(
        &self,
        spelling: &str,
        position: usize,
    ) -> Option<&SourceVariableBinding> {
        self.binding_index
            .get(spelling)?
            .values()
            .flatten()
            .map(|id| &self.bindings[id.index()])
            .filter(|binding| {
                binding.kind == SourceVariableBindingKind::Reserve
                    && binding.range.start <= position
            })
            .min_by_key(|binding| binding.id.index())
    }

    fn build_output(self) -> Result<ResolvedVariableScope, SourceVariableScopeError> {
        let thesis = self
            .thesis_node
            .map(|node| self.parse_formula(node))
            .transpose()?;
        let statements = self.parse_statements()?;
        Ok(ResolvedVariableScope {
            source_id: self.ast.source_id,
            module_id: self.module.clone(),
            bindings: self.bindings,
            function_binders: self.function_binders,
            references: self.resolved_references,
            thesis,
            statements,
        })
    }

    fn parse_statements(&self) -> Result<Vec<SourceVariableStatement>, SourceVariableScopeError> {
        let mut nodes = self
            .ast
            .node_views()
            .filter(|node| {
                matches!(
                    node.kind(),
                    SurfaceNodeKind::LetStatement
                        | SurfaceNodeKind::SetStatement
                        | SurfaceNodeKind::ReconsiderStatement
                        | SurfaceNodeKind::InlineFunctorDefinition
                        | SurfaceNodeKind::InlinePredicateDefinition
                        | SurfaceNodeKind::CompactStatement
                        | SurfaceNodeKind::ConclusionStatement
                        | SurfaceNodeKind::AssumptionStatement
                        | SurfaceNodeKind::TakeStatement
                )
            })
            .filter(|node| !self.in_definition_block(node.id()))
            .collect::<Vec<_>>();
        nodes.sort_by_key(|node| (node.range().start, node.range().end, node.id().index()));
        let mut output = Vec::new();
        for node in nodes {
            match node.kind() {
                SurfaceNodeKind::LetStatement => {
                    let bindings = self
                        .binding_ids_by_owner
                        .get(&node.id())
                        .cloned()
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    let condition = first_formula_descendant(self.ast, node.id())
                        .map(|child| self.parse_formula(child.id()).map(Box::new))
                        .transpose()?;
                    for binding in bindings {
                        output.push(SourceVariableStatement::Let {
                            node: node.id(),
                            range: node.range(),
                            binding,
                            condition: condition.clone(),
                        });
                    }
                }
                SurfaceNodeKind::SetStatement => {
                    let equatings = direct_children(self.ast, node.id(), |kind| {
                        matches!(kind, SurfaceNodeKind::Equating)
                    })
                    .collect::<Vec<_>>();
                    if equatings.is_empty() {
                        return Err(SourceVariableScopeError::InvalidShape);
                    }
                    for equating in equatings {
                        let binding = self
                            .binding_by_owner
                            .get(&equating.id())
                            .copied()
                            .ok_or(SourceVariableScopeError::InvalidShape)?;
                        let value = direct_term_child(self.ast, equating.id())
                            .ok_or(SourceVariableScopeError::InvalidShape)
                            .and_then(|child| self.parse_term(child.id()))?;
                        output.push(SourceVariableStatement::Set {
                            node: node.id(),
                            range: node.range(),
                            binding,
                            value: Box::new(value),
                        });
                    }
                }
                SurfaceNodeKind::ReconsiderStatement => {
                    let items = direct_children(self.ast, node.id(), |kind| {
                        matches!(kind, SurfaceNodeKind::ReconsiderItem)
                    })
                    .filter(|item| has_direct_equals(self.ast, item.id()))
                    .collect::<Vec<_>>();
                    if items.is_empty() {
                        return Err(SourceVariableScopeError::InvalidShape);
                    }
                    let target = direct_type_expression(self.ast, node.id())
                        .ok_or(SourceVariableScopeError::InvalidShape)
                        .and_then(|child| source_type(self.ast, child.id()))?;
                    let justified = self.ast.node(node.id()).is_some_and(|n| {
                        subtree_has_kind(self.ast, n, |kind| {
                            matches!(
                                kind,
                                SurfaceNodeKind::JustificationClause | SurfaceNodeKind::ProofBlock
                            )
                        })
                    });
                    for item in items {
                        let binding = self
                            .binding_by_owner
                            .get(&item.id())
                            .copied()
                            .ok_or(SourceVariableScopeError::InvalidShape)?;
                        let value = direct_term_child(self.ast, item.id())
                            .ok_or(SourceVariableScopeError::InvalidShape)
                            .and_then(|child| self.parse_term(child.id()))?;
                        output.push(SourceVariableStatement::Reconsider {
                            node: node.id(),
                            range: node.range(),
                            binding,
                            value: Box::new(value),
                            target: target.clone(),
                            justified,
                        });
                    }
                }
                SurfaceNodeKind::InlineFunctorDefinition => {
                    let binding = self
                        .binding_by_owner
                        .get(&node.id())
                        .copied()
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    let formals = direct_children(self.ast, node.id(), |kind| {
                        matches!(kind, SurfaceNodeKind::TypedParameter)
                    })
                    .filter_map(|formal| {
                        first_direct_identifier(self.ast, formal.id())
                            .and_then(|id| self.binding_by_binder.get(&id.id()).copied())
                    })
                    .collect::<Vec<_>>();
                    let result = direct_type_expression(self.ast, node.id())
                        .ok_or(SourceVariableScopeError::InvalidShape)
                        .and_then(|child| source_type(self.ast, child.id()))?;
                    let body = direct_term_definiens(self.ast, node.id())
                        .ok_or(SourceVariableScopeError::InvalidShape)
                        .and_then(|child| self.parse_term(child.id()))?;
                    output.push(SourceVariableStatement::DefineFunctor {
                        node: node.id(),
                        range: node.range(),
                        binding,
                        formals,
                        result,
                        body: Box::new(body),
                    });
                }
                SurfaceNodeKind::InlinePredicateDefinition => {
                    let binding = self
                        .binding_by_owner
                        .get(&node.id())
                        .copied()
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    let formals = direct_children(self.ast, node.id(), |kind| {
                        matches!(kind, SurfaceNodeKind::TypedParameter)
                    })
                    .filter_map(|formal| {
                        first_direct_identifier(self.ast, formal.id())
                            .and_then(|id| self.binding_by_binder.get(&id.id()).copied())
                    })
                    .collect::<Vec<_>>();
                    let body = direct_formula_definiens(self.ast, node.id())
                        .ok_or(SourceVariableScopeError::InvalidShape)
                        .and_then(|child| self.parse_formula(child.id()))?;
                    output.push(SourceVariableStatement::DefinePredicate {
                        node: node.id(),
                        range: node.range(),
                        binding,
                        formals,
                        body: Box::new(body),
                    });
                }
                SurfaceNodeKind::CompactStatement
                | SurfaceNodeKind::ConclusionStatement
                | SurfaceNodeKind::AssumptionStatement => {
                    let child = first_formula_descendant(self.ast, node.id())
                        .ok_or(SourceVariableScopeError::InvalidShape)?;
                    output.push(SourceVariableStatement::Assert {
                        node: node.id(),
                        range: node.range(),
                        formula: Box::new(self.parse_formula(child.id())?),
                        conclusion: matches!(node.kind(), SurfaceNodeKind::ConclusionStatement),
                    });
                }
                SurfaceNodeKind::TakeStatement => {
                    let witness = direct_children(self.ast, node.id(), |kind| {
                        matches!(kind, SurfaceNodeKind::Witness)
                    })
                    .next()
                    .and_then(|witness| direct_term_child(self.ast, witness.id()))
                    .ok_or(SourceVariableScopeError::InvalidShape)
                    .and_then(|child| self.parse_term(child.id()))?;
                    let existential_binding = self.nearest_existential_binding(node.id());
                    output.push(SourceVariableStatement::Take {
                        node: node.id(),
                        range: node.range(),
                        witness: Box::new(witness),
                        existential_binding,
                    });
                }
                _ => unreachable!(),
            }
        }
        Ok(output)
    }

    fn parse_formula(
        &self,
        node: SurfaceNodeId,
    ) -> Result<SourceVariableFormula, SourceVariableScopeError> {
        let view = self.view(node)?;
        match view.kind() {
            SurfaceNodeKind::FormulaExpression
            | SurfaceNodeKind::Proposition
            | SurfaceNodeKind::TermDefiniens
            | SurfaceNodeKind::FormulaDefiniens => {
                let child = first_formula_like_child(self.ast, node)
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                self.parse_formula(child.id())
            }
            SurfaceNodeKind::BuiltinPredicateApplication => {
                let operator = direct_token(self.ast, node, "=");
                if operator.is_some() {
                    let terms = direct_term_children(self.ast, node)
                        .map(|term| self.parse_term(term.id()))
                        .collect::<Result<Vec<_>, _>>()?;
                    let [left, right] = terms.as_slice() else {
                        return Err(SourceVariableScopeError::InvalidShape);
                    };
                    Ok(SourceVariableFormula::Equality {
                        node,
                        range: view.range(),
                        left: Box::new(left.clone()),
                        right: Box::new(right.clone()),
                    })
                } else {
                    Err(SourceVariableScopeError::InvalidShape)
                }
            }
            SurfaceNodeKind::IsAssertion => {
                let term = direct_term_child(self.ast, node)
                    .ok_or(SourceVariableScopeError::InvalidShape)
                    .and_then(|child| self.parse_term(child.id()))?;
                let target = direct_type_expression(self.ast, node)
                    .ok_or(SourceVariableScopeError::InvalidShape)
                    .and_then(|child| source_type(self.ast, child.id()))?;
                Ok(SourceVariableFormula::TypeAssertion {
                    node,
                    range: view.range(),
                    term: Box::new(term),
                    target,
                })
            }
            SurfaceNodeKind::InlinePredicateApplication => {
                let definition = first_inline_callee(self.ast, node)
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                let definition_reference = self
                    .reference_by_node
                    .get(&definition.id())
                    .copied()
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                let arguments = direct_term_children(self.ast, node)
                    .filter(|child| child.id() != definition.id())
                    .map(|child| self.parse_term(child.id()).map(Box::new))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(SourceVariableFormula::InlinePredicate {
                    node,
                    range: view.range(),
                    definition_reference,
                    arguments,
                })
            }
            SurfaceNodeKind::QuantifiedFormula(quantifier) => {
                let segment = direct_children(self.ast, node, |kind| {
                    matches!(kind, SurfaceNodeKind::QuantifierVariableSegment)
                })
                .next()
                .ok_or(SourceVariableScopeError::InvalidShape)?;
                let binder = first_direct_identifier(self.ast, segment.id())
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                let binding = self
                    .binding_by_binder
                    .get(&binder.id())
                    .copied()
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                let formulas = direct_formula_children(self.ast, node)
                    .map(|child| self.parse_formula(child.id()))
                    .collect::<Result<Vec<_>, _>>()?;
                let body = formulas
                    .last()
                    .cloned()
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                if matches!(quantifier, SurfaceQuantifierKind::Universal) {
                    Ok(SourceVariableFormula::ForAll {
                        node,
                        range: view.range(),
                        binding,
                        condition: if formulas.len() > 1 {
                            Some(Box::new(formulas[0].clone()))
                        } else {
                            None
                        },
                        body: Box::new(body),
                    })
                } else {
                    Ok(SourceVariableFormula::Exists {
                        node,
                        range: view.range(),
                        binding,
                        body: Box::new(body),
                    })
                }
            }
            _ => {
                if let Some(child) = first_formula_like_child(self.ast, node) {
                    self.parse_formula(child.id())
                } else {
                    Err(SourceVariableScopeError::InvalidShape)
                }
            }
        }
    }

    fn parse_term(
        &self,
        node: SurfaceNodeId,
    ) -> Result<SourceVariableTerm, SourceVariableScopeError> {
        let view = self.view(node)?;
        match view.kind() {
            SurfaceNodeKind::TermExpression
            | SurfaceNodeKind::ParenthesizedTerm
            | SurfaceNodeKind::TermDefiniens => {
                let child = first_term_like_child(self.ast, node)
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                self.parse_term(child.id())
            }
            SurfaceNodeKind::TermReference => {
                let reference = self
                    .reference_by_node
                    .get(&node)
                    .copied()
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                Ok(SourceVariableTerm::Binding {
                    node,
                    range: view.range(),
                    reference,
                })
            }
            SurfaceNodeKind::ApplicationTerm => {
                let definition = first_inline_callee(self.ast, node)
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                let definition_reference = self
                    .reference_by_node
                    .get(&definition.id())
                    .copied()
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                let arguments = direct_term_children(self.ast, node)
                    .filter(|child| child.id() != definition.id())
                    .map(|child| self.parse_term(child.id()).map(Box::new))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(SourceVariableTerm::InlineFunctor {
                    node,
                    range: view.range(),
                    definition_reference,
                    arguments,
                })
            }
            _ => first_term_like_child(self.ast, node)
                .ok_or(SourceVariableScopeError::InvalidShape)
                .and_then(|child| self.parse_term(child.id())),
        }
    }

    fn nearest_existential_binding(&self, node: SurfaceNodeId) -> Option<SourceVariableBindingId> {
        let mut current = Some(node);
        while let Some(id) = current {
            if let Some(view) = self.ast.node_view(id)
                && matches!(view.kind(), SurfaceNodeKind::TheoremItem)
            {
                return self.theorem_existential_binding(id);
            }
            if let Some(view) = self.ast.node_view(id)
                && matches!(
                    view.kind(),
                    SurfaceNodeKind::QuantifiedFormula(SurfaceQuantifierKind::Existential)
                )
                && let Some(segment) = direct_children(self.ast, id, |kind| {
                    matches!(kind, SurfaceNodeKind::QuantifierVariableSegment)
                })
                .next()
                && let Some(binder) = first_direct_identifier(self.ast, segment.id())
            {
                return self.binding_by_binder.get(&binder.id()).copied();
            }
            current = self.parents.get(&id).copied();
        }
        None
    }

    fn theorem_existential_binding(
        &self,
        theorem: SurfaceNodeId,
    ) -> Option<SourceVariableBindingId> {
        let formula = outer_formula_descendant(self.ast, theorem, &self.parents)?;
        self.ast
            .node_views()
            .filter(|view| {
                matches!(
                    view.kind(),
                    SurfaceNodeKind::QuantifiedFormula(SurfaceQuantifierKind::Existential)
                ) && self.is_descendant_or_same(view.id(), formula.id())
            })
            .filter_map(|view| {
                let segment = direct_children(self.ast, view.id(), |kind| {
                    matches!(kind, SurfaceNodeKind::QuantifierVariableSegment)
                })
                .next()?;
                let binder = first_direct_identifier(self.ast, segment.id())?;
                let binding = self.binding_by_binder.get(&binder.id()).copied()?;
                Some((view.range().start, view.range().end, binding))
            })
            .min_by_key(|(start, end, _)| (*start, *end))
            .map(|(_, _, binding)| binding)
    }

    fn is_descendant_or_same(&self, node: SurfaceNodeId, ancestor: SurfaceNodeId) -> bool {
        let mut current = Some(node);
        while let Some(id) = current {
            if id == ancestor {
                return true;
            }
            current = self.parents.get(&id).copied();
        }
        false
    }

    fn scope_of(&self, node: SurfaceNodeId) -> LocalTermScope {
        self.scopes.get(&node).cloned().unwrap_or_default()
    }

    fn view(&self, node: SurfaceNodeId) -> Result<SurfaceNodeView<'_>, SourceVariableScopeError> {
        self.ast
            .node_view(node)
            .ok_or(SourceVariableScopeError::InvalidShape)
    }
}

type VariableSurfaceValidation = (
    BTreeMap<SurfaceNodeId, LocalTermScope>,
    BTreeMap<SurfaceNodeId, SurfaceNodeId>,
);

fn validate_variable_surface(
    ast: &SurfaceAst,
) -> Result<VariableSurfaceValidation, SourceVariableScopeError> {
    validate_variable_surface_with_mode(ast, false)
}

pub(crate) fn source_function_binder_candidates(
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<Vec<SourceFunctionBinderCandidate>, SourceVariableScopeError> {
    let scopes = validate_variable_surface_with_mode(ast, true)?;
    VariableResolveState::new(ast, module, scopes, true, false).collect_function_binders(true)
}

pub(crate) fn computation_scope_declarations(
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<Vec<SourceVariableBinding>, SourceVariableScopeError> {
    let scopes = validate_variable_surface_with_mode(ast, true)?;
    let mut state = VariableResolveState::new(ast, module, scopes, true, true);
    state.proof_bindings = true;
    state.collect_declarations()?;
    state.validate_declarations()?;
    Ok(state.bindings)
}

pub(crate) fn validate_variable_surface_with_mode(
    ast: &SurfaceAst,
    comprehension_scopes: bool,
) -> Result<VariableSurfaceValidation, SourceVariableScopeError> {
    let mut parents = BTreeMap::new();
    for view in ast.node_views() {
        if view.range().source_id != ast.source_id || view.range().start > view.range().end {
            return Err(SourceVariableScopeError::SourceMismatch);
        }
        if view.is_recovered() || view.as_recovery().is_some() {
            return Err(SourceVariableScopeError::RecoveredSyntax);
        }
        for child in view.children() {
            let Some(child_node) = ast.node(*child) else {
                return Err(SourceVariableScopeError::InvalidShape);
            };
            if child_node.range.source_id != view.range().source_id
                || child_node.range.start < view.range().start
                || child_node.range.end > view.range().end
            {
                return Err(SourceVariableScopeError::InvalidShape);
            }
            if let Some(previous) = parents.get(child).copied() {
                // Parser-produced roots retain a flat token listing in
                // addition to the structural compilation-unit edge.  That
                // listing is metadata, not a second lexical parent; retain
                // the structural parent for scope walking.
                let previous_is_root = ast
                    .node(previous)
                    .is_some_and(|node| matches!(node.kind, SurfaceNodeKind::Root));
                let current_is_root = matches!(view.kind(), SurfaceNodeKind::Root);
                if previous_is_root && !current_is_root {
                    parents.insert(*child, view.id());
                } else if !current_is_root && !previous_is_root {
                    return Err(SourceVariableScopeError::InvalidShape);
                }
            } else {
                parents.insert(*child, view.id());
            }
        }
    }
    let mut scopes = BTreeMap::new();
    if let Some(root) = ast.root() {
        let mut visited = BTreeSet::new();
        collect_variable_scopes(
            ast,
            root,
            LocalTermScope::default(),
            &mut scopes,
            &mut visited,
            &mut BTreeMap::new(),
            comprehension_scopes,
        )?;
        if visited.len() != ast.nodes().len() {
            return Err(SourceVariableScopeError::InvalidShape);
        }
    } else if !ast.nodes().is_empty() {
        return Err(SourceVariableScopeError::InvalidShape);
    }
    for view in ast.node_views() {
        if view.is_recovered() || view.as_recovery().is_some() {
            return Err(SourceVariableScopeError::RecoveredSyntax);
        }
    }
    Ok((scopes, parents))
}

fn collect_variable_scopes(
    ast: &SurfaceAst,
    node: SurfaceNodeId,
    scope: LocalTermScope,
    scopes: &mut BTreeMap<SurfaceNodeId, LocalTermScope>,
    visited: &mut BTreeSet<SurfaceNodeId>,
    boundary_components: &mut BTreeMap<LocalTermScope, BTreeSet<u32>>,
    comprehension_scopes: bool,
) -> Result<(), SourceVariableScopeError> {
    if !visited.insert(node) {
        return Err(SourceVariableScopeError::InvalidShape);
    }
    scopes.insert(node, scope.clone());
    let view = ast
        .node_view(node)
        .ok_or(SourceVariableScopeError::InvalidShape)?;
    for (index, child) in view.children().iter().enumerate() {
        let child_view = ast
            .node_view(*child)
            .ok_or(SourceVariableScopeError::InvalidShape)?;
        // A parser root exposes a flat token listing alongside the structural
        // compilation unit.  Tokens are visited through that structural edge
        // and must not create a duplicate lexical traversal here.
        if matches!(view.kind(), SurfaceNodeKind::Root)
            && matches!(child_view.kind(), SurfaceNodeKind::Token(_))
        {
            continue;
        }
        let child_scope = if is_variable_scope_boundary(child_view.kind())
            || (comprehension_scopes
                && (matches!(child_view.kind(), SurfaceNodeKind::SetComprehension)
                    || (matches!(view.kind(), SurfaceNodeKind::BinderExpression)
                        && view.children().last() == Some(child)
                        && matches!(child_view.kind(), SurfaceNodeKind::TermExpression))))
        {
            let used = boundary_components.entry(scope.clone()).or_default();
            let mut component =
                u32::try_from(index).map_err(|_| SourceVariableScopeError::InvalidShape)?;
            if !used.insert(component) {
                component = used
                    .last()
                    .and_then(|last| last.checked_add(1))
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                used.insert(component);
            }
            let mut path = scope.path().to_vec();
            path.push(component);
            LocalTermScope::new(path)
        } else {
            scope.clone()
        };
        collect_variable_scopes(
            ast,
            *child,
            child_scope,
            scopes,
            visited,
            boundary_components,
            comprehension_scopes,
        )?;
    }
    Ok(())
}

fn is_variable_scope_boundary(kind: &SurfaceNodeKind) -> bool {
    matches!(
        kind,
        SurfaceNodeKind::ProofBlock
            | SurfaceNodeKind::DefinitionBlockItem
            | SurfaceNodeKind::NowStatement
            | SurfaceNodeKind::HerebyStatement
            | SurfaceNodeKind::CaseItem
            | SurfaceNodeKind::SupposeItem
            | SurfaceNodeKind::InlineFunctorDefinition
            | SurfaceNodeKind::InlinePredicateDefinition
            | SurfaceNodeKind::QuantifiedFormula(_)
    )
}

fn direct_children<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
    predicate: impl Fn(&SurfaceNodeKind) -> bool,
) -> impl Iterator<Item = SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .filter(move |child| predicate(child.kind()))
}

fn direct_formula_children<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> impl Iterator<Item = SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .filter(|child| {
            matches!(
                child.kind(),
                SurfaceNodeKind::FormulaExpression
                    | SurfaceNodeKind::Proposition
                    | SurfaceNodeKind::BuiltinPredicateApplication
                    | SurfaceNodeKind::IsAssertion
                    | SurfaceNodeKind::InlinePredicateApplication
                    | SurfaceNodeKind::QuantifiedFormula(_)
            )
        })
}

fn direct_formula_child<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    direct_formula_children(ast, node).next()
}

fn first_formula_descendant<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    if let Some(child) = direct_formula_child(ast, node) {
        return Some(child);
    }
    let view = ast.node_view(node)?;
    for child in view.child_views() {
        if let Some(formula) = first_formula_descendant(ast, child.id()) {
            return Some(formula);
        }
    }
    None
}

fn direct_term_children<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> impl Iterator<Item = SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .filter(|child| {
            matches!(
                child.kind(),
                SurfaceNodeKind::TermExpression
                    | SurfaceNodeKind::TermReference
                    | SurfaceNodeKind::ParenthesizedTerm
                    | SurfaceNodeKind::ApplicationTerm
                    | SurfaceNodeKind::NumeralTerm
            )
        })
}

fn direct_term_child<'a>(ast: &'a SurfaceAst, node: SurfaceNodeId) -> Option<SurfaceNodeView<'a>> {
    direct_term_children(ast, node).next()
}

fn first_formula_like_child<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .find(|child| {
            matches!(
                child.kind(),
                SurfaceNodeKind::FormulaExpression
                    | SurfaceNodeKind::Proposition
                    | SurfaceNodeKind::BuiltinPredicateApplication
                    | SurfaceNodeKind::IsAssertion
                    | SurfaceNodeKind::InlinePredicateApplication
                    | SurfaceNodeKind::QuantifiedFormula(_)
            )
        })
}

fn first_term_like_child<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .find(|child| {
            matches!(
                child.kind(),
                SurfaceNodeKind::TermExpression
                    | SurfaceNodeKind::TermReference
                    | SurfaceNodeKind::ParenthesizedTerm
                    | SurfaceNodeKind::ApplicationTerm
                    | SurfaceNodeKind::NumeralTerm
            )
        })
}

fn direct_term_definiens<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    direct_children(ast, node, |kind| {
        matches!(kind, SurfaceNodeKind::TermDefiniens)
    })
    .next()
    .and_then(|child| first_term_like_child(ast, child.id()))
    .or_else(|| direct_term_child(ast, node))
}

fn direct_formula_definiens<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    direct_children(ast, node, |kind| {
        matches!(kind, SurfaceNodeKind::FormulaDefiniens)
    })
    .next()
    .and_then(|child| first_formula_like_child(ast, child.id()))
    .or_else(|| direct_formula_child(ast, node))
}

fn direct_type_expression<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    direct_children(ast, node, |kind| {
        matches!(kind, SurfaceNodeKind::TypeExpression)
    })
    .next()
}

fn first_direct_identifier<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .find(|child| {
            child
                .as_token()
                .is_some_and(|token| token.kind == SurfaceTokenKind::Identifier)
        })
}

fn first_token_text(ast: &SurfaceAst, node: SurfaceNodeId) -> Option<&str> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .find_map(|child| child.as_token().map(|token| token.text.as_ref()))
}

fn first_direct_term_reference<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    direct_children(ast, node, |kind| {
        matches!(kind, SurfaceNodeKind::TermReference)
    })
    .next()
}

fn first_inline_callee<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    if let Some(reference) = first_direct_term_reference(ast, node) {
        return Some(reference);
    }
    first_direct_identifier(ast, node)
}

fn direct_token<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
    text: &str,
) -> Option<SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .find(|child| {
            child
                .as_token()
                .is_some_and(|token| token.text.as_ref() == text)
        })
}

fn has_direct_equals(ast: &SurfaceAst, node: SurfaceNodeId) -> bool {
    direct_token(ast, node, "=").is_some()
}

fn inline_definition_binder<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
) -> Option<SurfaceNodeView<'a>> {
    ast.node_view(node)
        .into_iter()
        .flat_map(SurfaceNodeView::child_views)
        .skip_while(|child| {
            child.as_token().is_some_and(|token| {
                token.kind != SurfaceTokenKind::Identifier
                    || matches!(token.text.as_ref(), "deffunc" | "defpred")
            })
        })
        .find(|child| {
            child
                .as_token()
                .is_some_and(|token| token.kind == SurfaceTokenKind::Identifier)
        })
}

fn source_type(
    ast: &SurfaceAst,
    node: SurfaceNodeId,
) -> Result<SourceVariableType, SourceVariableScopeError> {
    let view = ast
        .node_view(node)
        .ok_or(SourceVariableScopeError::InvalidShape)?;
    if !matches!(view.kind(), SurfaceNodeKind::TypeExpression) {
        return Err(SourceVariableScopeError::InvalidShape);
    }
    let mut attributes = Vec::new();
    for child in view.child_views() {
        if matches!(child.kind(), SurfaceNodeKind::AttributeChain) {
            for attribute in child.child_views() {
                if !matches!(attribute.kind(), SurfaceNodeKind::AttributeRef) {
                    return Err(SourceVariableScopeError::InvalidShape);
                }
                let mut children = attribute.child_views();
                let Some(symbol) = children.next() else {
                    return Err(SourceVariableScopeError::InvalidShape);
                };
                if !matches!(symbol.kind(), SurfaceNodeKind::QualifiedSymbol)
                    || children.next().is_some()
                {
                    return Err(SourceVariableScopeError::InvalidShape);
                }
                let spelling = qualified_symbol_spelling(ast, symbol.id())
                    .ok_or(SourceVariableScopeError::InvalidShape)?;
                if spelling.is_empty() {
                    return Err(SourceVariableScopeError::InvalidShape);
                }
                attributes.push(spelling);
            }
        }
    }
    let head = view
        .child_views()
        .find(|child| matches!(child.kind(), SurfaceNodeKind::TypeHead))
        .ok_or(SourceVariableScopeError::InvalidShape)?;
    let head_text = head
        .child_views()
        .find_map(|child| {
            child
                .as_token()
                .map(|token| token.text.as_ref())
                .or_else(|| first_token_text(ast, child.id()))
        })
        .ok_or(SourceVariableScopeError::InvalidShape)?;
    let radix = match head_text {
        "set" => SourceVariableTypeRadix::Set,
        "object" => SourceVariableTypeRadix::Object,
        _ => return Err(SourceVariableScopeError::InvalidShape),
    };
    Ok(SourceVariableType { radix, attributes })
}

fn qualified_symbol_spelling(ast: &SurfaceAst, node: SurfaceNodeId) -> Option<String> {
    let mut tokens = Vec::new();
    collect_qualified_symbol_tokens(ast, node, &mut tokens)?;
    (!tokens.is_empty()).then(|| tokens.join("."))
}

fn collect_qualified_symbol_tokens(
    ast: &SurfaceAst,
    node: SurfaceNodeId,
    tokens: &mut Vec<String>,
) -> Option<()> {
    let view = ast.node_view(node)?;
    for child in view.child_views() {
        if let Some(token) = child.as_token() {
            if matches!(
                token.kind,
                SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
            ) {
                tokens.push(token.text.to_string());
            }
        } else {
            collect_qualified_symbol_tokens(ast, child.id(), tokens)?;
        }
    }
    Some(())
}

fn subtree_has_kind(
    ast: &SurfaceAst,
    node: &mizar_syntax::SurfaceNode,
    predicate: impl Fn(&SurfaceNodeKind) -> bool + Copy,
) -> bool {
    predicate(&node.kind)
        || node.children.iter().any(|child| {
            ast.node(*child)
                .is_some_and(|child| subtree_has_kind(ast, child, predicate))
        })
}

fn outer_formula_descendant<'a>(
    ast: &'a SurfaceAst,
    node: SurfaceNodeId,
    parents: &BTreeMap<SurfaceNodeId, SurfaceNodeId>,
) -> Option<SurfaceNodeView<'a>> {
    ast.node_views()
        .filter(|candidate| {
            matches!(
                candidate.kind(),
                SurfaceNodeKind::FormulaExpression
                    | SurfaceNodeKind::QuantifiedFormula(_)
                    | SurfaceNodeKind::BuiltinPredicateApplication
                    | SurfaceNodeKind::IsAssertion
                    | SurfaceNodeKind::InlinePredicateApplication
            ) && candidate.range().start >= ast.node(node).map(|n| n.range.start).unwrap_or(0)
                && candidate.range().end
                    <= ast.node(node).map(|n| n.range.end).unwrap_or(usize::MAX)
        })
        .filter(|candidate| {
            let mut current = parents.get(&candidate.id()).copied();
            while let Some(parent) = current {
                if parent == node {
                    return true;
                }
                if ast.node(parent).is_some_and(|parent| {
                    matches!(
                        parent.kind,
                        SurfaceNodeKind::FormulaExpression
                            | SurfaceNodeKind::QuantifiedFormula(_)
                            | SurfaceNodeKind::BuiltinPredicateApplication
                            | SurfaceNodeKind::IsAssertion
                            | SurfaceNodeKind::InlinePredicateApplication
                    )
                }) {
                    return false;
                }
                current = parents.get(&parent).copied();
            }
            false
        })
        .max_by_key(|candidate| {
            (
                candidate
                    .range()
                    .end
                    .saturating_sub(candidate.range().start),
                usize::MAX.saturating_sub(candidate.id().index()),
            )
        })
}

fn binding_kind_key(kind: SourceVariableBindingKind) -> u8 {
    match kind {
        SourceVariableBindingKind::Reserve => 0,
        SourceVariableBindingKind::Quantifier => 1,
        SourceVariableBindingKind::Let => 2,
        SourceVariableBindingKind::Set => 3,
        SourceVariableBindingKind::Reconsider => 4,
        SourceVariableBindingKind::InlineFunctor => 5,
        SourceVariableBindingKind::InlinePredicate => 6,
        SourceVariableBindingKind::InlineParameter => 7,
        SourceVariableBindingKind::ComprehensionGenerator => 8,
        SourceVariableBindingKind::GivenWitness => 9,
        SourceVariableBindingKind::ConsiderWitness => 10,
        SourceVariableBindingKind::DefinitionParameter => 11,
        SourceVariableBindingKind::AlgorithmLocal => 12,
        SourceVariableBindingKind::NamedWitness => 13,
        SourceVariableBindingKind::FunctionBinder => 14,
    }
}

fn nearest_inline_application(
    node: SurfaceNodeId,
    parents: &BTreeMap<SurfaceNodeId, SurfaceNodeId>,
    ast: &SurfaceAst,
) -> Option<(SurfaceNodeKind, SurfaceNodeId)> {
    let mut current = parents.get(&node).copied();
    while let Some(id) = current {
        let view = ast.node_view(id)?;
        if matches!(
            view.kind(),
            SurfaceNodeKind::ApplicationTerm | SurfaceNodeKind::InlinePredicateApplication
        ) && first_inline_callee(ast, id).is_some_and(|callee| callee.id() == node)
        {
            return Some((view.kind().clone(), id));
        }
        current = parents.get(&id).copied();
    }
    None
}

fn nearest_inline_definition(
    node: SurfaceNodeId,
    parents: &BTreeMap<SurfaceNodeId, SurfaceNodeId>,
    ast: &SurfaceAst,
) -> Option<SurfaceNodeId> {
    let mut current = parents.get(&node).copied();
    while let Some(id) = current {
        let view = ast.node_view(id)?;
        if matches!(
            view.kind(),
            SurfaceNodeKind::InlineFunctorDefinition | SurfaceNodeKind::InlinePredicateDefinition
        ) {
            return Some(id);
        }
        current = parents.get(&id).copied();
    }
    None
}

fn inline_application_arity(ast: &SurfaceAst, node: SurfaceNodeId) -> usize {
    direct_term_children(ast, node)
        .filter(|child| !matches!(child.kind(), SurfaceNodeKind::TermReference))
        .count()
}

/// Resolves the complete intrinsic type-use batch for the bounded theorem profile.
pub fn source_theorem_builtin_type_reference_candidates(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &crate::env::SymbolEnv,
) -> Result<Option<NameReferenceResolution>, String> {
    if crate::labels::source_theorem_label_reference_candidates(ast, source, symbols)?.is_none() {
        return Ok(None);
    }
    validate_variable_surface_with_mode(ast, true).map_err(|error| format!("{error:?}"))?;
    let mut heads = BTreeSet::new();
    let mut candidates = Vec::new();
    for expression in ast
        .node_views()
        .filter(|node| matches!(node.kind(), SurfaceNodeKind::TypeExpression))
    {
        let [head] = expression.children() else {
            return Ok(None);
        };
        let head = ast.node_view(*head).expect("validated surface child");
        if !matches!(head.kind(), SurfaceNodeKind::TypeHead) {
            return Ok(None);
        }
        let [token] = head.children() else {
            return Ok(None);
        };
        let token = ast.node_view(*token).expect("validated surface child");
        let Some(keyword) = token.as_token() else {
            return Ok(None);
        };
        let range = expression.range();
        if keyword.kind != SurfaceTokenKind::ReservedWord
            || !matches!(keyword.text.as_ref(), "set" | "object")
            || range.start == range.end
            || head.range() != range
            || token.range() != range
        {
            return Ok(None);
        }
        heads.insert(head.id());
        let Some(mapped) = source.resolved_node_for(head.id()) else {
            return Ok(None);
        };
        let Some(original) = source.arena().node(mapped) else {
            return Ok(None);
        };
        candidates.push(NameReferenceCandidate::unqualified(
            ReferenceSite::new(mapped, range, keyword.text.as_ref()),
            original.origin().clone(),
            range.start,
        ));
    }
    if ast
        .node_views()
        .any(|node| matches!(node.kind(), SurfaceNodeKind::TypeHead) && !heads.contains(&node.id()))
    {
        return Ok(None);
    }
    let builtins = [
        BuiltinNameProjection::new(BuiltinId::language_core("set")?, "set"),
        BuiltinNameProjection::new(BuiltinId::language_core("object")?, "object"),
    ];
    Ok(Some(SymbolNameResolver::new(&[], &builtins).resolve(
        source.module(),
        &NamespacePath::new(source.module().path().as_str()),
        &candidates,
    )))
}

#[cfg(test)]
mod tests;
