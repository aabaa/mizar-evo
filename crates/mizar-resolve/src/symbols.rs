//! Symbol/signature projection and collection.
//!
//! This module implements the R-020 declaration-symbol skeleton over explicit
//! declaration projections. R-021 adds parser-backed per-kind spelling and
//! opaque signature extraction for represented declaration shells.

use crate::declarations::DeclarationShellCollector;
use crate::declarations::{
    DeclarationShell, DeclarationShellId, DeclarationShellKind, DeclarationShellSet,
    DeclarationShellVisibilityState,
};
use crate::env::{
    ContributionKind, DeclarationConflictClass, DefinitionId, DefinitionKind, DefinitionShell,
    DiagnosticAnchorId, ExportStatus, LexicalSummaryKind, NamespacePath, OverloadKey,
    RegistrationKind, RelationKind, RelationMetadata, SignatureShell, SourceContributionId,
    SymbolEntry, SymbolEnv, SymbolEnvIndexes, SymbolKind, Visibility,
};
use crate::names::{
    FraenkelGeneratorVariableBindingId, FraenkelGeneratorVariableSourceCollection,
    FraenkelGeneratorVariableSourceCollector, FraenkelGeneratorVariableUseRole,
};
use crate::recovery::suppress_dependent_diagnostic_for_recovered_shell;
use crate::resolved_ast::{
    FullyQualifiedName, LocalSymbolId, ModuleId, ResolvedNodeId, SemanticOrigin,
    SurfaceResolvedArena, SymbolId, SymbolRef,
};
use mizar_session::{LoadedToOriginalRange, SourceAnchor, SourceId, SourceRange};
use mizar_syntax::{SurfaceAst, SurfaceNodeId, SurfaceNodeKind, SurfaceNodeView, SurfaceTokenKind};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;

/// Authenticates an unaugmented source symbol environment through its collectors.
///
/// Signature serialization remains resolver-owned. This replays the existing
/// collectors over the same nodes, then compares every environment index.
pub fn validate_source_symbol_env(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<(), String> {
    validated_source_symbol_ast(source, symbols).map(|_| ())
}

/// Acquires ordered Binder construction positions through exact original-source replay.
pub fn source_function_binder_candidates(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<Vec<crate::names::SourceFunctionBinderCandidate>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    crate::names::source_function_binder_candidates(&ast, source.module())
        .map_err(|error| format!("{error:?}"))
}

/// Returns all declaration and export shells authenticated against the original source.
///
/// Preserves the collector's source-local identities and metadata.
pub fn source_declaration_shells(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<DeclarationShellSet, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    Ok(DeclarationShellCollector::new(&ast, source.module()).collect())
}

/// Resolves the explicit ordered type/value interface of a local constructor.
///
/// A missing domain denotes a type formal. A value domain points to its earlier
/// type-formal binder or its original builtin type token, never a spelling key.
/// Application checking and admission remain checker-owned.
pub fn source_constructor_formals(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    constructor: &SymbolId,
) -> Result<Vec<(ResolvedNodeId, Option<ResolvedNodeId>)>, String> {
    validate_source_symbol_env(source, symbols)?;
    let invalid = || "unsupported source constructor interface".to_owned();
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let token = |id, text: &str| {
        matches!(node(id)?.kind(), SurfaceNodeKind::Token(t) if t.text.as_ref() == text)
            .then_some(())
            .ok_or_else(invalid)
    };
    let identifier = |id| match node(id)?.kind() {
        SurfaceNodeKind::Token(t) if t.kind == SurfaceTokenKind::Identifier => {
            Ok(t.text.to_string())
        }
        _ => Err(invalid()),
    };
    let entry = symbols.symbols().get(constructor).ok_or_else(invalid)?;
    if entry.kind() != SymbolKind::Structure || constructor.module() != source.module() {
        return Err(invalid());
    }
    let owners = source
        .arena()
        .iter()
        .filter(|(_, row)| {
            row.kind() == &SurfaceNodeKind::StructureDefinition
                && row.origin().anchor() == entry.origin().anchor()
        })
        .collect::<Vec<_>>();
    let [(owner, structure)] = owners.as_slice() else {
        return Err(invalid());
    };
    // The block encloses the visibility wrapper, but the symbol belongs to the
    // inner declaration. Stop collecting formals at the outer item.
    let mut item = *owner;
    for (id, wrapper) in source.arena().iter().filter(|(_, row)| {
        row.kind() == &SurfaceNodeKind::VisibleItem && row.children().contains(owner)
    }) {
        let [marker, declaration] = wrapper.children() else {
            return Err(invalid());
        };
        let marker = node(*marker)?;
        let [keyword] = marker.children() else {
            return Err(invalid());
        };
        let expected = match entry.visibility() {
            Visibility::Private => "private",
            Visibility::Public => "public",
        };
        if item != *owner
            || declaration != owner
            || marker.kind() != &SurfaceNodeKind::VisibilityMarker
            || !matches!(node(*keyword)?.kind(), SurfaceNodeKind::Token(t)
                if t.kind == SurfaceTokenKind::ReservedWord && t.text.as_ref() == expected)
        {
            return Err(invalid());
        }
        item = id;
    }
    let blocks = source
        .arena()
        .iter()
        .filter(|(_, row)| {
            row.kind() == &SurfaceNodeKind::DefinitionBlockItem && row.children().contains(&item)
        })
        .collect::<Vec<_>>();
    let [(_, block)] = blocks.as_slice() else {
        return Err(invalid());
    };
    let [struct_kw, pattern, where_kw, members @ .., end, semi] = structure.children() else {
        return Err(invalid());
    };
    token(*struct_kw, "struct")?;
    token(*where_kw, "where")?;
    token(*end, "end")?;
    token(*semi, ";")?;
    if members.is_empty()
        || members.iter().any(|member| {
            !matches!(
                node(*member).map(|n| n.kind()),
                Ok(SurfaceNodeKind::StructureField | SurfaceNodeKind::StructureProperty)
            )
        })
    {
        return Err(invalid());
    }
    let pattern = node(*pattern)?;
    if pattern.kind() != &SurfaceNodeKind::StructurePattern {
        return Err(invalid());
    }
    let [name, rest @ ..] = pattern.children() else {
        return Err(invalid());
    };
    identifier(*name)?;
    if rest.is_empty() {
        return Ok(Vec::new());
    }
    let formals = definition_formals(
        source,
        block.children().iter().take_while(|id| **id != item),
        None,
    )?;
    let [open, entries @ .., close] = rest else {
        return Err(invalid());
    };
    token(*open, "[")?;
    token(*close, "]")?;
    if entries.is_empty() || entries.len() % 2 == 0 {
        return Err(invalid());
    }
    let mut selected = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, written) in entries.iter().enumerate() {
        if index % 2 == 1 {
            token(*written, ",")?;
            continue;
        }
        let name = identifier(*written)?;
        let &(binder, domain) = formals.get(name.as_str()).ok_or_else(invalid)?;
        if !seen.insert(binder) {
            return Err(invalid());
        }
        selected.push((binder, domain));
    }
    for (index, (_, domain)) in selected.iter().enumerate() {
        if domain.is_some_and(|domain| {
            formals.values().any(|(binder, _)| binder == &domain)
                && !selected[..index]
                    .iter()
                    .any(|(binder, _)| binder == &domain)
        }) {
            return Err(invalid());
        }
    }
    Ok(selected)
}

fn definition_formals<'a>(
    source: &'a SurfaceResolvedArena,
    parameters: impl Iterator<Item = &'a ResolvedNodeId>,
    aliases: Option<&BTreeMap<String, Vec<TypeAlias>>>,
) -> Result<BTreeMap<&'a str, (ResolvedNodeId, Option<ResolvedNodeId>)>, String> {
    let invalid = || "unsupported source constructor interface".to_owned();
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let token = |id, text: &str| {
        matches!(node(id)?.kind(), SurfaceNodeKind::Token(t) if t.text.as_ref() == text)
            .then_some(())
            .ok_or_else(invalid)
    };
    let identifier = |id| match node(id)?.kind() {
        SurfaceNodeKind::Token(t) if t.kind == SurfaceTokenKind::Identifier => Ok(t.text.as_ref()),
        _ => Err(invalid()),
    };
    let mut names = BTreeMap::new();
    for parameter in parameters {
        let parameter = node(*parameter)?;
        let (let_kw, binder, be, declared, semi) = match parameter.kind() {
            SurfaceNodeKind::TemplateParameter => {
                let [let_kw, binder, be, declared, semi] = parameter.children() else {
                    return Err(invalid());
                };
                (*let_kw, *binder, *be, *declared, *semi)
            }
            SurfaceNodeKind::DefinitionParameter => {
                let [let_kw, segment, semi] = parameter.children() else {
                    return Err(invalid());
                };
                let segment = node(*segment)?;
                if segment.kind() != &SurfaceNodeKind::QualifiedVariableSegment {
                    return Err(invalid());
                }
                let [binder, be, declared] = segment.children() else {
                    return Err(invalid());
                };
                (*let_kw, *binder, *be, *declared, *semi)
            }
            _ => continue,
        };
        token(let_kw, "let")?;
        if token(be, "be").is_err() {
            token(be, "being")?;
        }
        token(semi, ";")?;
        let name = identifier(binder)?;
        let domain = if token(declared, "type").is_ok() {
            None
        } else {
            let expression = node(declared)?;
            if expression.kind() != &SurfaceNodeKind::TypeExpression {
                return Err(invalid());
            }
            let [head] = expression.children() else {
                return Err(invalid());
            };
            let head = node(*head)?;
            if head.kind() != &SurfaceNodeKind::TypeHead {
                return Err(invalid());
            }
            let [name_node] = head.children() else {
                return Err(invalid());
            };
            Some(match node(*name_node)?.kind() {
                SurfaceNodeKind::Token(t)
                    if t.kind == SurfaceTokenKind::ReservedWord
                        && matches!(t.text.as_ref(), "set" | "object") =>
                {
                    *name_node
                }
                _ => {
                    let domain = identifier(*name_node)?;
                    match names.get(domain) {
                        Some(&(selected, None)) => selected,
                        Some(_) => return Err(invalid()),
                        None => {
                            let SourceAnchor::Range(site) = head.origin().anchor() else {
                                return Err(invalid());
                            };
                            let alias = aliases
                                .and_then(|bindings| bindings.get(domain))
                                .and_then(|rows| rows.iter().rev().find(|a| a.visible_at(*site)))
                                .ok_or_else(invalid)?;
                            // A single domain binder cannot carry extra erased dependencies.
                            if alias.scope_end.is_none()
                                || !alias.formals.is_empty()
                                || alias.captures.len() != 1
                                || !alias.captures.contains(&alias.expansion)
                            {
                                return Err(invalid());
                            }
                            alias.expansion
                        }
                    }
                }
            })
        };
        if names.insert(name, (binder, domain)).is_some() {
            return Err(invalid());
        }
    }
    Ok(names)
}

/// Declaration-bound alias interface over the object/set header profile.
/// Each position is an original binder or radix token in the same source.
#[derive(Debug)]
pub struct TypeAlias {
    pub range: SourceRange,
    pub public: bool,
    pub formals: Vec<(ResolvedNodeId, Option<ResolvedNodeId>)>,
    pub expansion: ResolvedNodeId,
    captures: BTreeSet<ResolvedNodeId>,
    scope_end: Option<usize>,
}

impl TypeAlias {
    /// Both the declaration and its use must belong to the same lexical scope.
    pub fn visible_at(&self, site: SourceRange) -> bool {
        self.range.source_id == site.source_id
            && self.range.end <= site.start
            && self.scope_end.is_none_or(|end| site.end <= end)
    }
}

/// Bind in declaration order. Local names disappear at the end of the block,
/// while their frozen dependencies remain visible to the closure check.
pub fn source_type_aliases(
    source: &SurfaceResolvedArena,
) -> Result<BTreeMap<String, Vec<TypeAlias>>, String> {
    use mizar_syntax::SurfaceNodeKind as K;
    let invalid = || "alias.unsupported".to_owned();
    let node = |id| source.arena().node(id).ok_or_else(invalid);
    let text = |id| match node(id)?.kind() {
        K::Token(t) => Ok(t.text.as_ref()),
        _ => Err(invalid()),
    };
    let only = |id| match node(id)?.children() {
        [child] => Ok(*child),
        _ => Err(invalid()),
    };
    // Bare identifiers in brackets keep their term shape until the
    // declaration determines the role. Only type slots recurse.
    fn expand<'a>(
        source: &SurfaceResolvedArena,
        rhs: ResolvedNodeId,
        parameters: &BTreeMap<&str, (ResolvedNodeId, Option<ResolvedNodeId>)>,
        lookup: &impl Fn(&str) -> Result<&'a TypeAlias, &'static str>,
        captures: &mut BTreeSet<ResolvedNodeId>,
    ) -> Result<ResolvedNodeId, String> {
        let node = |id| source.arena().node(id).ok_or("alias.unsupported");
        let text = |id| match node(id)?.kind() {
            K::Token(t) => Ok(t.text.as_ref()),
            _ => Err("alias.role"),
        };
        let only = |id| match node(id)?.children() {
            [child] => Ok(*child),
            _ => Err("alias.role"),
        };
        let (leaf, args) = match node(only(rhs)?)?.children() {
            [leaf] => (*leaf, &[][..]),
            [leaf, args] if node(*args)?.kind() == &K::TypeArguments => {
                let [_, args @ .., _] = node(*args)?.children() else {
                    return Err("alias.arity".into());
                };
                (*leaf, args)
            }
            _ => return Err("alias.role".into()),
        };
        let spelling = text(leaf)?;
        if matches!(spelling, "object" | "set") {
            return Ok(leaf);
        }
        if let Some(&(binder, domain)) = parameters.get(spelling) {
            if domain.is_some() || !args.is_empty() {
                return Err("alias.role".into());
            }
            captures.insert(binder);
            return Ok(binder);
        }
        let target = lookup(spelling)?;
        if args.len().div_ceil(2) != target.formals.len() {
            return Err("alias.arity".into());
        }
        let mut actuals = BTreeMap::new();
        for (&(binder, domain), &argument) in target.formals.iter().zip(args.iter().step_by(2)) {
            if let Some(domain) = domain {
                let name = text(only(only(argument)?)?)?;
                let &(value, Some(ty)) = parameters.get(name).ok_or("alias.role")? else {
                    return Err("alias.role".into());
                };
                let expected = *actuals.get(&domain).unwrap_or(&domain);
                if ty != expected
                    && !matches!(
                        (text(ty)?, text(expected)?),
                        ("set", "set" | "object") | ("object", "object")
                    )
                {
                    return Err("alias.domain".into());
                }
                captures.insert(value);
            } else {
                actuals.insert(
                    binder,
                    expand(source, argument, parameters, lookup, captures)?,
                );
            }
        }
        captures.extend(&target.captures);
        Ok(*actuals.get(&target.expansion).unwrap_or(&target.expansion))
    }
    let mut declarations = Vec::new();
    for (parent, item) in source.arena().iter() {
        let block = match item.kind() {
            K::ItemList => None,
            K::DefinitionBlockItem => Some(parent),
            _ => continue,
        };
        for &id in item.children() {
            let decl = node(id)?;
            if decl.kind() != &K::TypeAliasDeclaration {
                continue;
            }
            let parts = decl.children();
            let visibility = text(*parts.first().ok_or_else(invalid)?)?;
            let [_, name, loci @ .., _, rhs, _] = &parts[usize::from(visibility != "type")..]
            else {
                return Err(invalid());
            };
            let SourceAnchor::Range(range) = decl.origin().anchor() else {
                return Err(invalid());
            };
            declarations.push((*range, id, block, visibility, text(*name)?, loci, *rhs));
        }
    }
    declarations.sort_by_key(|d| d.0.start);
    let mut aliases = BTreeMap::<String, Vec<TypeAlias>>::new();
    for (i, &(range, id, owner, visibility, name, loci, rhs)) in declarations.iter().enumerate() {
        let parameters = if let Some(block) = owner {
            definition_formals(
                source,
                node(block)?
                    .children()
                    .iter()
                    .take_while(|child| **child != id),
                Some(&aliases),
            )
            .map_err(|_| "alias.formals")?
        } else {
            BTreeMap::new()
        };
        let scope_end = match owner {
            Some(block) if visibility != "public" => {
                let SourceAnchor::Range(range) = node(block)?.origin().anchor() else {
                    return Err(invalid());
                };
                Some(range.end)
            }
            _ => None,
        };
        let local = scope_end.is_some();
        if aliases
            .get(name)
            .is_some_and(|bindings| bindings.iter().any(|a| a.scope_end == scope_end))
            || parameters.contains_key(name)
        {
            return Err("alias.duplicate".into());
        }
        let mut formals = Vec::new();
        let mut captures = BTreeSet::new();
        let mut exposed = BTreeSet::new();
        if let [list] = loci {
            for locus in node(*list)?.children().iter().skip(1).step_by(2) {
                let &(binder, domain) = parameters
                    .get(text(only(*locus)?)?)
                    .ok_or("alias.formals")?;
                if let Some(domain) = domain
                    && parameters.contains_key(text(domain)?)
                    && !exposed.contains(&domain)
                {
                    if !local {
                        return Err("alias.capture".into());
                    }
                    captures.insert(domain);
                }
                if !exposed.insert(binder) {
                    return Err("alias.duplicate".into());
                }
                formals.push((binder, domain));
            }
        }
        let lookup =
            |spelling: &str| {
                if let Some(target) = aliases
                    .get(spelling)
                    .and_then(|bindings| bindings.iter().rev().find(|a| a.visible_at(range)))
                {
                    return Ok(target);
                }
                // Later declarations are never candidates. Follow their head edges
                // only to distinguish a cycle from an ordinary forward reference.
                let mut seen = BTreeSet::from([name]);
                let mut next = spelling;
                while seen.insert(next) {
                    let Some((_, _, _, _, _, _, rhs)) = declarations[i + 1..].iter().find(
                        |&&(_, _, block, visibility, n, _, _)| {
                            n == next
                                && (block.is_none() || block == owner || visibility == "public")
                        },
                    ) else {
                        return Err(if seen.len() == 2 {
                            "alias.unresolved"
                        } else {
                            "alias.forward"
                        });
                    };
                    let head = only(*rhs).and_then(node).map_err(|_| "alias.forward")?;
                    next = text(*head.children().first().ok_or("alias.forward")?)
                        .map_err(|_| "alias.forward")?;
                }
                Err("alias.cycle")
            };
        let expansion = expand(source, rhs, &parameters, &lookup, &mut captures)?;
        captures.retain(|id| !exposed.contains(id));
        if !local && !captures.is_empty() {
            return Err("alias.capture".into());
        }
        aliases.entry(name.into()).or_default().push(TypeAlias {
            range,
            public: !local && visibility != "private",
            formals,
            expansion,
            captures,
            scope_end,
        });
    }
    Ok(aliases)
}

/// Projects terminating-algorithm definition labels onto their original owners.
///
/// Each pair retains the borrowed Algorithm entry and the original label token
/// node in `source`, including its spelling and range. This does not populate a
/// label index, adopt citations or establish promotion. Callers retain the source
/// association and own physical raw-source currentness.
pub fn source_algorithm_definition_labels<'a>(
    source: &SurfaceResolvedArena,
    symbols: &'a SymbolEnv,
) -> Result<Vec<(&'a SymbolEntry, SurfaceNodeId)>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let invalid = || "invalid source algorithm definition labels".to_owned();
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let mut owners = BTreeSet::new();
    let mut labels = Vec::new();
    for shell in shells.declarations() {
        if shell.kind() != DeclarationShellKind::AlgorithmDefinition {
            continue;
        }
        let block = shells
            .declaration(shell.parent().ok_or_else(invalid)?)
            .filter(|block| block.kind() == DeclarationShellKind::DefinitionBlock)
            .ok_or_else(invalid)?;
        if shell.range().source_id != block.range().source_id
            || shell.range().start < block.range().start
            || shell.range().end > block.range().end
        {
            return Err(invalid());
        }
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut matching = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Algorithm && entry.origin() == &origin);
        let owner = matching.next().ok_or_else(invalid)?;
        if matching.next().is_some() || !owners.insert(owner.symbol()) {
            return Err(invalid());
        }
        let declaration = ast.node_view(shell.node_id()).ok_or_else(invalid)?;
        let mut header = declaration.child_views();
        let first = header.next().ok_or_else(invalid)?;
        let terminating = matches!(first.kind(), SurfaceNodeKind::AlgorithmTerminationClause);
        let token_is = |node: SurfaceNodeView<'_>, kind, text: &str| {
            node.as_token()
                .is_some_and(|token| token.kind == kind && token.text.as_ref() == text)
        };
        let keyword = if terminating {
            let [token] = first.children() else {
                return Err(invalid());
            };
            let token = ast.node_view(*token).ok_or_else(invalid)?;
            if !token_is(token, SurfaceTokenKind::ReservedWord, "terminating")
                || token.range().source_id != first.range().source_id
                || token.range().start < first.range().start
                || token.range().end > first.range().end
                || token.range().start >= token.range().end
            {
                return Err(invalid());
            }
            header.next().ok_or_else(invalid)?
        } else {
            first
        };
        if !token_is(keyword, SurfaceTokenKind::ReservedWord, "algorithm") {
            return Err(invalid());
        }
        let name_or_label = header.next().ok_or_else(invalid)?;
        let next = header.next().ok_or_else(invalid)?;
        let labelled = token_is(next, SurfaceTokenKind::ReservedSymbol, ":");
        let mut prefix = vec![first];
        if terminating {
            prefix.push(keyword);
        }
        prefix.push(name_or_label);
        if labelled {
            if !terminating {
                return Err(invalid());
            }
            prefix.push(next);
            prefix.push(header.next().ok_or_else(invalid)?);
        } else if !matches!(
            next.kind(),
            SurfaceNodeKind::AlgorithmParameters | SurfaceNodeKind::TemplateLoci
        ) {
            return Err(invalid());
        }
        for node in [name_or_label, *prefix.last().ok_or_else(invalid)?] {
            if !node.as_token().is_some_and(|token| {
                token.kind == SurfaceTokenKind::Identifier && !token.text.is_empty()
            }) {
                return Err(invalid());
            }
        }
        let mut previous_end = declaration.range().start;
        for node in prefix {
            let range = node.range();
            if range.source_id != ast.source_id
                || range.start < previous_end
                || range.start >= range.end
                || range.end > declaration.range().end
            {
                return Err(invalid());
            }
            previous_end = range.end;
        }
        if labelled {
            labels.push((owner, name_or_label.id()));
        }
    }
    if owners.len()
        != symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Algorithm)
            .count()
    {
        return Err(invalid());
    }
    Ok(labels)
}

/// Reject-only original-source evidence for an unavailable quantified declaration.
///
/// All sites retain the physical node and its range. Construction and replay
/// authenticate the complete original tree; this is neither typing nor execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceComputationScopeEvidence {
    source_id: SourceId,
    original: mizar_session::Hash,
    algorithm: SymbolId,
    statement: (SurfaceNodeId, SourceRange),
    insertion: (SurfaceNodeId, SourceRange),
    call: (SurfaceNodeId, SourceRange),
    callee: (SurfaceNodeId, SourceRange),
    algorithm_declaration: (SurfaceNodeId, SourceRange),
    argument: (SurfaceNodeId, SourceRange),
    formal: (SurfaceNodeId, SourceRange),
    formal_declaration: (SurfaceNodeId, SourceRange),
    formal_type: (SurfaceNodeId, SourceRange),
    use_site: (SurfaceNodeId, SourceRange),
    unavailable_declaration: (SurfaceNodeId, SourceRange),
}

impl SourceComputationScopeEvidence {
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }
    pub const fn algorithm(&self) -> &SymbolId {
        &self.algorithm
    }
    pub const fn statement(&self) -> (SurfaceNodeId, SourceRange) {
        self.statement
    }
    pub const fn insertion(&self) -> (SurfaceNodeId, SourceRange) {
        self.insertion
    }
    pub const fn call(&self) -> (SurfaceNodeId, SourceRange) {
        self.call
    }
    pub const fn callee(&self) -> (SurfaceNodeId, SourceRange) {
        self.callee
    }
    pub const fn algorithm_declaration(&self) -> (SurfaceNodeId, SourceRange) {
        self.algorithm_declaration
    }
    pub const fn argument(&self) -> (SurfaceNodeId, SourceRange) {
        self.argument
    }
    pub const fn formal(&self) -> (SurfaceNodeId, SourceRange) {
        self.formal
    }
    pub const fn formal_declaration(&self) -> (SurfaceNodeId, SourceRange) {
        self.formal_declaration
    }
    pub const fn formal_type(&self) -> (SurfaceNodeId, SourceRange) {
        self.formal_type
    }
    pub const fn use_site(&self) -> (SurfaceNodeId, SourceRange) {
        self.use_site
    }
    pub const fn unavailable_declaration(&self) -> (SurfaceNodeId, SourceRange) {
        self.unavailable_declaration
    }
}

/// Replays evidence against a fresh authenticated derivation of the supplied original.
pub fn validate_source_computation_scope_evidence(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    evidence: &[SourceComputationScopeEvidence],
) -> Result<(), String> {
    if source_computation_scope_evidence(ast, source, symbols)? != evidence {
        return Err("computation scope evidence does not match the original source".to_owned());
    }
    Ok(())
}

/// Finds unavailable statement quantifiers in bounded unary boolean-expr calls.
///
/// Unknown argument names and visible outer winners produce no failure record.
/// Unsupported syntax refuses the entire acquisition, including earlier records.
pub fn source_computation_scope_evidence(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<Vec<SourceComputationScopeEvidence>, String> {
    use mizar_syntax::SurfaceNodeKind as K;
    let invalid = || "unsupported original computation scope evidence".to_owned();
    source
        .validate_against(ast, source.module())
        .map_err(|_| invalid())?;
    validated_source_symbol_ast(source, symbols)?;
    let (scopes, parents) =
        crate::names::validate_variable_surface_with_mode(ast, true).map_err(|_| invalid())?;
    let bindings = crate::names::computation_scope_declarations(ast, source.module())
        .map_err(|_| invalid())?;
    // Outside this bounded local profile an omitted term declaration/import
    // could win a spelling. Refuse that context instead of inferring absence.
    for node in ast.node_views() {
        if node.kind() == &K::ItemList
            && parents
                .get(&node.id())
                .and_then(|id| ast.node_view(*id))
                .is_some_and(|parent| parent.kind() == &K::CompilationUnit)
            && node.child_views().any(|item| {
                !matches!(
                    item.kind(),
                    K::DefinitionBlockItem | K::TheoremItem | K::ReserveItem
                )
            })
        {
            return Err(invalid());
        }
        if node.kind() == &K::DefinitionBlockItem
            && node.child_views().any(|item| {
                !matches!(
                    item.kind(),
                    K::Token(_) | K::DefinitionParameter | K::AlgorithmDefinition
                )
            })
        {
            return Err(invalid());
        }
    }
    let view = |id| ast.node_view(id).ok_or_else(invalid);
    let token_is = |id, spelling: &str| {
        ast.node_view(id)
            .and_then(SurfaceNodeView::as_token)
            .is_some_and(|t| {
                matches!(
                    t.kind,
                    SurfaceTokenKind::ReservedWord | SurfaceTokenKind::ReservedSymbol
                ) && t.text.as_ref() == spelling
            })
    };
    let shape = |id, kind: &K, layout: &[&str]| -> Result<&[SurfaceNodeId], String> {
        let node = view(id)?;
        if node.kind() != kind
            || node.children().len() != layout.len()
            || node
                .children()
                .iter()
                .zip(layout)
                .any(|(&id, spelling)| !spelling.is_empty() && !token_is(id, spelling))
        {
            return Err(invalid());
        }
        Ok(node.children())
    };
    let identifier = |id| -> Result<&str, String> {
        view(id)?
            .as_token()
            .filter(|t| t.kind == SurfaceTokenKind::Identifier)
            .map(|t| t.text.as_ref())
            .ok_or_else(invalid)
    };
    let anchor = |id| view(id).map(|node| (id, node.range()));
    let mut hasher = mizar_session::domain_hasher("mizar-resolve/computation-scope-original/v1");
    hasher.update(&ast.canonical_bytes().ok_or_else(invalid)?);
    let original = mizar_session::Hash::from_bytes(*hasher.finalize().as_bytes());
    let shells = DeclarationShellCollector::new(ast, source.module()).collect();
    let mut records = Vec::new();
    for computation in ast
        .node_views()
        .filter(|node| node.kind() == &K::ComputationJustification)
    {
        let clause = *parents.get(&computation.id()).ok_or_else(invalid)?;
        let clause_parts = shape(clause, &K::JustificationClause, &["by", ""])?;
        if clause_parts[1] != computation.id() {
            return Err(invalid());
        }
        let mut statement = *parents.get(&clause).ok_or_else(invalid)?;
        if view(statement)?.kind() == &K::Proposition {
            statement = *parents.get(&statement).ok_or_else(invalid)?;
        }
        if !matches!(
            view(statement)?.kind(),
            K::TheoremItem | K::CompactStatement | K::ConclusionStatement
        ) {
            return Err(invalid());
        }
        let mut ancestor = parents.get(&statement).copied();
        while let Some(id) = ancestor {
            if !matches!(
                view(id)?.kind(),
                K::Root
                    | K::CompilationUnit
                    | K::ItemList
                    | K::StatementItem
                    | K::TheoremItem
                    | K::ProofBlock
            ) {
                return Err(invalid());
            }
            ancestor = parents.get(&id).copied();
        }
        let formulas = view(statement)?
            .child_views()
            .flat_map(|node| {
                if node.kind() == &K::Proposition {
                    node.child_views().collect::<Vec<_>>()
                } else {
                    vec![node]
                }
            })
            .filter(|node| node.kind() == &K::FormulaExpression)
            .collect::<Vec<_>>();
        let [statement_formula] = formulas.as_slice() else {
            return Err(invalid());
        };
        let cp = shape(
            computation.id(),
            &K::ComputationJustification,
            &["computation", "(", "", ")"],
        )?;
        let call = cp[2];
        let application = shape(call, &K::ApplicationTerm, &["", "(", "", ")"])?;
        let callee = shape(application[0], &K::TermReference, &[""])?[0];
        let name = identifier(callee)?;
        let insertion_scope = scopes.get(&clause).ok_or_else(invalid)?;
        let winner = |spelling: &str| {
            bindings
                .iter()
                .filter(|binding| {
                    binding.spelling() == spelling
                        && insertion_scope.path().starts_with(binding.scope().path())
                        && binding.range().start
                            <= view(clause).map(|n| n.range().start).unwrap_or(0)
                })
                .max_by_key(|binding| {
                    (
                        binding.scope().path().len(),
                        binding.range().start,
                        binding.ordinal(),
                    )
                })
        };
        if winner(name).is_some() {
            return Err(invalid());
        }
        let mut candidates = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.primary_spelling() == name);
        let algorithm = candidates.next().ok_or_else(invalid)?;
        if algorithm.kind() != SymbolKind::Algorithm || candidates.next().is_some() {
            return Err(invalid());
        }
        let mut declarations = shells.declarations().iter().filter(|shell| {
            shell.kind() == DeclarationShellKind::AlgorithmDefinition
                && algorithm.origin()
                    == &shell_origin(
                        ast.source_id,
                        source.module(),
                        shell,
                        &shell_context(&shells, shell),
                    )
        });
        let declaration = declarations.next().ok_or_else(invalid)?;
        if declarations.next().is_some() || declaration.range().end > computation.range().start {
            return Err(invalid());
        }
        let block = shells
            .declaration(declaration.parent().ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        if block.kind() != DeclarationShellKind::DefinitionBlock {
            return Err(invalid());
        }
        for item in view(block.node_id())?.child_views() {
            match item.kind() {
                K::Token(_) | K::AlgorithmDefinition => {}
                K::DefinitionParameter => {
                    let p = shape(item.id(), &K::DefinitionParameter, &["let", "", ";"])?;
                    let segment = shape(p[1], &K::QualifiedVariableSegment, &["", "be", ""])?;
                    identifier(segment[0])?;
                    if view(segment[2])?.kind() != &K::TypeExpression {
                        return Err(invalid());
                    }
                }
                _ => return Err(invalid()),
            }
        }
        let parameters = view(declaration.node_id())?
            .child_views()
            .filter(|node| node.kind() == &K::AlgorithmParameters)
            .collect::<Vec<_>>();
        let [parameters] = parameters.as_slice() else {
            return Err(invalid());
        };
        let formal = shape(parameters.id(), &K::AlgorithmParameters, &["(", "", ")"])?[1];
        let formal_name = identifier(formal)?;
        let mut formal_declarations = Vec::new();
        for parameter in view(block.node_id())?.child_views().filter(|node| {
            node.kind() == &K::DefinitionParameter && node.range().end <= declaration.range().start
        }) {
            for segment in parameter
                .child_views()
                .filter(|node| node.kind() == &K::QualifiedVariableSegment)
            {
                if segment.child_views().any(|node| {
                    node.as_token().is_some_and(|t| {
                        t.kind == SurfaceTokenKind::Identifier && t.text.as_ref() == formal_name
                    })
                }) {
                    let p = shape(parameter.id(), &K::DefinitionParameter, &["let", "", ";"])?;
                    if p[1] != segment.id() {
                        return Err(invalid());
                    }
                    let p = shape(segment.id(), &K::QualifiedVariableSegment, &["", "be", ""])?;
                    if identifier(p[0])? != formal_name {
                        return Err(invalid());
                    }
                    let ty = p[2];
                    let head = shape(ty, &K::TypeExpression, &[""])?[0];
                    let expr = shape(head, &K::TypeHead, &["expr", "of", ""])?;
                    let boolean = shape(expr[2], &K::TypeExpression, &[""])?[0];
                    if identifier(shape(boolean, &K::TypeHead, &[""])?[0])? != "boolean" {
                        return Err(invalid());
                    }
                    formal_declarations.push((parameter.id(), ty));
                }
            }
        }
        let [(formal_declaration, formal_type)] = formal_declarations.as_slice() else {
            return Err(invalid());
        };
        let argument = application[2];
        shape(argument, &K::FormulaExpression, &[""])?;
        // Admit the entire formula before deriving any use evidence. Quantifiers
        // belong only to the statement; nested argument binders are unsupported.
        let mut unavailable = BTreeMap::new();
        let mut uses = Vec::new();
        for (root, argument_side) in [(statement_formula.id(), false), (argument, true)] {
            let mut pending = vec![root];
            while let Some(id) = pending.pop() {
                let node = view(id)?;
                match node.kind() {
                    K::FormulaExpression => {
                        pending.push(shape(id, &K::FormulaExpression, &[""])?[0]);
                    }
                    K::QuantifiedFormula(_) if !argument_side => {
                        let p = node.children();
                        if p.len() != 4
                            || !(token_is(p[0], "for") || token_is(p[0], "ex"))
                            || !token_is(p[2], "holds")
                        {
                            return Err(invalid());
                        }
                        let segment =
                            shape(p[1], &K::QuantifierVariableSegment, &["", "being", ""])?;
                        let name = identifier(segment[0])?;
                        let head = shape(segment[2], &K::TypeExpression, &[""])?[0];
                        let ty = shape(head, &K::TypeHead, &[""])?[0];
                        if !(token_is(ty, "object") || token_is(ty, "set"))
                            || unavailable.insert(name, segment[0]).is_some()
                        {
                            return Err(invalid());
                        }
                        pending.push(p[3]);
                    }
                    K::BuiltinPredicateApplication => {
                        let p = shape(id, &K::BuiltinPredicateApplication, &["", "=", ""])?;
                        pending.extend([p[2], p[0]]);
                    }
                    K::TermExpression => {
                        pending.push(shape(id, &K::TermExpression, &[""])?[0]);
                    }
                    K::TermReference => {
                        let token = shape(id, &K::TermReference, &[""])?[0];
                        identifier(token)?;
                        if argument_side {
                            uses.push(token);
                        }
                    }
                    _ => return Err(invalid()),
                }
            }
        }
        for use_site in uses {
            let name = identifier(use_site)?;
            if winner(name).is_some() {
                continue;
            }
            let Some(&unavailable_declaration) = unavailable.get(name) else {
                continue;
            };
            records.push(SourceComputationScopeEvidence {
                source_id: ast.source_id,
                original,
                algorithm: algorithm.symbol().clone(),
                statement: anchor(statement)?,
                insertion: anchor(clause)?,
                call: anchor(call)?,
                callee: anchor(callee)?,
                algorithm_declaration: anchor(declaration.node_id())?,
                argument: anchor(argument)?,
                formal: anchor(formal)?,
                formal_declaration: anchor(*formal_declaration)?,
                formal_type: anchor(*formal_type)?,
                use_site: anchor(use_site)?,
                unavailable_declaration: anchor(unavailable_declaration)?,
            });
        }
    }
    Ok(records)
}

/// Authenticates all proof occurrence rows against the original source and symbols.
pub fn validate_source_proof_occurrences(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    scope: &crate::names::ResolvedVariableScope,
) -> Result<(), String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let invalid = "source proof occurrences do not match the original source";
    let matches = |actual: crate::names::ResolvedVariableScope| {
        scope.source_id() == actual.source_id()
            && scope.module_id() == actual.module_id()
            && scope.bindings() == actual.bindings()
            && scope.function_binders() == actual.function_binders()
            && scope.references() == actual.references()
    };
    if crate::names::SourceVariableScopeResolver::resolve_proof_occurrences(
        crate::names::SourceVariableScopeInput::new(&ast, source.module(), symbols),
    )
    .is_ok_and(matches)
        || crate::names::SourceVariableScopeResolver::resolve_proof_bindings(
            crate::names::SourceVariableScopeInput::new(&ast, source.module(), symbols),
        )
        .is_ok_and(matches)
    {
        return Ok(());
    }
    Err(invalid.to_owned())
}

/// Returns complete authenticated source-local lexical scopes and structural parents.
// Rationale: returning both existing resolver maps without a wrapper.
#[allow(clippy::type_complexity)]
pub fn source_proof_scope_maps(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    scope: &crate::names::ResolvedVariableScope,
) -> Result<
    (
        BTreeMap<SurfaceNodeId, crate::names::LocalTermScope>,
        BTreeMap<SurfaceNodeId, SurfaceNodeId>,
    ),
    String,
> {
    validate_source_proof_occurrences(source, symbols, scope)?;
    let ast = validated_source_symbol_ast(source, symbols)?;
    crate::names::validate_variable_surface_with_mode(&ast, true)
        .map_err(|error| format!("{error:?}"))
}

/// Acquires complete resolver-owned proof inputs from the original source and symbols.
pub fn source_proof_inputs(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<
    (
        crate::names::ResolvedVariableScope,
        crate::labels::ProofLabelSourceCollection,
        crate::labels::LabelResolutionResult,
    ),
    String,
> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let scope = crate::names::SourceVariableScopeResolver::resolve_proof_occurrences(
        crate::names::SourceVariableScopeInput::new(&ast, source.module(), symbols),
    )
    .map_err(|_| "source proof occurrences do not match the original source".to_owned())?;
    let contribution = symbols
        .contributions()
        .iter()
        .find(|entry| {
            entry.module() == source.module()
                && matches!(entry.kind(), ContributionKind::LocalSource { source_id } if *source_id == ast.source_id)
        })
        .ok_or_else(|| {
            "source symbol environment does not match its declaration collection".to_owned()
        })?;
    let namespace = NamespacePath::new(source.module().path().as_str());
    let collection = crate::labels::ProofLabelSourceCollector::new(
        &ast,
        source.module(),
        namespace.clone(),
        contribution.id(),
        source,
    )
    .and_then(|collector| collector.collect_with_theorem_owners(symbols))
    .map_err(|error| error.to_string())?;
    let labels = crate::labels::LabelResolver::new(collection.projections()).resolve(
        source.module(),
        &namespace,
        collection.references(),
    );
    Ok((scope, collection, labels))
}

/// Reconstructs original structure and checks agreement with the complete symbol environment.
/// This does not authenticate raw source text or establish any proof result.
pub fn validated_source_symbol_ast(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<SurfaceAst, String> {
    let invalid =
        || "source symbol environment does not match its declaration collection".to_owned();
    let mut builder = mizar_syntax::SurfaceAstBuilder::new(source.source_id());
    let mut rebuilt = Vec::with_capacity(source.arena().len());
    for (_, node) in source.arena().iter() {
        let SourceAnchor::Range(range) = node.origin().anchor() else {
            return Err(invalid());
        };
        if node.origin().is_recovered() || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_))
        {
            return Err(invalid());
        }
        let children = node
            .children()
            .iter()
            .map(|child| rebuilt.get(child.index()).copied().ok_or_else(invalid))
            .collect::<Result<Vec<_>, _>>()?;
        let id = match node.kind() {
            SurfaceNodeKind::Token(token) => {
                builder.add_token(token.kind, token.text.clone(), *range)
            }
            kind => builder.add_node(kind.clone(), *range, children),
        };
        rebuilt.push(id);
    }
    let root = rebuilt
        .get(source.arena().root().index())
        .copied()
        .ok_or_else(invalid)?;
    let ast = builder.finish(Some(root), None);
    source
        .validate_against(&ast, source.module())
        .map_err(|_| invalid())?;
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let collected = SignatureProjectionExtractor::new(
        &ast,
        &shells,
        NamespacePath::new(source.module().path().as_str()),
    )
    .collect(source.module());
    if !collected.diagnostics().is_empty() || collected.env() != symbols {
        return Err(invalid());
    }
    Ok(ast)
}

/// Produces dependencies for explicitly selected original-source definiens uses.
///
/// Selection keys are `TermReference`, `PredicateHead`, `AttributeRef` or `TypeHead`
/// nodes, and references retain their exact node ranges. Original-target keys are
/// redefinition or synonym declaration nodes; their references retain those
/// declaration ranges. Selection correctness and physical source currentness
/// remain caller-owned. Missing selections establish no completeness claim.
pub fn source_definiens_dependencies(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    selected: &BTreeMap<SurfaceNodeId, SymbolRef>,
    originals: &BTreeMap<SurfaceNodeId, SymbolRef>,
) -> Result<crate::env::DeclarationDependencyIndex, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let invalid = || "invalid source definiens dependency association".to_owned();
    let mut parents = BTreeMap::new();
    for node in ast.node_views() {
        let range = node.range();
        if range.source_id != ast.source_id || range.start > range.end {
            return Err(invalid());
        }
        let mut previous_end = range.start;
        for child in node.child_views() {
            if !source_range_contains(range, child.range()) {
                return Err(invalid());
            }
            // Root tokens overlay the structural tree.
            if matches!(node.kind(), SurfaceNodeKind::Root)
                && matches!(child.kind(), SurfaceNodeKind::Token(_))
            {
                continue;
            }
            if child.range().start < previous_end || parents.insert(child.id(), node.id()).is_some()
            {
                return Err(invalid());
            }
            previous_end = child.range().end;
        }
    }
    if ast.root().is_none_or(|root| {
        parents.contains_key(&root) || parents.len().checked_add(1) != Some(ast.nodes().len())
    }) {
        return Err(invalid());
    }
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let mut declarations = BTreeMap::new();
    let mut symbol_nodes = BTreeMap::new();
    for shell in shells.declarations() {
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.origin() == &origin);
        if let Some(entry) = entries.next() {
            if entries.next().is_some()
                || symbol_nodes
                    .insert(entry.symbol(), shell.node_id())
                    .is_some()
            {
                return Err(invalid());
            }
            declarations.insert(shell.node_id(), (shell, entry));
        }
    }
    let canonical = |start: &SymbolId| -> Result<SymbolId, String> {
        let mut current = start.clone();
        let mut seen = BTreeSet::new();
        let mut required = Vec::new();
        loop {
            if !seen.insert(current.clone()) {
                return Err(invalid());
            }
            let id = symbol_nodes.get(&current).ok_or_else(invalid)?;
            let (shell, entry) = declarations.get(id).ok_or_else(invalid)?;
            match entry.kind() {
                SymbolKind::Redefinition | SymbolKind::Synonym => {
                    if entry.kind() == SymbolKind::Redefinition {
                        required.push(match shell.kind() {
                            DeclarationShellKind::FunctorRedefinition => SymbolKind::Functor,
                            DeclarationShellKind::PredicateRedefinition => SymbolKind::Predicate,
                            DeclarationShellKind::AttributeRedefinition => SymbolKind::Attribute,
                            _ => return Err(invalid()),
                        });
                    } else if shell.kind() != DeclarationShellKind::NotationAlias {
                        return Err(invalid());
                    }
                    let reference = originals.get(id).ok_or_else(invalid)?;
                    let target_id = symbol_nodes.get(reference.symbol()).ok_or_else(invalid)?;
                    let (target, _) = declarations.get(target_id).ok_or_else(invalid)?;
                    if reference.import().is_some()
                        || reference.range() != shell.range()
                        || target.range().end > shell.range().start
                    {
                        return Err(invalid());
                    }
                    current = reference.symbol().clone();
                }
                SymbolKind::Functor
                | SymbolKind::Predicate
                | SymbolKind::Attribute
                | SymbolKind::Mode
                | SymbolKind::Structure
                | SymbolKind::Algorithm => {
                    if required.iter().any(|kind| *kind != entry.kind()) {
                        return Err(invalid());
                    }
                    return Ok(current);
                }
                _ => return Err(invalid()),
            }
        }
    };
    // Supplied associations are checked even when they produce no occurrence edges.
    for id in originals.keys() {
        let (_, entry) = declarations.get(id).ok_or_else(invalid)?;
        if !matches!(entry.kind(), SymbolKind::Redefinition | SymbolKind::Synonym) {
            return Err(invalid());
        }
        canonical(entry.symbol())?;
    }
    let mut occurrences = BTreeMap::new();
    for (&id, &(shell, owner)) in &declarations {
        if !matches!(
            shell.kind(),
            DeclarationShellKind::FunctorDefinition
                | DeclarationShellKind::PredicateDefinition
                | DeclarationShellKind::AttributeDefinition
                | DeclarationShellKind::ModeDefinition
                | DeclarationShellKind::FunctorRedefinition
                | DeclarationShellKind::PredicateRedefinition
                | DeclarationShellKind::AttributeRedefinition
        ) {
            continue;
        }
        let declaration = ast.node_view(id).ok_or_else(invalid)?;
        let mut after_is = false;
        for child in declaration.child_views() {
            if child.as_token().is_some_and(|token| {
                token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "is"
            }) {
                after_is = true;
            }
            if !matches!(
                child.kind(),
                SurfaceNodeKind::TermDefiniens | SurfaceNodeKind::FormulaDefiniens
            ) && !(shell.kind() == DeclarationShellKind::ModeDefinition
                && after_is
                && matches!(child.kind(), SurfaceNodeKind::TypeExpression))
            {
                continue;
            }
            let mut pending = vec![child.id()];
            while let Some(id) = pending.pop() {
                let node = ast.node_view(id).ok_or_else(invalid)?;
                if matches!(
                    node.kind(),
                    SurfaceNodeKind::ProofBlock
                        | SurfaceNodeKind::CorrectnessCondition
                        | SurfaceNodeKind::CoherenceCondition
                ) {
                    continue;
                }
                if matches!(
                    node.kind(),
                    SurfaceNodeKind::TermReference
                        | SurfaceNodeKind::PredicateHead
                        | SurfaceNodeKind::AttributeRef
                        | SurfaceNodeKind::TypeHead
                ) && occurrences.insert(id, owner).is_some()
                {
                    return Err(invalid());
                }
                pending.extend(node.children().iter().rev().copied());
            }
        }
    }
    let mut dependencies = crate::env::DeclarationDependencyIndex::new();
    for (&id, reference) in selected {
        let owner = occurrences.get(&id).ok_or_else(invalid)?;
        let node = ast.node_view(id).ok_or_else(invalid)?;
        if reference.import().is_some() || reference.range() != node.range() {
            return Err(invalid());
        }
        let target = canonical(reference.symbol())?;
        let entry = symbols.symbols().get(&target).ok_or_else(invalid)?;
        let valid_kind = match node.kind() {
            SurfaceNodeKind::TermReference => {
                matches!(entry.kind(), SymbolKind::Functor | SymbolKind::Algorithm)
            }
            SurfaceNodeKind::PredicateHead => entry.kind() == SymbolKind::Predicate,
            SurfaceNodeKind::AttributeRef => entry.kind() == SymbolKind::Attribute,
            SurfaceNodeKind::TypeHead => {
                matches!(entry.kind(), SymbolKind::Mode | SymbolKind::Structure)
            }
            _ => false,
        };
        if !valid_kind {
            return Err(invalid());
        }
        dependencies.insert(
            crate::env::DependencyEndpoint::Symbol(canonical(owner.symbol())?),
            crate::env::DependencyEndpoint::Symbol(target),
            crate::env::DeclarationDependencyKind::DefiniensMention,
            SourceAnchor::Range(node.range()),
            owner.contribution(),
        );
    }
    Ok(dependencies)
}

/// Original declaration nodes and call sites, retaining the owner's opaque signature.
#[derive(Debug)]
pub struct SourceAlgorithmInventory<'a> {
    owner: &'a SymbolEntry,
    definition_block: SurfaceNodeId,
    declaration: SurfaceNodeId,
    header: Vec<SurfaceNodeId>,
    body: SurfaceNodeId,
    calls: Vec<SourceAlgorithmCallSite>,
}

impl<'a> SourceAlgorithmInventory<'a> {
    pub const fn owner(&self) -> &'a SymbolEntry {
        self.owner
    }
    pub const fn definition_block(&self) -> SurfaceNodeId {
        self.definition_block
    }
    pub const fn declaration(&self) -> SurfaceNodeId {
        self.declaration
    }
    pub fn header(&self) -> &[SurfaceNodeId] {
        &self.header
    }
    pub const fn body(&self) -> SurfaceNodeId {
        self.body
    }
    pub fn calls(&self) -> &[SourceAlgorithmCallSite] {
        &self.calls
    }
}

/// A structural application; its callee is syntax, never a selected symbol.
#[derive(Debug)]
pub struct SourceAlgorithmCallSite {
    region: SurfaceNodeId,
    application: SurfaceNodeId,
    callee: SurfaceNodeId,
    arguments: Vec<SurfaceNodeId>,
}

impl SourceAlgorithmCallSite {
    pub const fn region(&self) -> SurfaceNodeId {
        self.region
    }
    pub const fn application(&self) -> SurfaceNodeId {
        self.application
    }
    pub const fn callee(&self) -> SurfaceNodeId {
        self.callee
    }
    pub fn arguments(&self) -> &[SurfaceNodeId] {
        &self.arguments
    }
}

/// Authenticates source structure and inventories every algorithm application.
///
/// Node ids and ranges belong to `source`. Header regions are direct declaration
/// children other than the body and punctuation tokens. Calls use structural
/// preorder, including nested applications and repeated argument occurrences.
/// A reserved bracket application retains its opening `[` token as its callee.
/// This establishes neither call targets nor recursion or verification results.
/// Callers own physical source currentness: body edits can preserve the symbol
/// environment, and reconstruction cannot authenticate the current raw text.
pub fn source_algorithm_call_inventory<'a>(
    source: &SurfaceResolvedArena,
    symbols: &'a SymbolEnv,
) -> Result<Vec<SourceAlgorithmInventory<'a>>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let invalid = || "invalid source algorithm call inventory".to_owned();
    let mut parents = BTreeMap::new();
    for node in ast.node_views() {
        let range = node.range();
        if range.source_id != ast.source_id || range.start > range.end {
            return Err(invalid());
        }
        let mut previous_end = range.start;
        for &child in node.children() {
            let child_node = ast.node_view(child).ok_or_else(invalid)?;
            let child_range = child_node.range();
            if child_range.source_id != range.source_id
                || child_range.start < range.start
                || child_range.end > range.end
            {
                return Err(invalid());
            }
            // Roots expose a flat token overlay alongside their structural tree.
            if matches!(node.kind(), SurfaceNodeKind::Root)
                && matches!(child_node.kind(), SurfaceNodeKind::Token(_))
            {
                continue;
            }
            if child_range.start < previous_end || parents.insert(child, node.id()).is_some() {
                return Err(invalid());
            }
            previous_end = child_range.end;
        }
    }
    if let Some(root) = ast.root() {
        if parents.contains_key(&root) || parents.len().checked_add(1) != Some(ast.nodes().len()) {
            return Err(invalid());
        }
    } else if !ast.nodes().is_empty() {
        return Err(invalid());
    }
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let token_is = |id, text: &str| {
        ast.node_view(id)
            .and_then(SurfaceNodeView::as_token)
            .is_some_and(|token| {
                token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == text
            })
    };
    let mut inventory = Vec::new();
    let mut owners = BTreeSet::new();
    for shell in shells.declarations() {
        if shell.kind() != DeclarationShellKind::AlgorithmDefinition {
            continue;
        }
        let block = shells
            .declaration(shell.parent().ok_or_else(invalid)?)
            .filter(|parent| parent.kind() == DeclarationShellKind::DefinitionBlock)
            .ok_or_else(invalid)?;
        let mut ancestor = shell.node_id();
        while ancestor != block.node_id() {
            ancestor = *parents.get(&ancestor).ok_or_else(invalid)?;
        }
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut matching = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Algorithm && entry.origin() == &origin);
        let owner = matching.next().ok_or_else(invalid)?;
        if matching.next().is_some() || !owners.insert(owner.symbol()) {
            return Err(invalid());
        }
        let declaration = ast.node_view(shell.node_id()).ok_or_else(invalid)?;
        let mut body = None;
        let mut header = Vec::new();
        for &child in declaration.children() {
            let node = ast.node_view(child).ok_or_else(invalid)?;
            if matches!(node.kind(), SurfaceNodeKind::AlgorithmBody) {
                if body.replace(child).is_some() {
                    return Err(invalid());
                }
            } else if !matches!(node.kind(), SurfaceNodeKind::Token(token) if token.kind == SurfaceTokenKind::ReservedSymbol)
            {
                header.push(child);
            }
        }
        let body = body.ok_or_else(invalid)?;
        let mut calls = Vec::new();
        for region in header.iter().copied().chain(std::iter::once(body)) {
            let mut pending = vec![region];
            while let Some(id) = pending.pop() {
                let node = ast.node_view(id).ok_or_else(invalid)?;
                if matches!(node.kind(), SurfaceNodeKind::ApplicationTerm) {
                    let children = node.children();
                    let (&callee, rest) = children.split_first().ok_or_else(invalid)?;
                    let bracket = token_is(callee, "[");
                    let arguments =
                        if bracket && rest.last().is_some_and(|&id| token_is(id, "]")) {
                            Some(&rest[..rest.len() - 1])
                        } else if ast.node_view(callee).is_some_and(|node| {
                            matches!(node.kind(), SurfaceNodeKind::TermReference)
                        }) && rest.first().is_some_and(|&id| token_is(id, "("))
                            && rest.last().is_some_and(|&id| token_is(id, ")"))
                        {
                            Some(&rest[1..rest.len() - 1])
                        } else {
                            None
                        }
                        .ok_or_else(invalid)?;
                    let mut arguments_out = Vec::new();
                    for (index, &argument) in arguments.iter().enumerate() {
                        if index % 2 == 1 {
                            if !token_is(argument, ",") {
                                return Err(invalid());
                            }
                        } else if ast.node_view(argument).is_some_and(|node| {
                            matches!(
                                node.kind(),
                                SurfaceNodeKind::TermExpression
                                    | SurfaceNodeKind::FormulaExpression
                            )
                        }) {
                            arguments_out.push(argument);
                        } else {
                            return Err(invalid());
                        }
                    }
                    if (!arguments.is_empty() && arguments.len() % 2 == 0)
                        || (bracket && arguments.is_empty())
                    {
                        return Err(invalid());
                    }
                    calls.push(SourceAlgorithmCallSite {
                        region,
                        application: id,
                        callee,
                        arguments: arguments_out,
                    });
                }
                pending.extend(node.children().iter().rev().copied());
            }
        }
        inventory.push(SourceAlgorithmInventory {
            owner,
            definition_block: block.node_id(),
            declaration: shell.node_id(),
            header,
            body,
            calls,
        });
    }
    if symbols
        .symbols()
        .iter()
        .any(|entry| entry.kind() == SymbolKind::Algorithm && !owners.contains(entry.symbol()))
    {
        return Err(invalid());
    }
    Ok(inventory)
}

/// Applications in inventory order, with the caller, direct region kind,
/// application, callee and written arguments in original snapshot bytes.
/// The caller's origin identifies the source. A bracket callee is its opening token.
/// Unresolved means no target was selected, even for a known spelling.
// Rationale: keep the projection local to this query without a second public inventory.
#[allow(clippy::type_complexity)]
pub fn source_algorithm_call_navigation<'a>(
    source: &'a SurfaceResolvedArena,
    symbols: &'a SymbolEnv,
) -> Result<
    Vec<(
        &'a SymbolEntry,
        &'a SurfaceNodeKind,
        LoadedToOriginalRange,
        LoadedToOriginalRange,
        Vec<LoadedToOriginalRange>,
        crate::resolved_ast::NodeResolutionState,
    )>,
    String,
> {
    let context = source.source_context().ok_or("missing source context")?;
    let node = |id| {
        source
            .resolved_node_for(id)
            .and_then(|id| source.arena().node(id))
            .ok_or("missing algorithm call node")
    };
    let original = |id| {
        let SourceAnchor::Range(range) = node(id)?.origin().anchor() else {
            return Err("missing algorithm call range".to_owned());
        };
        let loaded = mizar_session::TextRange {
            start: range.start,
            end: range.end,
        };
        match &context.loading_map {
            Some(map) => map
                .original_range_for_loaded(range.source_id, loaded)
                .map_err(|error| format!("{error:?}")),
            None => Ok(LoadedToOriginalRange {
                original: loaded,
                kind: mizar_session::LoadedToOriginalRangeKind::Exact,
            }),
        }
    };
    let mut rows = Vec::new();
    for algorithm in source_algorithm_call_inventory(source, symbols)? {
        for call in algorithm.calls() {
            rows.push((
                algorithm.owner(),
                node(call.region())?.kind(),
                original(call.application())?,
                original(call.callee())?,
                call.arguments()
                    .iter()
                    .copied()
                    .map(original)
                    .collect::<Result<_, _>>()?,
                crate::resolved_ast::NodeResolutionState::Unresolved,
            ));
        }
    }
    Ok(rows)
}

/// Returns complete same-block recursive groups from explicitly selected body calls.
/// Missing selections return `None`; every supplied association is still validated.
/// Members and groups retain source order, and logical definiens create no edges.
pub fn source_algorithm_recursive_groups<'a>(
    source: &SurfaceResolvedArena,
    symbols: &'a SymbolEnv,
    selected: &BTreeMap<SurfaceNodeId, SymbolRef>,
    originals: &BTreeMap<SurfaceNodeId, SymbolRef>,
) -> Result<Option<Vec<Vec<&'a SymbolEntry>>>, String> {
    let inventory = source_algorithm_call_inventory(source, symbols)?;
    source_definiens_dependencies(source, symbols, &BTreeMap::new(), originals)?;
    let ast = validated_source_symbol_ast(source, symbols)?;
    let invalid = || "invalid source algorithm recursive-group association".to_owned();
    // The definiens producer authenticates relation sites, targets and chains.
    // Recover their symbol identities from those authenticated declaration ranges.
    let mut relations = BTreeMap::new();
    for reference in originals.values() {
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.origin().anchor() == &SourceAnchor::Range(reference.range()));
        let entry = entries.next().ok_or_else(invalid)?;
        if entries.next().is_some() {
            return Err(invalid());
        }
        relations.insert(entry.symbol(), reference.symbol());
    }
    let canonical = |start: &SymbolId| -> Result<&'a SymbolEntry, String> {
        let mut entry = symbols.symbols().get(start).ok_or_else(invalid)?;
        while matches!(entry.kind(), SymbolKind::Synonym | SymbolKind::Redefinition) {
            let target = relations.get(entry.symbol()).ok_or_else(invalid)?;
            entry = symbols.symbols().get(target).ok_or_else(invalid)?;
        }
        if !matches!(entry.kind(), SymbolKind::Functor | SymbolKind::Algorithm) {
            return Err(invalid());
        }
        Ok(entry)
    };
    let mut sites = BTreeMap::new();
    let mut owners = BTreeMap::new();
    for (index, algorithm) in inventory.iter().enumerate() {
        owners.insert(algorithm.owner().symbol(), index);
        for call in algorithm.calls() {
            if call.region() == algorithm.body() {
                sites.insert(call.application(), index);
            }
        }
    }
    let mut edges = vec![BTreeSet::new(); inventory.len()];
    for (id, reference) in selected {
        let &owner = sites.get(id).ok_or_else(invalid)?;
        let node = ast.node_view(*id).ok_or_else(invalid)?;
        if reference.import().is_some() || reference.range() != node.range() {
            return Err(invalid());
        }
        let target = canonical(reference.symbol())?;
        if let Some(&target) = owners.get(target.symbol())
            && inventory[owner].definition_block() == inventory[target].definition_block()
        {
            edges[owner].insert(target);
        }
    }
    if selected.len() != sites.len() {
        return Ok(None);
    }
    let reachable: Vec<_> = (0..inventory.len())
        .map(|start| {
            let mut reached = BTreeSet::new();
            let mut pending = vec![start];
            while let Some(node) = pending.pop() {
                if reached.insert(node) {
                    pending.extend(edges[node].iter().copied());
                }
            }
            reached
        })
        .collect();
    let mut grouped = BTreeSet::new();
    let mut groups = Vec::new();
    for start in 0..inventory.len() {
        if grouped.contains(&start) {
            continue;
        }
        let members: Vec<_> = (start..inventory.len())
            .filter(|&other| reachable[start].contains(&other) && reachable[other].contains(&start))
            .collect();
        if members.len() > 1 || edges[start].contains(&start) {
            grouped.extend(members.iter().copied());
            groups.push(
                members
                    .into_iter()
                    .map(|index| inventory[index].owner())
                    .collect(),
            );
        }
    }
    Ok(Some(groups))
}

pub(crate) fn is_statement_wrapper(kind: &SurfaceNodeKind) -> bool {
    matches!(
        kind,
        SurfaceNodeKind::AnnotatedStatement | SurfaceNodeKind::AnnotatedAlgorithmStatement
    )
}

pub(crate) fn is_loop_binding_scope(kind: &SurfaceNodeKind) -> bool {
    matches!(
        kind,
        SurfaceNodeKind::LoopInvariantClause
            | SurfaceNodeKind::LoopDecreasingClause
            | SurfaceNodeKind::AlgorithmStatementList
    )
}

/// Returns authenticated inventory and conservative header/body scope candidates.
/// Empty rows include unsupported syntax and never establish a selected target.
// Rationale: preserve the existing inventory and borrowed entries without a wrapper.
#[allow(clippy::type_complexity)]
pub fn source_algorithm_call_candidates<'a>(
    source: &SurfaceResolvedArena,
    symbols: &'a SymbolEnv,
) -> Result<
    (
        Vec<SourceAlgorithmInventory<'a>>,
        BTreeMap<SurfaceNodeId, Vec<&'a SymbolEntry>>,
    ),
    String,
> {
    let inventory = source_algorithm_call_inventory(source, symbols)?;
    let ast = validated_source_symbol_ast(source, symbols)?;
    let invalid = || "invalid source algorithm call candidates".to_owned();
    let subtree = |root| {
        let mut pending = vec![root];
        let mut nodes = Vec::new();
        while let Some(id) = pending.pop() {
            let node = ast.node_view(id).ok_or_else(invalid)?;
            pending.extend(node.children().iter().rev().copied());
            nodes.push(node);
        }
        Ok::<_, String>(nodes)
    };
    let binding_names = |root| {
        let node = ast.node_view(root).ok_or_else(invalid)?;
        Ok::<_, String>(
            node.children()
                .iter()
                .filter_map(|id| ast.node_view(*id).and_then(SurfaceNodeView::as_token))
                .filter_map(|token| {
                    (token.kind == SurfaceTokenKind::Identifier).then_some(token.text.as_ref())
                })
                .collect::<BTreeSet<_>>(),
        )
    };
    let mut reserved = BTreeSet::new();
    for node in ast
        .node_views()
        .filter(|node| matches!(node.kind(), SurfaceNodeKind::ReserveSegment))
    {
        reserved.extend(binding_names(node.id())?);
    }
    let mut import_aliases = BTreeSet::new();
    for node in ast.node_views().filter(|node| {
        matches!(
            node.kind(),
            SurfaceNodeKind::ImportAliasDecl | SurfaceNodeKind::ModuleBranchImport
        )
    }) {
        if matches!(node.kind(), SurfaceNodeKind::ModuleBranchImport) {
            for segment in node
                .child_views()
                .filter(|child| matches!(child.kind(), SurfaceNodeKind::PathSegment))
            {
                import_aliases.extend(
                    subtree(segment.id())?
                        .into_iter()
                        .filter_map(SurfaceNodeView::as_token)
                        .map(|token| token.text.as_ref()),
                );
            }
            continue;
        }
        let tokens: Vec<_> = subtree(node.id())?
            .into_iter()
            .filter_map(SurfaceNodeView::as_token)
            .collect();
        if let Some(alias) = tokens
            .last()
            .filter(|token| token.kind == SurfaceTokenKind::Identifier)
        {
            import_aliases.insert(alias.text.as_ref());
        }
    }
    let mut declarations = Vec::new();
    for entry in symbols.symbols().iter() {
        let SourceAnchor::Range(range) = entry.origin().anchor() else {
            return Err(invalid());
        };
        if range.source_id != ast.source_id {
            return Err(invalid());
        }
        let spelling = if entry.kind() == SymbolKind::Functor {
            let Some(pattern) = ast
                .node_views()
                .find(|node| node.range() == *range)
                .and_then(|node| first_child_matching(node, is_functor_pattern))
            else {
                continue;
            };
            let parts: Vec<_> = pattern
                .child_views()
                .filter(|node| !matches!(node.kind(), SurfaceNodeKind::TemplateLoci))
                .collect();
            let [head, open, .., close] = parts.as_slice() else {
                continue;
            };
            let Some(head) = head.as_token() else {
                continue;
            };
            if !matches!(
                head.kind,
                SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
            ) || !open.as_token().is_some_and(|t| {
                t.kind == SurfaceTokenKind::ReservedSymbol && t.text.as_ref() == "("
            }) || !close.as_token().is_some_and(|t| {
                t.kind == SurfaceTokenKind::ReservedSymbol && t.text.as_ref() == ")"
            }) {
                continue;
            }
            head.text.as_ref()
        } else {
            entry.primary_spelling()
        };
        declarations.push((*range, entry, spelling));
    }
    declarations.sort_by_key(|(range, _, _)| (range.start, range.end));
    let mut candidates = BTreeMap::new();
    for owner in &inventory {
        for call in &owner.calls {
            candidates.insert(call.application, Vec::new());
        }
        let mut excluded = reserved.clone();
        for node in subtree(owner.declaration)? {
            if matches!(node.kind(), SurfaceNodeKind::AlgorithmParameters) {
                excluded.extend(binding_names(node.id())?);
            }
        }
        let mut supported = true;
        let mut context = owner.definition_block;
        while let Some(parent) = ast
            .node_views()
            .find(|node| node.children().contains(&context))
        {
            supported &= matches!(
                parent.kind(),
                SurfaceNodeKind::Root
                    | SurfaceNodeKind::CompilationUnit
                    | SurfaceNodeKind::ItemList
                    | SurfaceNodeKind::VisibleItem
            );
            context = parent.id();
        }
        let block = ast.node_view(owner.definition_block).ok_or_else(invalid)?;
        let mut pending = block.children().to_vec();
        while let Some(id) = pending.pop() {
            let node = ast.node_view(id).ok_or_else(invalid)?;
            match node.kind() {
                SurfaceNodeKind::TemplateParameter => {
                    excluded.extend(binding_names(node.id())?);
                    excluded.extend(
                        node.child_views()
                            .filter_map(SurfaceNodeView::as_token)
                            .filter(|token| token.kind == SurfaceTokenKind::UserSymbol)
                            .map(|token| token.text.as_ref()),
                    );
                    supported &= !node
                        .child_views()
                        .any(|child| matches!(child.kind(), SurfaceNodeKind::QualifiedSymbol));
                }
                SurfaceNodeKind::DefinitionParameter => {
                    for child in node.child_views().filter(|child| {
                        matches!(child.kind(), SurfaceNodeKind::QualifiedVariableSegment)
                    }) {
                        excluded.extend(binding_names(child.id())?);
                    }
                }
                SurfaceNodeKind::VisibleItem => pending.extend(node.children()),
                SurfaceNodeKind::Token(_)
                | SurfaceNodeKind::AlgorithmDefinition
                | SurfaceNodeKind::FunctorDefinition
                | SurfaceNodeKind::PredicateDefinition
                | SurfaceNodeKind::ModeDefinition
                | SurfaceNodeKind::AttributeDefinition
                | SurfaceNodeKind::StructureDefinition
                | SurfaceNodeKind::NotationAlias
                | SurfaceNodeKind::OperatorDeclaration
                | SurfaceNodeKind::CorrectnessCondition => {}
                _ => supported = false,
            }
        }
        let mut locals = Vec::new();
        let mut patterns = Vec::new();
        let mut captures = Vec::new();
        let mut capture_groups = Vec::new();
        if !supported {
            continue;
        }
        let mut unsupported_regions = BTreeSet::new();
        for node in subtree(owner.declaration)? {
            let mut supported = true;
            match node.kind() {
                SurfaceNodeKind::LetStatement
                | SurfaceNodeKind::GivenStatement
                | SurfaceNodeKind::ConsiderStatement
                | SurfaceNodeKind::Equating
                | SurfaceNodeKind::ReconsiderItem
                | SurfaceNodeKind::Witness
                | SurfaceNodeKind::InlineFunctorDefinition
                | SurfaceNodeKind::InlinePredicateDefinition => {
                    let mut parent = node;
                    let boundary = loop {
                        let Some(next) = ast
                            .node_views()
                            .find(|candidate| candidate.children().contains(&parent.id()))
                        else {
                            supported = false;
                            break None;
                        };
                        parent = next;
                        if matches!(
                            parent.kind(),
                            SurfaceNodeKind::ProofBlock
                                | SurfaceNodeKind::NowStatement
                                | SurfaceNodeKind::HerebyStatement
                                | SurfaceNodeKind::CaseItem
                                | SurfaceNodeKind::SupposeItem
                        ) {
                            break Some(parent.range());
                        }
                    };
                    if let Some(mut range) = boundary {
                        if matches!(
                            node.kind(),
                            SurfaceNodeKind::LetStatement
                                | SurfaceNodeKind::GivenStatement
                                | SurfaceNodeKind::ConsiderStatement
                        ) {
                            for segment in node.child_views().filter(|child| {
                                matches!(child.kind(), SurfaceNodeKind::QualifiedVariableSegment)
                            }) {
                                range.start = segment.range().end;
                                locals.push((range, binding_names(segment.id())?));
                            }
                        } else {
                            // Equating/witness RHSs use the incoming environment.
                            range.start = if matches!(
                                node.kind(),
                                SurfaceNodeKind::InlineFunctorDefinition
                                    | SurfaceNodeKind::InlinePredicateDefinition
                            ) {
                                node.range().start
                            } else {
                                node.range().end
                            };
                            locals.push((range, binding_names(node.id())?));
                        }
                        if matches!(
                            node.kind(),
                            SurfaceNodeKind::InlineFunctorDefinition
                                | SurfaceNodeKind::InlinePredicateDefinition
                        ) {
                            for parameter in node.child_views().filter(|child| {
                                matches!(child.kind(), SurfaceNodeKind::TypedParameter)
                            }) {
                                let mut range = node.range();
                                range.start = parameter.range().end;
                                locals.push((range, binding_names(parameter.id())?));
                            }
                        }
                    }
                }
                SurfaceNodeKind::ForRangeStatement | SurfaceNodeKind::ForCollectionStatement => {
                    let names = binding_names(node.id())?;
                    for child in node
                        .child_views()
                        .filter(|child| is_loop_binding_scope(child.kind()))
                    {
                        locals.push((child.range(), names.clone()));
                    }
                }
                SurfaceNodeKind::QuantifiedFormula(_) | SurfaceNodeKind::SetComprehension => {
                    let mut names = BTreeSet::new();
                    for segment in node.child_views().filter(|child| {
                        matches!(
                            child.kind(),
                            SurfaceNodeKind::QuantifierVariableSegment
                                | SurfaceNodeKind::ComprehensionVariableSegment
                        )
                    }) {
                        names.extend(binding_names(segment.id())?);
                    }
                    for child in node.child_views().filter(|child| {
                        child.as_token().is_none()
                            && !matches!(
                                child.kind(),
                                SurfaceNodeKind::QuantifierVariableSegment
                                    | SurfaceNodeKind::ComprehensionVariableSegment
                            )
                    }) {
                        locals.push((child.range(), names.clone()));
                    }
                }
                SurfaceNodeKind::MatchCase => {
                    let mut children = node
                        .child_views()
                        .filter(|child| child.as_token().is_none());
                    let pattern = children.next().ok_or_else(invalid)?;
                    let branch = children.next().ok_or_else(invalid)?.range();
                    patterns.push(pattern.range());
                    let mut names = BTreeSet::new();
                    for part in subtree(pattern.id())? {
                        if matches!(part.kind(), SurfaceNodeKind::BinderExpression) {
                            let group: Vec<_> = part
                                .child_views()
                                .filter_map(SurfaceNodeView::as_token)
                                .filter(|token| token.kind == SurfaceTokenKind::Identifier)
                                .map(|token| token.text.as_ref())
                                .collect();
                            names.extend(group.iter().copied());
                            capture_groups.push((branch, group));
                        } else if matches!(
                            part.kind(),
                            SurfaceNodeKind::TermReference | SurfaceNodeKind::PredicateHead
                        ) {
                            let tokens: Vec<_> = subtree(part.id())?
                                .into_iter()
                                .filter_map(SurfaceNodeView::as_token)
                                .collect();
                            let [token] = tokens.as_slice() else {
                                supported = false;
                                continue;
                            };
                            let parent = ast
                                .node_views()
                                .find(|parent| parent.children().contains(&part.id()))
                                .ok_or_else(invalid)?;
                            let callable = matches!(part.kind(), SurfaceNodeKind::PredicateHead)
                                || (matches!(parent.kind(), SurfaceNodeKind::ApplicationTerm)
                                    && parent.children().first() == Some(&part.id()));
                            let symbol = callable
                                && declarations.iter().any(|(range, entry, spelling)| {
                                    *spelling == token.text.as_ref()
                                        && range.end <= pattern.range().start
                                        && entry.kind()
                                            == if matches!(
                                                part.kind(),
                                                SurfaceNodeKind::PredicateHead
                                            ) {
                                                SymbolKind::Predicate
                                            } else {
                                                SymbolKind::Functor
                                            }
                                        && !excluded.contains(*spelling)
                                        && !locals.iter().any(|(range, names)| {
                                            range.start <= part.range().start
                                                && part.range().end <= range.end
                                                && names.contains(*spelling)
                                        })
                                });
                            let bare_predicate =
                                matches!(part.kind(), SurfaceNodeKind::PredicateHead)
                                    && parent.child_views().all(|child| {
                                        child.id() == part.id() || child.as_token().is_some()
                                    });
                            if !symbol
                                && (!callable || bare_predicate)
                                && token.kind == SurfaceTokenKind::Identifier
                            {
                                names.insert(token.text.as_ref());
                            } else if !symbol {
                                supported = false;
                            }
                        } else if !matches!(
                            part.kind(),
                            SurfaceNodeKind::Token(_)
                                | SurfaceNodeKind::TermExpression
                                | SurfaceNodeKind::NumeralTerm
                                | SurfaceNodeKind::ParenthesizedTerm
                                | SurfaceNodeKind::ApplicationTerm
                                | SurfaceNodeKind::FormulaExpression
                                | SurfaceNodeKind::BuiltinPredicateApplication
                                | SurfaceNodeKind::PredicateApplication
                                | SurfaceNodeKind::PredicateSegment
                                | SurfaceNodeKind::QualifiedSymbol
                                | SurfaceNodeKind::PathSegment
                                | SurfaceNodeKind::BinaryFormula(_)
                                | SurfaceNodeKind::PrefixFormula(_)
                                | SurfaceNodeKind::ParenthesizedFormula
                                | SurfaceNodeKind::FormulaConstant(_)
                        ) {
                            supported = false;
                        }
                    }
                    locals.push((branch, names.clone()));
                    captures.push((branch, names));
                }
                SurfaceNodeKind::BinderExpression
                    if !patterns.iter().any(|range| {
                        range.start <= node.range().start && node.range().end <= range.end
                    }) =>
                {
                    let names = binding_names(node.id())?;
                    let group: Vec<_> = node
                        .child_views()
                        .filter_map(SurfaceNodeView::as_token)
                        .filter(|token| token.kind == SurfaceTokenKind::Identifier)
                        .map(|token| token.text.as_ref())
                        .collect();
                    let mut active = captures.iter().filter(|(range, captures)| {
                        range.start <= node.range().start
                            && node.range().end <= range.end
                            && !names.is_disjoint(captures)
                    });
                    if let Some((branch, _)) = active.next() {
                        supported &= active.next().is_none()
                            && capture_groups
                                .iter()
                                .any(|(range, captured)| range == branch && *captured == group)
                            && !locals.iter().any(|(range, shadow)| {
                                range != branch
                                    && branch.start <= range.start
                                    && range.start <= node.range().start
                                    && node.range().end <= range.end
                                    && !names.is_disjoint(shadow)
                            });
                    }
                    if let Some(body) = node.child_views().last() {
                        locals.push((body.range(), names));
                    }
                }
                _ => {}
            }
            if matches!(node.kind(), SurfaceNodeKind::AlgorithmStatementList) {
                for mut declaration in node.child_views() {
                    while is_statement_wrapper(declaration.kind()) {
                        declaration = declaration.child_views().last().ok_or_else(invalid)?;
                    }
                    if !matches!(declaration.kind(), SurfaceNodeKind::VariableDeclaration) {
                        continue;
                    }
                    for binding in declaration
                        .child_views()
                        .filter(|child| matches!(child.kind(), SurfaceNodeKind::VariableBinding))
                    {
                        let mut range = node.range();
                        // Initializers precede their own binding end; shared tails follow all bindings.
                        range.start = binding.range().end;
                        locals.push((range, binding_names(binding.id())?));
                    }
                }
            }
            supported &= matches!(
                node.kind(),
                SurfaceNodeKind::Token(_)
                    | SurfaceNodeKind::AlgorithmDefinition
                    | SurfaceNodeKind::AlgorithmParameters
                    | SurfaceNodeKind::AlgorithmTerminationClause
                    | SurfaceNodeKind::AlgorithmRequiresClause
                    | SurfaceNodeKind::AlgorithmEnsuresClause
                    | SurfaceNodeKind::AlgorithmDecreasingClause
                    | SurfaceNodeKind::TermList
                    | SurfaceNodeKind::TemplateLoci
                    | SurfaceNodeKind::TemplateLocus
                    | SurfaceNodeKind::TemplateArguments
                    | SurfaceNodeKind::TemplateArgument
                    | SurfaceNodeKind::AlgorithmBody
                    | SurfaceNodeKind::AlgorithmStatementList
                    | SurfaceNodeKind::VariableDeclaration
                    | SurfaceNodeKind::VariableBinding
                    | SurfaceNodeKind::AssignmentStatement
                    | SurfaceNodeKind::Lvalue
                    | SurfaceNodeKind::AssertStatement
                    | SurfaceNodeKind::JustificationClause
                    | SurfaceNodeKind::ReferenceList
                    | SurfaceNodeKind::Reference
                    | SurfaceNodeKind::QualifiedReference
                    | SurfaceNodeKind::GroupedReference
                    | SurfaceNodeKind::GroupedReferenceItem
                    | SurfaceNodeKind::BulkReference
                    | SurfaceNodeKind::ComputationJustification
                    | SurfaceNodeKind::ComputationOption
                    | SurfaceNodeKind::IterativeEqualityStatement
                    | SurfaceNodeKind::IterativeEqualityStep
                    | SurfaceNodeKind::Annotation
                    | SurfaceNodeKind::LibraryAnnotation
                    | SurfaceNodeKind::AnnotationLabelList
                    | SurfaceNodeKind::AnnotationLabel
                    | SurfaceNodeKind::AnnotationArgumentList
                    | SurfaceNodeKind::AnnotationArgument
                    | SurfaceNodeKind::ProofHintOptionList
                    | SurfaceNodeKind::ProofHintOption
                    | SurfaceNodeKind::StandaloneDiagnosticAnnotation
                    | SurfaceNodeKind::AnnotatedStatement
                    | SurfaceNodeKind::AnnotatedAlgorithmStatement
                    | SurfaceNodeKind::ProofBlock
                    | SurfaceNodeKind::StatementItem
                    | SurfaceNodeKind::LetStatement
                    | SurfaceNodeKind::QualifiedVariableSegment
                    | SurfaceNodeKind::GivenStatement
                    | SurfaceNodeKind::ConsiderStatement
                    | SurfaceNodeKind::SetStatement
                    | SurfaceNodeKind::Equating
                    | SurfaceNodeKind::ReconsiderStatement
                    | SurfaceNodeKind::ReconsiderItem
                    | SurfaceNodeKind::TakeStatement
                    | SurfaceNodeKind::Witness
                    | SurfaceNodeKind::InlineFunctorDefinition
                    | SurfaceNodeKind::InlinePredicateDefinition
                    | SurfaceNodeKind::TypedParameter
                    | SurfaceNodeKind::InlinePredicateApplication
                    | SurfaceNodeKind::NowStatement
                    | SurfaceNodeKind::HerebyStatement
                    | SurfaceNodeKind::CaseReasoningStatement
                    | SurfaceNodeKind::CaseItem
                    | SurfaceNodeKind::SupposeItem
                    | SurfaceNodeKind::AssumptionStatement
                    | SurfaceNodeKind::CompactStatement
                    | SurfaceNodeKind::ConclusionStatement
                    | SurfaceNodeKind::ThenStatement
                    | SurfaceNodeKind::Proposition
                    | SurfaceNodeKind::ConditionList
                    | SurfaceNodeKind::ReturnStatement
                    | SurfaceNodeKind::IfStatement
                    | SurfaceNodeKind::WhileStatement
                    | SurfaceNodeKind::BreakStatement
                    | SurfaceNodeKind::ContinueStatement
                    | SurfaceNodeKind::FailStatement
                    | SurfaceNodeKind::ForRangeStatement
                    | SurfaceNodeKind::ForCollectionStatement
                    | SurfaceNodeKind::MatchStatement
                    | SurfaceNodeKind::MatchCase
                    | SurfaceNodeKind::MatchEnding
                    | SurfaceNodeKind::SnapshotStatement
                    | SurfaceNodeKind::LoopInvariantClause
                    | SurfaceNodeKind::LoopDecreasingClause
                    | SurfaceNodeKind::TermExpression
                    | SurfaceNodeKind::TermReference
                    | SurfaceNodeKind::NumeralTerm
                    | SurfaceNodeKind::ItTerm
                    | SurfaceNodeKind::ParenthesizedTerm
                    | SurfaceNodeKind::ApplicationTerm
                    | SurfaceNodeKind::SetEnumeration
                    | SurfaceNodeKind::SetComprehension
                    | SurfaceNodeKind::ComprehensionVariableSegment
                    | SurfaceNodeKind::BinderExpression
                    | SurfaceNodeKind::QuaExpression
                    | SurfaceNodeKind::ChoiceTerm
                    | SurfaceNodeKind::InfixExpression(_)
                    | SurfaceNodeKind::PrefixExpression(_)
                    | SurfaceNodeKind::PostfixExpression(_)
                    | SurfaceNodeKind::FormulaExpression
                    | SurfaceNodeKind::BuiltinPredicateApplication
                    | SurfaceNodeKind::PredicateApplication
                    | SurfaceNodeKind::PredicateSegment
                    | SurfaceNodeKind::PredicateHead
                    | SurfaceNodeKind::PrefixFormula(_)
                    | SurfaceNodeKind::BinaryFormula(_)
                    | SurfaceNodeKind::ParenthesizedFormula
                    | SurfaceNodeKind::FormulaConstant(_)
                    | SurfaceNodeKind::QuantifiedFormula(_)
                    | SurfaceNodeKind::QuantifierVariableSegment
                    | SurfaceNodeKind::IsAssertion
                    | SurfaceNodeKind::AttributeTestChain
                    | SurfaceNodeKind::TypeExpression
                    | SurfaceNodeKind::TypeHead
                    | SurfaceNodeKind::TypeArguments
                    | SurfaceNodeKind::AttributeChain
                    | SurfaceNodeKind::AttributeRef
                    | SurfaceNodeKind::QualifiedSymbol
                    | SurfaceNodeKind::NamespacePath
                    | SurfaceNodeKind::ModulePath
                    | SurfaceNodeKind::PathSegment
                    | SurfaceNodeKind::RelativePrefix
            );
            if !supported {
                for region in owner
                    .header
                    .iter()
                    .copied()
                    .chain(std::iter::once(owner.body))
                {
                    let range = ast.node_view(region).ok_or_else(invalid)?.range();
                    if range.start <= node.range().start && node.range().end <= range.end {
                        unsupported_regions.insert(region);
                    }
                }
            }
        }
        for call in &owner.calls {
            if unsupported_regions.contains(&call.region) {
                continue;
            }
            let callee = ast.node_view(call.callee).ok_or_else(invalid)?;
            let call_range = ast.node_view(call.application).ok_or_else(invalid)?.range();
            let shadowed = |spelling: &str| {
                excluded.contains(spelling)
                    || locals.iter().any(|(range, names)| {
                        range.start <= call_range.start
                            && call_range.end <= range.end
                            && names.contains(spelling)
                    })
            };
            let spelling = {
                if !matches!(callee.kind(), SurfaceNodeKind::TermReference) {
                    continue;
                }
                let mut tokens = Vec::new();
                for head in callee
                    .child_views()
                    .filter(|child| !matches!(child.kind(), SurfaceNodeKind::TemplateArguments))
                {
                    tokens.extend(
                        subtree(head.id())?
                            .into_iter()
                            .filter_map(SurfaceNodeView::as_token),
                    );
                }
                if tokens.is_empty()
                    || tokens.iter().enumerate().any(|(index, token)| {
                        if index % 2 == 0 {
                            !matches!(
                                token.kind,
                                SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
                            )
                        } else {
                            token.kind != SurfaceTokenKind::ReservedSymbol
                                || token.text.as_ref() != "."
                        }
                    })
                    || tokens.len() % 2 == 0
                {
                    continue;
                }
                if tokens.len() > 1 {
                    let namespace = tokens[..tokens.len() - 2]
                        .iter()
                        .map(|token| token.text.as_ref())
                        .collect::<String>();
                    if namespace != source.module().path().as_str()
                        || shadowed(tokens[0].text.as_ref())
                        || import_aliases.contains(tokens[0].text.as_ref())
                    {
                        continue;
                    }
                }
                let spelling = tokens.last().ok_or_else(invalid)?.text.as_ref();
                if tokens.len() == 1 && shadowed(spelling) {
                    continue;
                }
                spelling
            };
            let position = call_range.start;
            let matching = declarations
                .iter()
                .filter(|(range, entry, declaration_spelling)| {
                    *declaration_spelling == spelling
                        && (range.end <= position
                            || (call.region == owner.body
                                && inventory.iter().any(|peer| {
                                    peer.definition_block == owner.definition_block
                                        && peer.owner.symbol() == entry.symbol()
                                })))
                })
                .map(|(_, entry, _)| *entry)
                .collect();
            candidates.insert(call.application, matching);
        }
    }
    Ok((inventory, candidates))
}

/// Derives named owner content from the validated structural source arena.
pub fn source_registration_owner_payloads_from_arena(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<BTreeMap<SymbolId, Vec<u8>>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    source_registration_owner_payloads(&ast, source, symbols)
}

/// Derives source-bound named owner content for supported registration declarations.
pub fn source_registration_owner_payloads(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<BTreeMap<SymbolId, Vec<u8>>, String> {
    source
        .validate_against(ast, source.module())
        .map_err(|error| error.to_string())?;
    validated_source_symbol_ast(source, symbols)?;
    let unsupported = || "unsupported source registration owner payload".to_owned();
    let shells = DeclarationShellCollector::new(ast, source.module()).collect();
    let namespace = NamespacePath::new(source.module().path().as_str());
    let projections = SignatureProjectionExtractor::new(ast, &shells, namespace).extract();
    let mut owners = BTreeMap::new();
    let mut labels = BTreeSet::new();
    for shell in shells.declarations() {
        let (kind, symbol_kind, block_kind) = match shell.kind() {
            DeclarationShellKind::AttributeDefinition => (
                1,
                SymbolKind::Attribute,
                DeclarationShellKind::DefinitionBlock,
            ),
            DeclarationShellKind::ExistentialRegistration => (
                2,
                SymbolKind::Registration,
                DeclarationShellKind::RegistrationBlock,
            ),
            _ => continue,
        };
        let parent = shell
            .parent()
            .and_then(|id| shells.declaration(id))
            .ok_or_else(unsupported)?;
        if parent.kind() != block_kind || parent.parent().is_some() {
            return Err(unsupported());
        }
        let view = ast.node_view(shell.node_id()).ok_or_else(unsupported)?;
        let label = label_before_colon(view).ok_or_else(unsupported)?;
        if !labels.insert((kind, label.clone())) {
            return Err(unsupported());
        }
        let mut matching = projections.iter().filter(|projection| {
            projection.shell() == shell.id() && projection.symbol_kind() == symbol_kind
        });
        let projection = matching.next().ok_or_else(unsupported)?;
        if matching.next().is_some() {
            return Err(unsupported());
        }
        if symbol_kind == SymbolKind::Attribute {
            let pattern =
                first_child_matching(view, is_attribute_pattern).ok_or_else(unsupported)?;
            let mut constructors = pattern.children().iter().filter_map(|id| {
                ast.node_view(*id)
                    .and_then(SurfaceNodeView::as_token)
                    .filter(|token| {
                        matches!(
                            token.kind,
                            SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
                        )
                    })
            });
            let constructor = constructors.next().ok_or_else(unsupported)?;
            if constructors.next().is_some()
                || constructor.text.as_ref() != projection.primary_spelling()
            {
                return Err(unsupported());
            }
        }
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut entries = symbols.symbols().iter().filter(|entry| {
            entry.origin() == &origin
                && entry.kind() == symbol_kind
                && entry.namespace() == projection.namespace()
                && entry.primary_spelling() == projection.primary_spelling()
        });
        let entry = entries.next().ok_or_else(unsupported)?;
        if entries.next().is_some() {
            return Err(unsupported());
        }
        let mut payload = b"mizar-resolve/source-registration-owner/v1\0".to_vec();
        payload.push(kind);
        for spelling in [
            source.module().package().as_str(),
            source.module().path().as_str(),
            &label,
        ]
        .into_iter()
        .chain((symbol_kind == SymbolKind::Attribute).then_some(projection.primary_spelling()))
        {
            let length = u32::try_from(spelling.len()).map_err(|_| unsupported())?;
            payload.extend_from_slice(&length.to_be_bytes());
            payload.extend_from_slice(spelling.as_bytes());
        }
        if owners.insert(entry.symbol().clone(), payload).is_some() {
            return Err(unsupported());
        }
    }
    if symbols.symbols().iter().any(|entry| {
        matches!(
            entry.kind(),
            SymbolKind::Attribute | SymbolKind::Registration
        ) && !owners.contains_key(entry.symbol())
    }) {
        return Err(unsupported());
    }
    Ok(owners)
}

/// Derives declaration-local syntax content for validated existential registrations.
pub fn source_registration_syntax_payloads_from_arena(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<BTreeMap<SymbolId, Vec<u8>>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let owners = source_registration_owner_payloads(&ast, source, symbols)?;
    let unsupported = || "unsupported source registration syntax payload".to_owned();
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let mut payloads = BTreeMap::new();
    for shell in shells.declarations() {
        if shell.kind() != DeclarationShellKind::ExistentialRegistration {
            continue;
        }
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Registration && entry.origin() == &origin);
        let entry = entries.next().ok_or_else(unsupported)?;
        if entries.next().is_some() {
            return Err(unsupported());
        }
        let owner = owners.get(entry.symbol()).ok_or_else(unsupported)?;
        let mut payload = b"mizar-resolve/source-registration-syntax/v1\0".to_vec();
        let length = u32::try_from(owner.len()).map_err(|_| unsupported())?;
        payload.extend_from_slice(&length.to_be_bytes());
        payload.extend_from_slice(owner);
        let mut pending = vec![shell.node_id()];
        while let Some(id) = pending.pop() {
            let node = ast.node_view(id).ok_or_else(unsupported)?;
            match node.kind() {
                SurfaceNodeKind::Token(token) => {
                    if !matches!(
                        token.kind,
                        SurfaceTokenKind::Identifier
                            | SurfaceTokenKind::ReservedWord
                            | SurfaceTokenKind::ReservedSymbol
                            | SurfaceTokenKind::UserSymbol
                    ) {
                        return Err(unsupported());
                    }
                }
                SurfaceNodeKind::ExistentialRegistration
                | SurfaceNodeKind::TypeExpression
                | SurfaceNodeKind::AttributeChain
                | SurfaceNodeKind::AttributeRef
                | SurfaceNodeKind::QualifiedSymbol
                | SurfaceNodeKind::PathSegment
                | SurfaceNodeKind::TypeHead
                | SurfaceNodeKind::CorrectnessCondition
                | SurfaceNodeKind::ProofBlock
                | SurfaceNodeKind::TakeStatement
                | SurfaceNodeKind::Witness
                | SurfaceNodeKind::TermExpression
                | SurfaceNodeKind::ChoiceTerm
                | SurfaceNodeKind::ConclusionStatement
                | SurfaceNodeKind::Proposition
                | SurfaceNodeKind::FormulaExpression
                | SurfaceNodeKind::IsAssertion
                | SurfaceNodeKind::AttributeTestChain
                | SurfaceNodeKind::JustificationClause
                | SurfaceNodeKind::ReferenceList
                | SurfaceNodeKind::Reference => {}
                _ => return Err(unsupported()),
            }
            payload.extend_from_slice(&(node.syntax_kind() as u16).to_be_bytes());
            if let SurfaceNodeKind::Token(token) = node.kind() {
                payload.extend_from_slice(&(token.kind.syntax_kind() as u16).to_be_bytes());
                let length = u32::try_from(token.text.len()).map_err(|_| unsupported())?;
                payload.extend_from_slice(&length.to_be_bytes());
                payload.extend_from_slice(token.text.as_bytes());
            }
            let count = u32::try_from(node.children().len()).map_err(|_| unsupported())?;
            payload.extend_from_slice(&count.to_be_bytes());
            pending.extend(node.children().iter().rev().copied());
        }
        if payloads.insert(entry.symbol().clone(), payload).is_some() {
            return Err(unsupported());
        }
    }
    if symbols.symbols().iter().any(|entry| {
        entry.kind() == SymbolKind::Registration && !payloads.contains_key(entry.symbol())
    }) {
        return Err(unsupported());
    }
    Ok(payloads)
}

/// Derives declaration-local raw syntax for validated supported algorithm state.
pub fn source_algorithm_state_syntax_payloads_from_arena(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<BTreeMap<SymbolId, Vec<u8>>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let unsupported = || "unsupported source algorithm state syntax payload".to_owned();
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let mut payloads = BTreeMap::new();
    let mut total = 0usize;
    const LIMIT: usize = 32 * 1024 * 1024;
    for shell in shells.declarations() {
        if shell.kind() != DeclarationShellKind::AlgorithmDefinition {
            continue;
        }
        let parent = shells
            .declaration(shell.parent().ok_or_else(unsupported)?)
            .ok_or_else(unsupported)?;
        if parent.kind() != DeclarationShellKind::DefinitionBlock || parent.parent().is_some() {
            return Err(unsupported());
        }
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Algorithm && entry.origin() == &origin);
        let entry = entries.next().ok_or_else(unsupported)?;
        if entries.next().is_some() {
            return Err(unsupported());
        }
        let mut payload = b"mizar-resolve/source-algorithm-syntax/v1\0".to_vec();
        let mut pending = vec![shell.node_id()];
        while let Some(id) = pending.pop() {
            let node = ast.node_view(id).ok_or_else(unsupported)?;
            match node.kind() {
                SurfaceNodeKind::Token(token)
                    if !(token.text.is_empty()
                        || token.kind == SurfaceTokenKind::ReservedWord
                            && token.text.as_ref() == "ghost")
                        && matches!(
                            token.kind,
                            SurfaceTokenKind::Identifier
                                | SurfaceTokenKind::ReservedWord
                                | SurfaceTokenKind::ReservedSymbol
                        ) => {}
                SurfaceNodeKind::AlgorithmDefinition
                | SurfaceNodeKind::AlgorithmTerminationClause
                | SurfaceNodeKind::AlgorithmParameters
                | SurfaceNodeKind::TypeExpression
                | SurfaceNodeKind::TypeHead
                | SurfaceNodeKind::AlgorithmEnsuresClause
                | SurfaceNodeKind::FormulaExpression
                | SurfaceNodeKind::BuiltinPredicateApplication
                | SurfaceNodeKind::TermExpression
                | SurfaceNodeKind::TermReference
                | SurfaceNodeKind::AlgorithmBody
                | SurfaceNodeKind::AlgorithmStatementList
                | SurfaceNodeKind::VariableDeclaration
                | SurfaceNodeKind::VariableBinding
                | SurfaceNodeKind::AssignmentStatement
                | SurfaceNodeKind::Lvalue
                | SurfaceNodeKind::ReturnStatement => {}
                _ => return Err(unsupported()),
            }
            let count = u32::try_from(node.children().len()).map_err(|_| unsupported())?;
            let token_length = if let SurfaceNodeKind::Token(token) = node.kind() {
                Some(u32::try_from(token.text.len()).map_err(|_| unsupported())?)
            } else {
                None
            };
            let record_length = 2usize
                .checked_add(4)
                .and_then(|size| {
                    token_length
                        .map(|length| size.checked_add(6)?.checked_add(length as usize))
                        .unwrap_or(Some(size))
                })
                .ok_or_else(unsupported)?;
            if payload
                .len()
                .checked_add(record_length)
                .filter(|&size| size <= LIMIT)
                .is_none()
            {
                return Err(unsupported());
            }
            payload.extend_from_slice(&(node.syntax_kind() as u16).to_be_bytes());
            if let SurfaceNodeKind::Token(token) = node.kind() {
                payload.extend_from_slice(&(token.kind.syntax_kind() as u16).to_be_bytes());
                payload.extend_from_slice(&token_length.ok_or_else(unsupported)?.to_be_bytes());
                payload.extend_from_slice(token.text.as_bytes());
            }
            payload.extend_from_slice(&count.to_be_bytes());
            pending.extend(node.children().iter().rev().copied());
        }
        total = total
            .checked_add(payload.len())
            .filter(|&size| size <= LIMIT)
            .ok_or_else(unsupported)?;
        if payloads.insert(entry.symbol().clone(), payload).is_some() {
            return Err(unsupported());
        }
    }
    if symbols.symbols().iter().any(|entry| {
        entry.kind() == SymbolKind::Algorithm && !payloads.contains_key(entry.symbol())
    }) {
        return Err(unsupported());
    }
    Ok(payloads)
}
/// Derives declaration-local raw syntax for validated supported algorithms.
pub fn source_algorithm_syntax_payloads_from_arena(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<BTreeMap<SymbolId, Vec<u8>>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let unsupported = || "unsupported source algorithm syntax payload".to_owned();
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let mut payloads = BTreeMap::new();
    let mut total = 0usize;
    const LIMIT: usize = 32 * 1024 * 1024;
    for shell in shells.declarations() {
        if shell.kind() != DeclarationShellKind::AlgorithmDefinition {
            continue;
        }
        let parent = shells
            .declaration(shell.parent().ok_or_else(unsupported)?)
            .ok_or_else(unsupported)?;
        if parent.kind() != DeclarationShellKind::DefinitionBlock || parent.parent().is_some() {
            return Err(unsupported());
        }
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Algorithm && entry.origin() == &origin);
        let entry = entries.next().ok_or_else(unsupported)?;
        if entries.next().is_some() {
            return Err(unsupported());
        }
        let mut payload = b"mizar-resolve/source-algorithm-syntax/v1\0".to_vec();
        let mut pending = vec![shell.node_id()];
        while let Some(id) = pending.pop() {
            let node = ast.node_view(id).ok_or_else(unsupported)?;
            match node.kind() {
                SurfaceNodeKind::Token(token)
                    if !token.text.is_empty()
                        && matches!(
                            token.kind,
                            SurfaceTokenKind::Identifier
                                | SurfaceTokenKind::ReservedWord
                                | SurfaceTokenKind::ReservedSymbol
                        ) => {}
                SurfaceNodeKind::AlgorithmDefinition
                | SurfaceNodeKind::AlgorithmTerminationClause
                | SurfaceNodeKind::AlgorithmParameters
                | SurfaceNodeKind::TypeExpression
                | SurfaceNodeKind::TypeHead
                | SurfaceNodeKind::AlgorithmEnsuresClause
                | SurfaceNodeKind::FormulaExpression
                | SurfaceNodeKind::BuiltinPredicateApplication
                | SurfaceNodeKind::TermExpression
                | SurfaceNodeKind::TermReference
                | SurfaceNodeKind::AlgorithmBody
                | SurfaceNodeKind::AlgorithmStatementList
                | SurfaceNodeKind::ReturnStatement => {}
                _ => return Err(unsupported()),
            }
            let count = u32::try_from(node.children().len()).map_err(|_| unsupported())?;
            let token_length = if let SurfaceNodeKind::Token(token) = node.kind() {
                Some(u32::try_from(token.text.len()).map_err(|_| unsupported())?)
            } else {
                None
            };
            let record_length = 2usize
                .checked_add(4)
                .and_then(|size| {
                    token_length
                        .map(|length| size.checked_add(6)?.checked_add(length as usize))
                        .unwrap_or(Some(size))
                })
                .ok_or_else(unsupported)?;
            if payload
                .len()
                .checked_add(record_length)
                .filter(|&size| size <= LIMIT)
                .is_none()
            {
                return Err(unsupported());
            }
            payload.extend_from_slice(&(node.syntax_kind() as u16).to_be_bytes());
            if let SurfaceNodeKind::Token(token) = node.kind() {
                payload.extend_from_slice(&(token.kind.syntax_kind() as u16).to_be_bytes());
                payload.extend_from_slice(&token_length.ok_or_else(unsupported)?.to_be_bytes());
                payload.extend_from_slice(token.text.as_bytes());
            }
            payload.extend_from_slice(&count.to_be_bytes());
            pending.extend(node.children().iter().rev().copied());
        }
        total = total
            .checked_add(payload.len())
            .filter(|&size| size <= LIMIT)
            .ok_or_else(unsupported)?;
        if payloads.insert(entry.symbol().clone(), payload).is_some() {
            return Err(unsupported());
        }
    }
    if symbols.symbols().iter().any(|entry| {
        entry.kind() == SymbolKind::Algorithm && !payloads.contains_key(entry.symbol())
    }) {
        return Err(unsupported());
    }
    Ok(payloads)
}
/// Derives declaration-local syntax content for validated supported theorems.
pub fn source_theorem_syntax_payloads_from_arena(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<BTreeMap<SymbolId, Vec<u8>>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    let unsupported = || "unsupported source theorem syntax payload".to_owned();
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let mut payloads = BTreeMap::new();
    for shell in shells.declarations() {
        if shell.kind() != DeclarationShellKind::Theorem {
            continue;
        }
        if shell.parent().is_some() {
            return Err(unsupported());
        }
        let origin = shell_origin(
            ast.source_id,
            source.module(),
            shell,
            &shell_context(&shells, shell),
        );
        let mut entries = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == SymbolKind::Theorem && entry.origin() == &origin);
        let entry = entries.next().ok_or_else(unsupported)?;
        if entries.next().is_some() {
            return Err(unsupported());
        }
        let mut payload = b"mizar-resolve/source-theorem-syntax/v1\0".to_vec();
        let mut pending = vec![shell.node_id()];
        while let Some(id) = pending.pop() {
            let node = ast.node_view(id).ok_or_else(unsupported)?;
            match node.kind() {
                SurfaceNodeKind::Token(token) => {
                    if token.text.is_empty()
                        || !matches!(
                            token.kind,
                            SurfaceTokenKind::Identifier
                                | SurfaceTokenKind::ReservedWord
                                | SurfaceTokenKind::ReservedSymbol
                        )
                    {
                        return Err(unsupported());
                    }
                }
                SurfaceNodeKind::TheoremItem
                | SurfaceNodeKind::FormulaExpression
                | SurfaceNodeKind::QuantifiedFormula(
                    mizar_syntax::SurfaceQuantifierKind::Universal,
                )
                | SurfaceNodeKind::QuantifierVariableSegment
                | SurfaceNodeKind::TypeExpression
                | SurfaceNodeKind::TypeHead
                | SurfaceNodeKind::BuiltinPredicateApplication
                | SurfaceNodeKind::TermExpression
                | SurfaceNodeKind::TermReference
                | SurfaceNodeKind::ProofBlock
                | SurfaceNodeKind::LetStatement
                | SurfaceNodeKind::QualifiedVariableSegment
                | SurfaceNodeKind::ConclusionStatement
                | SurfaceNodeKind::Proposition
                | SurfaceNodeKind::JustificationClause
                | SurfaceNodeKind::ReferenceList
                | SurfaceNodeKind::Reference => {}
                _ => return Err(unsupported()),
            }
            payload.extend_from_slice(&(node.syntax_kind() as u16).to_be_bytes());
            if let SurfaceNodeKind::Token(token) = node.kind() {
                payload.extend_from_slice(&(token.kind.syntax_kind() as u16).to_be_bytes());
                let length = u32::try_from(token.text.len()).map_err(|_| unsupported())?;
                payload.extend_from_slice(&length.to_be_bytes());
                payload.extend_from_slice(token.text.as_bytes());
            }
            let count = u32::try_from(node.children().len()).map_err(|_| unsupported())?;
            payload.extend_from_slice(&count.to_be_bytes());
            pending.extend(node.children().iter().rev().copied());
        }
        if payloads.insert(entry.symbol().clone(), payload).is_some() {
            return Err(unsupported());
        }
    }
    if symbols
        .symbols()
        .iter()
        .any(|entry| entry.kind() == SymbolKind::Theorem && !payloads.contains_key(entry.symbol()))
    {
        return Err(unsupported());
    }
    Ok(payloads)
}

/// Duplicate and overload policy for an opaque declaration projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SymbolOverloadPolicy {
    /// Declarations with the same namespace, spelling, and kind conflict.
    NonOverloadable,
    /// Same-spelling declarations may form an overload candidate group.
    Overloadable,
    /// The projection participates in an illegal overload group diagnostic.
    IllegalGroup,
}

/// Explicit declaration projection consumed by the R-020 skeleton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolDeclarationProjection {
    shell: DeclarationShellId,
    namespace: NamespacePath,
    primary_spelling: String,
    notation_spelling: Option<String>,
    symbol_kind: SymbolKind,
    definition_kind: Option<DefinitionKind>,
    registration_kind: Option<RegistrationKind>,
    arity: Option<u32>,
    overload_policy: SymbolOverloadPolicy,
    identity_slot: Option<String>,
    lexical_summary_kind: Option<LexicalSummaryKind>,
    functor_signature_key: Option<FunctorSignatureKey>,
    signature: Option<SignatureShell>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct FunctorSignatureKey {
    argument_context: String,
    pattern: String,
    arity: Option<u32>,
    return_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct FunctorArgumentSignatureKey {
    namespace: NamespacePath,
    kind: SymbolKind,
    spelling: String,
    argument_context: String,
    pattern: String,
    arity: Option<u32>,
}

impl FunctorSignatureKey {
    fn argument_key(
        &self,
        namespace: NamespacePath,
        kind: SymbolKind,
        spelling: String,
    ) -> FunctorArgumentSignatureKey {
        FunctorArgumentSignatureKey {
            namespace,
            kind,
            spelling: if kind == SymbolKind::Predicate {
                String::new()
            } else {
                spelling
            },
            argument_context: self.argument_context.clone(),
            pattern: self.pattern.clone(),
            arity: self.arity,
        }
    }
}

impl SymbolDeclarationProjection {
    /// Creates a projection for a symbol-bearing declaration shell.
    #[must_use]
    pub fn new(
        shell: DeclarationShellId,
        namespace: NamespacePath,
        primary_spelling: impl Into<String>,
        symbol_kind: SymbolKind,
    ) -> Self {
        Self {
            shell,
            namespace,
            primary_spelling: primary_spelling.into(),
            notation_spelling: None,
            symbol_kind,
            definition_kind: None,
            registration_kind: None,
            arity: None,
            overload_policy: SymbolOverloadPolicy::NonOverloadable,
            identity_slot: None,
            lexical_summary_kind: None,
            functor_signature_key: None,
            signature: None,
        }
    }

    /// Sets notation spelling used for symbol and overload grouping.
    #[must_use]
    pub fn with_notation_spelling(mut self, notation_spelling: impl Into<String>) -> Self {
        self.notation_spelling = Some(notation_spelling.into());
        self
    }

    /// Sets the matching definition-kind shell.
    #[must_use]
    pub const fn with_definition_kind(mut self, definition_kind: DefinitionKind) -> Self {
        self.definition_kind = Some(definition_kind);
        self
    }

    /// Sets the matching registration-kind shell.
    #[must_use]
    pub const fn with_registration_kind(mut self, registration_kind: RegistrationKind) -> Self {
        self.registration_kind = Some(registration_kind);
        self.definition_kind = Some(DefinitionKind::Registration);
        self.symbol_kind = SymbolKind::Registration;
        self
    }

    /// Sets syntactic arity when available without type checking.
    #[must_use]
    pub const fn with_arity(mut self, arity: u32) -> Self {
        self.arity = Some(arity);
        self
    }

    /// Sets duplicate/overload grouping policy.
    #[must_use]
    pub const fn with_overload_policy(mut self, overload_policy: SymbolOverloadPolicy) -> Self {
        self.overload_policy = overload_policy;
        self
    }

    /// Sets an explicit relation/member/contract slot for stable identity.
    #[must_use]
    pub fn with_identity_slot(mut self, identity_slot: impl Into<String>) -> Self {
        self.identity_slot = Some(identity_slot.into());
        self
    }

    fn with_parser_backed_lexical_summary_kind(mut self, kind: LexicalSummaryKind) -> Self {
        self.lexical_summary_kind = Some(kind);
        self
    }

    fn with_functor_signature_key(mut self, key: FunctorSignatureKey) -> Self {
        self.functor_signature_key = Some(key);
        self
    }

    /// Sets an opaque signature shell.
    #[must_use]
    pub fn with_signature(mut self, signature: SignatureShell) -> Self {
        self.signature = Some(signature);
        self
    }

    /// Returns the declaration shell id.
    #[must_use]
    pub const fn shell(&self) -> DeclarationShellId {
        self.shell
    }

    /// Returns the namespace path.
    #[must_use]
    pub const fn namespace(&self) -> &NamespacePath {
        &self.namespace
    }

    /// Returns the projected primary spelling.
    #[must_use]
    pub fn primary_spelling(&self) -> &str {
        &self.primary_spelling
    }

    /// Returns notation spelling when present.
    #[must_use]
    pub fn notation_spelling(&self) -> Option<&str> {
        self.notation_spelling.as_deref()
    }

    /// Returns the projected symbol kind.
    #[must_use]
    pub const fn symbol_kind(&self) -> SymbolKind {
        self.symbol_kind
    }

    /// Returns the projected definition kind when this declaration contributes
    /// a definition shell.
    #[must_use]
    pub const fn definition_kind(&self) -> Option<DefinitionKind> {
        self.definition_kind
    }

    /// Returns the registration kind when this declaration contributes a
    /// registration entry.
    #[must_use]
    pub const fn registration_kind(&self) -> Option<RegistrationKind> {
        self.registration_kind
    }

    /// Returns syntactic arity when available.
    #[must_use]
    pub const fn arity(&self) -> Option<u32> {
        self.arity
    }

    /// Returns the overload grouping policy.
    #[must_use]
    pub const fn overload_policy(&self) -> SymbolOverloadPolicy {
        self.overload_policy
    }

    /// Returns the opaque signature shell when populated by extraction.
    #[must_use]
    pub const fn signature(&self) -> Option<&SignatureShell> {
        self.signature.as_ref()
    }
}

/// Crate-local/internal symbol collection diagnostic class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SymbolDiagnosticClass {
    /// A projection referenced a declaration shell that is not present.
    MissingShell,
    /// A context-only shell received a symbol projection.
    ContextOnlyShell,
    /// Duplicate declaration that cannot form an overload group.
    DuplicateDeclaration,
    /// Illegal overload group.
    IllegalOverloadGroup,
    /// Same argument-signature functor declarations with incompatible return
    /// signatures.
    SameSignatureReturnConflict,
    /// Ordinary declarations with identical argument signatures and the same
    /// or absent return signature.
    SameSignatureDefinitionConflict,
    /// A source-authenticated synonym has a different number of bound loci.
    SynonymLociMismatch,
}

/// Crate-local/internal symbol collection diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolDiagnostic {
    id: DiagnosticAnchorId,
    class: SymbolDiagnosticClass,
    shell: Option<DeclarationShellId>,
    spelling: String,
    range: SourceRange,
    candidates: Vec<SymbolId>,
}

impl SymbolDiagnostic {
    /// Returns the diagnostic anchor id.
    #[must_use]
    pub const fn id(&self) -> DiagnosticAnchorId {
        self.id
    }

    /// Returns the diagnostic class.
    #[must_use]
    pub const fn class(&self) -> SymbolDiagnosticClass {
        self.class
    }

    /// Returns the source declaration shell when available.
    #[must_use]
    pub const fn shell(&self) -> Option<DeclarationShellId> {
        self.shell
    }

    /// Returns the primary spelling associated with the diagnostic.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the primary source range.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns candidate symbols in deterministic order.
    #[must_use]
    pub fn candidates(&self) -> &[SymbolId] {
        &self.candidates
    }
}

impl Ord for SymbolDiagnostic {
    fn cmp(&self, other: &Self) -> Ordering {
        range_key(self.range)
            .cmp(&range_key(other.range))
            .then_with(|| self.class.cmp(&other.class))
            .then_with(|| self.spelling.cmp(&other.spelling))
            .then_with(|| self.candidates.cmp(&other.candidates))
            .then_with(|| self.id.cmp(&other.id))
    }
}

impl PartialOrd for SymbolDiagnostic {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Result of R-020 symbol/signature collection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolCollectionResult {
    env: SymbolEnv,
    diagnostics: Vec<SymbolDiagnostic>,
}

/// Immutable source-owned notation facts; all positions refer to retained source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNotationView {
    source_id: SourceId,
    source_hash: mizar_session::Hash,
    module: ModuleId,
    declarations: Vec<SourceNotationDeclaration>,
    operator_events: Vec<SourceOperatorEvent>,
}

impl SourceNotationView {
    /// Returns the source identity.
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }
    /// Returns the retained source hash.
    pub const fn source_hash(&self) -> mizar_session::Hash {
        self.source_hash
    }
    /// Returns the canonical resolver module.
    pub const fn module_id(&self) -> &ModuleId {
        &self.module
    }
    /// Returns every written spelling piece, including private declarations.
    pub fn declarations(&self) -> &[SourceNotationDeclaration] {
        &self.declarations
    }
    /// Returns standalone spelling-level events in source order.
    pub fn operator_events(&self) -> &[SourceOperatorEvent] {
        &self.operator_events
    }
}

/// One authenticated spelling piece and its resolver declaration owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNotationDeclaration {
    declaration: mizar_lexer::LocalUserSymbolDeclaration,
    owner: SymbolEntry,
    declared_at: mizar_session::MappedSourceRange,
    activation: mizar_session::MappedSourceRange,
}

impl SourceNotationDeclaration {
    /// Returns the lexer shape, with positions mapped to retained source text.
    pub const fn declaration(&self) -> &mizar_lexer::LocalUserSymbolDeclaration {
        &self.declaration
    }
    /// Returns the original declaration identity, visibility and semantic relations.
    pub const fn owner(&self) -> &SymbolEntry {
        &self.owner
    }
    /// Returns the exact spelling mapping, including original input offsets.
    pub const fn declared_at(&self) -> &mizar_session::MappedSourceRange {
        &self.declared_at
    }
    /// Returns the declaration boundary mapping, including original input offsets.
    pub const fn activation(&self) -> &mizar_session::MappedSourceRange {
        &self.activation
    }
}

/// An authenticated standalone operator event; it introduces no symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceOperatorEvent {
    declaration: mizar_lexer::LocalOperatorDeclaration,
    visibility: Visibility,
    owner_range: SourceRange,
    declared_at: mizar_session::MappedSourceRange,
    activation: mizar_session::MappedSourceRange,
}

impl SourceOperatorEvent {
    /// Returns the event with positions mapped to retained source text.
    pub const fn declaration(&self) -> &mizar_lexer::LocalOperatorDeclaration {
        &self.declaration
    }
    /// Returns the event's source visibility.
    pub const fn visibility(&self) -> Visibility {
        self.visibility
    }
    /// Returns the complete operator declaration range.
    pub const fn owner_range(&self) -> SourceRange {
        self.owner_range
    }
    /// Returns the spelling mapping, including original input offsets.
    pub const fn declared_at(&self) -> &mizar_session::MappedSourceRange {
        &self.declared_at
    }
    /// Returns the activation mapping, including original input offsets.
    pub const fn activation(&self) -> &mizar_session::MappedSourceRange {
        &self.activation
    }
}

impl SymbolCollectionResult {
    /// Returns the collected symbol environment.
    #[must_use]
    pub const fn env(&self) -> &SymbolEnv {
        &self.env
    }

    /// Returns crate-local/internal diagnostics in deterministic order.
    #[must_use]
    pub fn diagnostics(&self) -> &[SymbolDiagnostic] {
        &self.diagnostics
    }

    /// Pairs same-source lexical declarations with direct public source symbols.
    /// The caller supplies the actual frontend locals and their preprocess mapping.
    /// This checks correspondence, not source authenticity or summary completeness.
    pub fn pair_exported_lexical_declarations<'a>(
        &'a self,
        locals: &'a mizar_lexer::LocalLexicalDeclarations,
        mut map_span: impl FnMut(mizar_lexer::SourceSpan) -> Option<mizar_session::MappedSourceRange>,
    ) -> Option<Vec<(&'a SymbolEntry, &'a mizar_lexer::LocalUserSymbolDeclaration)>> {
        Some(
            self.pair_local_lexical_declarations(locals, &mut map_span)?
                .into_iter()
                .filter(|(entry, _)| entry.visibility() == Visibility::Public)
                .collect(),
        )
    }

    fn pair_local_lexical_declarations<'a>(
        &'a self,
        locals: &'a mizar_lexer::LocalLexicalDeclarations,
        mut map_span: impl FnMut(mizar_lexer::SourceSpan) -> Option<mizar_session::MappedSourceRange>,
    ) -> Option<Vec<(&'a SymbolEntry, &'a mizar_lexer::LocalUserSymbolDeclaration)>> {
        use mizar_lexer::UserSymbolKind;
        if !self.diagnostics.is_empty() {
            return None;
        }
        let module = self.env.module_id();
        let mut pairs = Vec::new();
        for local in &locals.user_symbols {
            if local.declared_at.start >= local.declared_at.end
                || local.source_module.as_str() != module.path().as_str()
            {
                return None;
            }
            let mapped = map_span(local.declared_at)?;
            if mapped.kind != mizar_session::MappedSourceRangeKind::Exact
                || mapped.primary.start >= mapped.primary.end
            {
                return None;
            }
            let mut candidates = self.env.symbols().iter().filter(|entry| {
                matches!(entry.origin().anchor(), SourceAnchor::Range(range)
                    if source_range_contains(*range, mapped.primary))
            });
            let entry = candidates.next()?;
            if candidates.next().is_some() {
                return None;
            }
            let origin = entry.origin();
            let contribution = self.env.contributions().get(entry.contribution())?;
            if origin.is_recovered()
                || origin.source_id() != mapped.primary.source_id
                || origin.module_id() != module
                || entry.symbol().module() != module
                || contribution.module() != module
                || !matches!(contribution.kind(), ContributionKind::LocalSource { source_id }
                    if *source_id == mapped.primary.source_id)
                || !matches!(
                    (local.kind, entry.kind()),
                    (UserSymbolKind::Predicate, SymbolKind::Predicate)
                        | (UserSymbolKind::Functor, SymbolKind::Functor)
                        | (UserSymbolKind::Mode, SymbolKind::Mode)
                        | (UserSymbolKind::Attribute, SymbolKind::Attribute)
                        | (UserSymbolKind::Structure, SymbolKind::Structure)
                        | (UserSymbolKind::Functor, SymbolKind::Synonym)
                        | (UserSymbolKind::Predicate, SymbolKind::Antonym)
                )
            {
                return None;
            }
            if matches!(entry.kind(), SymbolKind::Synonym | SymbolKind::Antonym) {
                let [relation] = entry.relations() else {
                    return None;
                };
                let target = self.env.symbols().get(relation.target())?;
                if !matches!(
                    (entry.kind(), relation.kind(), target.kind()),
                    (
                        SymbolKind::Synonym,
                        RelationKind::Synonym,
                        SymbolKind::Functor
                    ) | (
                        SymbolKind::Antonym,
                        RelationKind::Antonym,
                        SymbolKind::Predicate
                    )
                ) || target.symbol().module() != module
                    || target.origin().is_recovered()
                    || local.arity != mizar_lexer::UserSymbolArity::exact(2)
                {
                    return None;
                }
            }
            match (entry.visibility(), entry.export_status()) {
                (Visibility::Public, ExportStatus::Exported) => pairs.push((entry, local)),
                (Visibility::Private, ExportStatus::LocalOnly) => pairs.push((entry, local)),
                _ => return None,
            }
        }
        Some(pairs)
    }

    /// Binds lexical correspondence to a trusted, unchanged frontend run.
    /// Revalidates source maps, locals and the exact AST-derived collection.
    /// Does not authenticate fabricated outputs or produce a complete summary.
    pub fn pair_frontend_lexical_declarations<'a>(
        &'a self,
        frontend: &'a mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
    ) -> Option<Vec<(&'a SymbolEntry, &'a mizar_lexer::LocalUserSymbolDeclaration)>> {
        let bridge = self.authenticated_frontend_bridge(frontend)?;
        self.pair_exported_lexical_declarations(frontend.tokens.local_declarations(), |span| {
            frontend
                .preprocessed
                .source_map
                .lexical_span(&bridge, span.into())
                .ok()
        })
    }

    fn authenticated_frontend_bridge(
        &self,
        frontend: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
    ) -> Option<mizar_frontend::span_bridge::SpanBridge> {
        use mizar_frontend::{
            preprocess::preprocess, source::register_source_unit, span_bridge::SpanBridge,
        };
        let source = &frontend.source;
        let ast = frontend.ast.as_ref()?;
        let module = self.env.module_id();
        if !frontend.diagnostics.is_empty()
            || source.package_id != *module.package()
            || source.module_path != *module.path()
            || ast.source_id != source.source_id
            || frontend.tokens.source_id != source.source_id
            || source.line_map.source_id() != source.source_id
            || source.line_map.source() != source.source_text.as_ref()
            || source.line_map.text_hash() != source.source_hash
        {
            return None;
        }
        let mut bridge = SpanBridge::new();
        register_source_unit(&mut bridge, source).ok()?;
        let preprocessed = preprocess(source, &mut bridge).ok()?;
        if preprocessed != frontend.preprocessed {
            return None;
        }
        let raw = mizar_lexer::scan_raw(preprocessed.lexical_text.as_str()).ok()?;
        let locals = mizar_lexer::collect_local_lexical_declarations(
            &raw,
            mizar_lexer::ModuleId::new(source.module_path.as_str()),
        );
        if locals != *frontend.tokens.local_declarations() {
            return None;
        }
        let shells = DeclarationShellCollector::new(ast, module).collect();
        let collected = SignatureProjectionExtractor::new(
            ast,
            &shells,
            NamespacePath::new(module.path().as_str()),
        )
        .collect(module);
        if collected != *self {
            return None;
        }
        Some(bridge)
    }

    /// Produces complete immutable local notation, independent of export eligibility.
    /// Coordinates undo preprocessing; mappings also retain original input offsets.
    pub fn source_notation_view(
        &self,
        frontend: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
    ) -> Option<SourceNotationView> {
        let bridge = self.authenticated_frontend_bridge(frontend)?;
        let ast = frontend.ast.as_ref()?;
        if ast.node_views().any(|node| {
            node.is_recovered() || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_))
        }) {
            return None;
        }
        let map = |span: mizar_lexer::SourceSpan| {
            let mut mapped = frontend
                .preprocessed
                .source_map
                .lexical_span(&bridge, span.into())
                .ok()?;
            let original = bridge
                .loaded_mapping(
                    frontend.source.source_id,
                    mizar_lexer::SourceSpan::new(mapped.primary.start, mapped.primary.end).into(),
                )
                .ok()?;
            if original.kind != mizar_session::MappedSourceRangeKind::Exact {
                return None;
            }
            mapped.original_input = original.original_input;
            (mapped.kind == mizar_session::MappedSourceRangeKind::Exact
                && mapped.secondary.is_empty())
            .then_some(mapped)
        };
        let locals = frontend.tokens.local_declarations();
        let pairs = self.pair_local_lexical_declarations(locals, map)?;
        // The lexer activates a functor after its consecutive correctness
        // and property clauses. Only properties have separate local identities.
        let mut activation_ends = BTreeMap::new();
        let mut properties = BTreeSet::new();
        for block in ast
            .node_views()
            .filter(|n| n.kind() == &SurfaceNodeKind::DefinitionBlockItem)
        {
            let mut functor = None;
            for item in block.child_views() {
                let item = if item.kind() == &SurfaceNodeKind::VisibleItem {
                    item.child_views().last()?
                } else {
                    item
                };
                match item.kind() {
                    SurfaceNodeKind::FunctorDefinition => {
                        let means = item
                            .child_views()
                            .any(|n| n.kind() == &SurfaceNodeKind::FormulaDefiniens);
                        functor = Some((item.range().end, means));
                    }
                    SurfaceNodeKind::CorrectnessCondition if matches!(functor, Some((_, true))) => {
                        activation_ends.insert(functor?.0, item.range().end);
                    }
                    SurfaceNodeKind::PropertyClause => {
                        activation_ends.insert(functor?.0, item.range().end);
                        properties.insert(item.range().start);
                    }
                    _ => functor = None,
                }
            }
        }
        let mut declarations = Vec::new();
        for (owner, local) in pairs {
            let declared_at = map(local.declared_at)?;
            let activation = map(mizar_lexer::SourceSpan::new(
                local.activation_start,
                local.activation_start,
            ))?;
            let SourceAnchor::Range(range) = owner.origin().anchor() else {
                return None;
            };
            if activation.primary.start != *activation_ends.get(&range.end).unwrap_or(&range.end) {
                return None;
            }
            let mut declaration = local.clone();
            declaration.declared_at =
                mizar_lexer::SourceSpan::new(declared_at.primary.start, declared_at.primary.end);
            declaration.activation_start = activation.primary.start;
            declarations.push(SourceNotationDeclaration {
                declaration,
                owner: owner.clone(),
                declared_at,
                activation,
            });
        }
        // Every represented notation owner must have at least one genuine lexer piece.
        for owner in self.env.symbols().iter().filter(|owner| {
            matches!(
                owner.kind(),
                SymbolKind::Functor
                    | SymbolKind::Predicate
                    | SymbolKind::Mode
                    | SymbolKind::Attribute
                    | SymbolKind::Structure
                    | SymbolKind::Synonym
                    | SymbolKind::Antonym
                    | SymbolKind::Redefinition
            )
        }) {
            if matches!(owner.origin().anchor(), SourceAnchor::Range(range) if properties.contains(&range.start))
            {
                continue;
            }
            if !declarations
                .iter()
                .any(|local| local.owner.symbol() == owner.symbol())
            {
                return None;
            }
        }
        let operators = ast
            .node_views()
            .filter(|node| node.kind() == &SurfaceNodeKind::OperatorDeclaration)
            .collect::<Vec<_>>();
        if operators.len() != locals.operator_declarations.len() {
            return None;
        }
        let mut seen = BTreeSet::new();
        let mut operator_events = Vec::new();
        for local in &locals.operator_declarations {
            if local.source_module.as_str() != self.env.module_id().path().as_str()
                || local.declared_at.is_empty()
                || local.operator.is_none()
            {
                return None;
            }
            let declared_at = map(local.declared_at)?;
            let activation = map(mizar_lexer::SourceSpan::new(
                local.activation_start,
                local.activation_start,
            ))?;
            let mut matching = operators
                .iter()
                .filter(|node| source_range_contains(node.range(), declared_at.primary));
            let owner = *matching.next()?;
            if matching.next().is_some()
                || !seen.insert(owner.id())
                || activation.primary.start != owner.range().end
            {
                return None;
            }
            let arity = match local.operator?.fixity {
                mizar_lexer::ExportedOperatorFixity::Infix(_) => 2,
                _ => 1,
            };
            if !declarations.iter().any(|declaration| {
                declaration.declaration.kind == mizar_lexer::UserSymbolKind::Functor
                    && declaration.declaration.spelling == local.spelling
                    && declaration.declaration.arity == mizar_lexer::UserSymbolArity::exact(arity)
                    && declaration.declaration.activation_start <= owner.range().start
            }) {
                return None;
            }
            let mut visibility = Visibility::Public;
            for wrapper in ast.node_views().filter(|node| {
                node.kind() == &SurfaceNodeKind::VisibleItem
                    && source_range_contains(node.range(), owner.range())
            }) {
                let marker = wrapper
                    .child_views()
                    .find(|child| child.kind() == &SurfaceNodeKind::VisibilityMarker)?;
                match first_reserved_word(marker).as_deref() {
                    Some("private") => visibility = Visibility::Private,
                    Some("public") => {}
                    _ => return None,
                }
            }
            let mut declaration = local.clone();
            declaration.declared_at =
                mizar_lexer::SourceSpan::new(declared_at.primary.start, declared_at.primary.end);
            declaration.activation_start = activation.primary.start;
            operator_events.push(SourceOperatorEvent {
                declaration,
                visibility,
                owner_range: owner.range(),
                declared_at,
                activation,
            });
        }
        Some(SourceNotationView {
            source_id: frontend.source.source_id,
            source_hash: frontend.source.source_hash,
            module: self.env.module_id().clone(),
            declarations,
            operator_events,
        })
    }

    /// Composes an unpublished notation-only summary from authenticated source owners.
    /// This is a source base, not a complete module when imports or exports exist;
    /// publication must compose validated forwarding and dependency interfaces.
    pub fn source_notation_module_summary_candidate(
        &self,
        frontend: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
        identity: &mizar_artifact::module_summary::ModuleSummaryIdentity,
    ) -> Result<Option<mizar_artifact::module_summary::ModuleSummary>, String> {
        use mizar_artifact::module_summary::{
            ExportedSymbolSummary, ModuleLexicalSummary, ModuleSummary, SourceRangeSummary,
            current_schema_version, module_summary_json,
        };
        let Some(contributions) = self.export_frontend_lexical_contributions(frontend, identity)
        else {
            return Ok(None);
        };
        let ast = frontend.ast.as_ref().unwrap();
        let shells = DeclarationShellCollector::new(ast, self.env.module_id()).collect();
        let extractor = SignatureProjectionExtractor::new(
            ast,
            &shells,
            NamespacePath::new(self.env.module_id().path().as_str()),
        );
        let mut exported_symbols = Vec::new();
        for owner in self
            .env
            .symbols()
            .iter()
            .filter(|owner| owner.visibility() == Visibility::Public)
        {
            if !contributions
                .iter()
                .any(|contribution| contribution.key == owner.symbol().local().as_str())
            {
                return Ok(None);
            }
            let SourceAnchor::Range(range) = owner.origin().anchor() else {
                return Ok(None);
            };
            let Some(shell) = shells
                .declarations()
                .iter()
                .find(|shell| shell.range() == *range)
            else {
                return Ok(None);
            };
            // Render source header tokens, including an alias's original pattern,
            // and the existing body-free definition parameter context.
            let mut tokens = Vec::new();
            let mut pending = vec![shell.node_id()];
            while let Some(id) = pending.pop() {
                let node = ast.node_view(id).unwrap();
                if let Some(token) = node.as_token() {
                    if matches!(token.text.as_ref(), "means" | "equals" | ";") {
                        break;
                    }
                    tokens.push(token.text.as_ref());
                }
                pending.extend(node.children().iter().rev().copied());
            }
            if tokens.is_empty() {
                return Ok(None);
            }
            let context = extractor
                .definition_context_block(shell)
                .and_then(|block| {
                    let block_view = ast.node_view(block.node_id())?;
                    let excluded = shells
                        .declarations()
                        .iter()
                        .filter(|candidate| {
                            candidate.id() != block.id()
                                && source_range_contains(block.range(), candidate.range())
                                && excludes_from_definition_context(candidate.kind())
                        })
                        .map(DeclarationShell::range)
                        .chain(
                            ast.node_views()
                                .filter(|node| {
                                    node.kind() == &SurfaceNodeKind::OperatorDeclaration
                                        && source_range_contains(block.range(), node.range())
                                })
                                .map(|node| node.range()),
                        )
                        .collect::<Vec<_>>();
                    Some(normalized_token_shape_excluding_ranges(
                        block_view, &excluded,
                    ))
                })
                .unwrap_or_else(|| "_".to_owned());
            let rendered_signature = format!("{context} {}", tokens.join(" "));
            let mut row = ExportedSymbolSummary {
                origin_id: owner.symbol().local().as_str().to_owned(),
                fully_qualified_name: owner.symbol().fqn().as_str().to_owned(),
                namespace_path: owner
                    .namespace()
                    .as_str()
                    .split('.')
                    .map(str::to_owned)
                    .collect(),
                visibility: "public".to_owned(),
                declaration_kind: symbol_kind_key(owner.kind()).to_owned(),
                source_range: SourceRangeSummary {
                    start_byte: u64::try_from(range.start).map_err(|error| error.to_string())?,
                    end_byte: u64::try_from(range.end).map_err(|error| error.to_string())?,
                },
                rendered_signature,
                interface_fingerprint: frontend.source.source_hash,
                proof_status: None,
            };
            row.interface_fingerprint = row
                .compute_interface_fingerprint(current_schema_version(), identity)
                .map_err(|error| error.to_string())?;
            exported_symbols.push(row);
        }
        let mut summary = ModuleSummary {
            schema_version: current_schema_version(),
            module: identity.clone(),
            source_hash: frontend.source.source_hash,
            interface_hash: frontend.source.source_hash,
            exported_symbols,
            exported_labels: Vec::new(),
            lexical_summary: ModuleLexicalSummary {
                schema_version: "mizar-resolve/exported-lexical/v1".to_owned(),
                fingerprint: None,
                contributions,
            },
            reexports: Vec::new(),
            dependency_interfaces: Vec::new(),
        };
        summary
            .refresh_interface_hash()
            .map_err(|error| error.to_string())?;
        module_summary_json(&summary).map_err(|error| error.to_string())?;
        Ok(Some(summary))
    }

    /// Produces direct source lexical payloads, not a complete module summary.
    /// The caller owns build identity provenance and matching exported origin rows.
    pub fn export_frontend_lexical_contributions(
        &self,
        frontend: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
        identity: &mizar_artifact::module_summary::ModuleSummaryIdentity,
    ) -> Option<Vec<mizar_artifact::module_summary::LexicalContributionSummary>> {
        use mizar_artifact::{
            module_summary::LexicalContributionSummary,
            store::{CanonicalJson, canonical_json_string},
        };
        if identity.package_id != frontend.source.package_id.as_str()
            || identity.module_path != frontend.source.module_path.as_str()
            || identity.language_edition != frontend.source.edition.as_str()
        {
            return None;
        }
        let module_json = identity.canonical_json().ok()?;
        let source_module = canonical_json_string(&module_json);
        let view = self.source_notation_view(frontend)?;
        let mut final_events = BTreeMap::new();
        for event in view.operator_events() {
            final_events.insert(event.declaration.spelling.as_str(), event);
        }
        for event in final_events.values() {
            let arity = match event.declaration.operator?.fixity {
                mizar_lexer::ExportedOperatorFixity::Infix(_) => 2,
                _ => 1,
            };
            if event.visibility == Visibility::Private
                || !view.declarations.iter().any(|local| {
                    local.owner.visibility() == Visibility::Public
                        && local.declaration.kind == mizar_lexer::UserSymbolKind::Functor
                        && local.declaration.spelling == event.declaration.spelling
                        && local.declaration.arity == mizar_lexer::UserSymbolArity::exact(arity)
                        && local.declaration.activation_start <= event.owner_range.start
                })
            {
                return None;
            }
        }
        view.declarations
            .iter()
            .filter(|local| local.owner.visibility() == Visibility::Public)
            .map(|declaration| {
                let entry = &declaration.owner;
                let local = &declaration.declaration;
                let origin = entry.symbol().local().as_str();
                let shape = mizar_lexer::ExportedSymbolShape {
                    spelling: local.spelling.clone(),
                    symbol_id: mizar_lexer::SymbolId::new(canonical_json_string(
                        &CanonicalJson::array([module_json.clone(), CanonicalJson::string(origin)]),
                    )),
                    source_module: mizar_lexer::ModuleId::new(&source_module),
                    export_rank: local.export_rank,
                    kind: local.kind,
                    arity: local.arity,
                    operator: final_events
                        .get(local.spelling.as_str())
                        .map_or(local.operator, |event| event.declaration.operator),
                };
                // The lexical owner validates arity/fixity and canonical shape storage.
                mizar_lexer::ModuleLexicalSummary::from_exported_symbols(
                    shape.source_module.clone(),
                    vec![shape.clone()],
                )?;
                Some(LexicalContributionSummary {
                    kind: "exported-symbol".to_owned(),
                    key: origin.to_owned(),
                    payload: String::from_utf8(shape.canonical_bytes()?).ok()?,
                })
            })
            .collect()
    }

    /// Composes bounded unpublished algorithm metadata from the retained frontend.
    /// The caller owns acquisition, source currentness and build identity.
    pub fn source_algorithm_module_summary_candidate(
        &self,
        frontend: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
        identity: &mizar_artifact::module_summary::ModuleSummaryIdentity,
    ) -> Result<Option<mizar_artifact::module_summary::ModuleSummary>, String> {
        use mizar_artifact::module_summary::{
            ModuleLexicalSummary, ModuleSummary, current_schema_version, module_summary_json,
        };
        if !self.diagnostics.is_empty() {
            return Ok(None);
        }
        let Some(contributions) = self.export_frontend_lexical_contributions(frontend, identity)
        else {
            return Ok(None);
        };
        let locals = frontend.tokens.local_declarations();
        if !locals.user_symbols.is_empty()
            || !locals.operator_declarations.is_empty()
            || !frontend.preprocessed.import_stubs.is_empty()
        {
            return Ok(None);
        }
        let ast = frontend.ast.as_ref().unwrap();
        let arena = SurfaceResolvedArena::lower(ast, self.env.module_id())
            .map_err(|error| error.to_string())?;
        let Some(exported_symbols) =
            source_public_algorithm_export_candidates(&arena, &self.env, identity)?
        else {
            return Ok(None);
        };
        let mut summary = ModuleSummary {
            schema_version: current_schema_version(),
            module: identity.clone(),
            source_hash: frontend.source.source_hash,
            interface_hash: frontend.source.source_hash,
            exported_symbols,
            exported_labels: Vec::new(),
            lexical_summary: ModuleLexicalSummary {
                schema_version: "mizar-resolve/exported-lexical/v1".to_owned(),
                fingerprint: None,
                contributions,
            },
            reexports: Vec::new(),
            dependency_interfaces: Vec::new(),
        };
        summary
            .refresh_interface_hash()
            .map_err(|error| error.to_string())?;
        module_summary_json(&summary).map_err(|error| error.to_string())?;
        Ok(Some(summary))
    }

    /// Composes an unpublished summary from a genuine unchanged source frontend.
    /// The caller owns frontend acquisition, source currentness and build identity.
    pub fn source_theorem_module_summary_candidate(
        &self,
        frontend: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
        identity: &mizar_artifact::module_summary::ModuleSummaryIdentity,
    ) -> Result<Option<mizar_artifact::module_summary::ModuleSummary>, String> {
        use mizar_artifact::module_summary::{
            ModuleLexicalSummary, ModuleSummary, current_schema_version, module_summary_json,
        };
        if !self.diagnostics.is_empty() {
            return Ok(None);
        }
        let Some(contributions) = self.export_frontend_lexical_contributions(frontend, identity)
        else {
            return Ok(None);
        };
        let locals = frontend.tokens.local_declarations();
        if !locals.user_symbols.is_empty()
            || !locals.operator_declarations.is_empty()
            || !frontend.preprocessed.import_stubs.is_empty()
        {
            return Ok(None);
        }
        let Some(ast) = frontend.ast.as_ref() else {
            return Ok(None);
        };
        let arena = SurfaceResolvedArena::lower(ast, self.env.module_id())
            .map_err(|error| error.to_string())?;
        let Some(resolved) =
            crate::resolved_ast::source_theorem_resolved_ast(ast, &arena, &self.env)?
        else {
            return Ok(None);
        };
        let imports = resolved.imports();
        if imports.imports().next().is_some()
            || imports.exports().next().is_some()
            || !imports.canonical_import_modules().is_empty()
            || !self.env.imports().is_empty()
            || !self.env.exports().is_empty()
            || !self.env.overloads().is_empty()
            || !self.env.registrations().is_empty()
            || !self.env.lexical_summaries().is_empty()
            || !self.env.namespace_graph().is_empty()
            || !self.env.module_summaries().is_empty()
        {
            return Ok(None);
        }
        let Some(exported_symbols) =
            source_public_theorem_export_candidates(ast, &arena, &self.env, identity)?
        else {
            return Ok(None);
        };
        let Some(exported_labels) =
            crate::labels::source_public_theorem_label_candidates(ast, &arena, &self.env)?
        else {
            return Ok(None);
        };
        let mut summary = ModuleSummary {
            schema_version: current_schema_version(),
            module: identity.clone(),
            source_hash: frontend.source.source_hash,
            interface_hash: frontend.source.source_hash,
            exported_symbols,
            exported_labels,
            lexical_summary: ModuleLexicalSummary {
                schema_version: "mizar-resolve/exported-lexical/v1".to_owned(),
                fingerprint: None,
                contributions,
            },
            reexports: Vec::new(),
            dependency_interfaces: Vec::new(),
        };
        summary
            .refresh_interface_hash()
            .map_err(|error| error.to_string())?;
        module_summary_json(&summary).map_err(|error| error.to_string())?;
        Ok(Some(summary))
    }

    /// Consumes this result and returns its symbol environment.
    #[must_use]
    pub fn into_env(self) -> SymbolEnv {
        self.env
    }
}

const SOURCE_NESTED_FRAENKEL_FUNCTOR_OWNER_VERSION: &str =
    "source-nested-fraenkel-functor-owner-v1";
const SOURCE_NESTED_FRAENKEL_FUNCTOR_OWNER_DOMAIN: &str = "source-nested-fraenkel-functor-owner";

#[derive(Debug, Clone, PartialEq, Eq)]
struct OwnerAllocation {
    shell: DeclarationShellId,
    symbol: SymbolId,
    origin: SemanticOrigin,
    contribution: SourceContributionId,
    definition: Option<DefinitionId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OwnerAssociation {
    source_id: SourceId,
    module_id: ModuleId,
    surface_fingerprint: String,
    definition_block: ResolvedNodeId,
    functor_definition: ResolvedNodeId,
    declaration_shell: DeclarationShellId,
    symbol: SymbolId,
    definition: DefinitionId,
    contribution: SourceContributionId,
    origin: SemanticOrigin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OwnerDependencies {
    version: &'static str,
    domain: &'static str,
    ast: SurfaceAst,
    module: ModuleId,
    resolved: SurfaceResolvedArena,
    resolver: FraenkelGeneratorVariableSourceCollection,
    shells: DeclarationShellSet,
    projections: Vec<SymbolDeclarationProjection>,
    symbols: SymbolCollectionResult,
    allocation: OwnerAllocation,
}

/// Resolver-owned immutable association between the exact C4C8 resolver
/// relation and its containing functor declaration identities.
#[derive(Clone, PartialEq, Eq)]
pub struct SourceNestedFraenkelFunctorOwnerHandoff {
    association: OwnerAssociation,
    dependencies: OwnerDependencies,
}

impl SourceNestedFraenkelFunctorOwnerHandoff {
    /// Returns the source represented by this handoff.
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.association.source_id
    }

    /// Returns the canonical module represented by this handoff.
    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        &self.association.module_id
    }

    /// Returns the exact surface snapshot consumed by the resolver collector.
    #[must_use]
    pub fn surface_fingerprint(&self) -> &str {
        &self.association.surface_fingerprint
    }

    /// Returns the containing definition-block node.
    #[must_use]
    pub const fn definition_block(&self) -> ResolvedNodeId {
        self.association.definition_block
    }

    /// Returns the containing functor-definition node.
    #[must_use]
    pub const fn functor_definition(&self) -> ResolvedNodeId {
        self.association.functor_definition
    }

    /// Returns the declaration shell associated with the containing functor.
    #[must_use]
    pub const fn declaration_shell(&self) -> DeclarationShellId {
        self.association.declaration_shell
    }

    /// Returns the final symbol identity allocated for the functor.
    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.association.symbol
    }

    /// Returns the final definition identity allocated for the functor.
    #[must_use]
    pub const fn definition(&self) -> DefinitionId {
        self.association.definition
    }

    /// Returns the source contribution carrying the functor.
    #[must_use]
    pub const fn contribution(&self) -> SourceContributionId {
        self.association.contribution
    }

    /// Returns normalized resolver provenance for the functor.
    #[must_use]
    pub const fn origin(&self) -> &SemanticOrigin {
        &self.association.origin
    }

    /// Returns a deterministic diagnostics-free summary.
    #[must_use]
    pub fn debug_text(&self) -> String {
        format!(
            "source-nested-fraenkel-functor-owner-v1|module={}.{}|functor-node={}|symbol={}|definition={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.functor_definition().index(),
            self.symbol().fqn().as_str(),
            self.definition().index(),
        )
    }

    /// Revalidates all retained resolver, declaration, allocation, and row
    /// dependencies against a fresh targeted collection.
    pub fn validate_complete(&self) -> Result<(), SourceNestedFraenkelFunctorOwnerError> {
        if self.dependencies.version != SOURCE_NESTED_FRAENKEL_FUNCTOR_OWNER_VERSION
            || self.dependencies.domain != SOURCE_NESTED_FRAENKEL_FUNCTOR_OWNER_DOMAIN
        {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDependency);
        }

        let fresh = SourceNestedFraenkelFunctorOwnerProducer::build(
            &self.dependencies.ast,
            &self.dependencies.module,
            &self.dependencies.resolved,
            &self.dependencies.resolver,
        )?;
        if self.dependencies.shells != fresh.dependencies.shells
            || self.dependencies.projections != fresh.dependencies.projections
            || self.dependencies.symbols != fresh.dependencies.symbols
        {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDependency);
        }
        if self.dependencies.allocation != fresh.dependencies.allocation
            || self.association != fresh.association
        {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidAssociation);
        }
        Ok(())
    }

    /// Revalidates the handoff and requires exact equality with the later
    /// resolver collection supplied to a checker boundary.
    pub fn validate_resolver_collection(
        &self,
        resolver: &FraenkelGeneratorVariableSourceCollection,
    ) -> Result<(), SourceNestedFraenkelFunctorOwnerError> {
        self.validate_complete()?;
        if resolver != &self.dependencies.resolver {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDependency);
        }
        Ok(())
    }
}

/// Failure while constructing or validating an exact containing-functor
/// owner handoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceNestedFraenkelFunctorOwnerError {
    /// A retained source, module, arena, fingerprint, or resolver dependency
    /// is not the exact dependency supplied to the producer.
    InvalidDependency,
    /// The resolver collection is not the exact C4C8R relation.
    InvalidResolverProfile,
    /// The exact profile does not have one containing functor declaration.
    InvalidOwnerCardinality,
    /// The containing functor shell does not match its resolver provenance.
    InvalidOwnerProvenance,
    /// The final symbol allocation does not match the targeted projection.
    InvalidSymbolAssociation,
    /// The final definition allocation does not match the targeted symbol.
    InvalidDefinitionAssociation,
    /// A retained public association row differs from fresh derivation.
    InvalidAssociation,
}

impl fmt::Display for SourceNestedFraenkelFunctorOwnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidDependency => "nested Fraenkel functor owner dependency is invalid",
            Self::InvalidResolverProfile => {
                "nested Fraenkel functor owner resolver profile is invalid"
            }
            Self::InvalidOwnerCardinality => "nested Fraenkel functor owner cardinality is invalid",
            Self::InvalidOwnerProvenance => "nested Fraenkel functor owner provenance is invalid",
            Self::InvalidSymbolAssociation => {
                "nested Fraenkel functor owner symbol association is invalid"
            }
            Self::InvalidDefinitionAssociation => {
                "nested Fraenkel functor owner definition association is invalid"
            }
            Self::InvalidAssociation => "nested Fraenkel functor owner association is invalid",
        };
        formatter.write_str(message)
    }
}

impl Error for SourceNestedFraenkelFunctorOwnerError {}

/// Producer for the exact resolver-owned containing-functor owner handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourceNestedFraenkelFunctorOwnerProducer;

impl SourceNestedFraenkelFunctorOwnerProducer {
    /// Builds an immutable owner handoff from the exact validated resolver
    /// collection and canonical symbol/definition allocation path.
    pub fn build(
        ast: &SurfaceAst,
        module: &ModuleId,
        resolved: &SurfaceResolvedArena,
        resolver: &FraenkelGeneratorVariableSourceCollection,
    ) -> Result<SourceNestedFraenkelFunctorOwnerHandoff, SourceNestedFraenkelFunctorOwnerError>
    {
        let surface_fingerprint = ast.snapshot_text();
        if ast.source_id != resolver.source_id()
            || resolver.module() != module
            || resolved.source_id() != ast.source_id
            || resolved.module() != module
            || resolver.surface_fingerprint() != surface_fingerprint
            || resolved.validate_against(ast, module).is_err()
        {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDependency);
        }

        let fresh_resolver = FraenkelGeneratorVariableSourceCollector::new(ast, module, resolved)
            .map_err(|_| SourceNestedFraenkelFunctorOwnerError::InvalidDependency)?
            .collect()
            .map_err(|_| SourceNestedFraenkelFunctorOwnerError::InvalidDependency)?;
        if fresh_resolver != *resolver {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDependency);
        }

        let profile = exact_owner_profile(resolver)
            .ok_or(SourceNestedFraenkelFunctorOwnerError::InvalidResolverProfile)?;
        let shells = DeclarationShellCollector::new(ast, module).collect();
        let namespace = NamespacePath::new(module.path().as_str());
        let projections = SignatureProjectionExtractor::new(ast, &shells, namespace).extract();

        let functor_shells = shells
            .declarations()
            .iter()
            .filter(|shell| shell.kind() == DeclarationShellKind::FunctorDefinition)
            .collect::<Vec<_>>();
        if functor_shells.len() != 1 {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerCardinality);
        }
        let matching_shells = functor_shells
            .iter()
            .copied()
            .filter(|shell| {
                resolved.resolved_node_for(shell.node_id()) == Some(profile.functor_definition)
            })
            .collect::<Vec<_>>();
        if matching_shells.len() != 1 {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerCardinality);
        }
        let shell = matching_shells[0];
        let matching_projections = projections
            .iter()
            .filter(|projection| {
                projection.shell() == shell.id()
                    && projection.symbol_kind() == SymbolKind::Functor
                    && projection.definition_kind() == Some(DefinitionKind::Functor)
            })
            .collect::<Vec<_>>();
        if matching_projections.len() != 1 {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerCardinality);
        }
        let projection = matching_projections[0];

        let Some(parent_id) = shell.parent() else {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerProvenance);
        };
        let Some(parent) = shells.declaration(parent_id) else {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerProvenance);
        };
        validate_owner_provenance(shell, parent, module, resolved, profile, projection)?;

        let (symbols, allocations) =
            SymbolCollector::new(ast.source_id, module, &shells, &projections)
                .collect_targeted(Some(shell.id()), &[]);
        if !symbols.diagnostics().is_empty() || allocations.len() != 1 {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidSymbolAssociation);
        }
        let allocation = allocations
            .first()
            .expect("targeted collection has exactly one allocation");
        if allocation.shell != shell.id() {
            return Err(SourceNestedFraenkelFunctorOwnerError::InvalidSymbolAssociation);
        }

        let definition = validate_owner_allocation(&symbols, allocation, module, ast.source_id)?;

        let association = OwnerAssociation {
            source_id: ast.source_id,
            module_id: module.clone(),
            surface_fingerprint,
            definition_block: profile.definition_block,
            functor_definition: profile.functor_definition,
            declaration_shell: shell.id(),
            symbol: allocation.symbol.clone(),
            definition,
            contribution: allocation.contribution,
            origin: allocation.origin.clone(),
        };
        let dependencies = OwnerDependencies {
            version: SOURCE_NESTED_FRAENKEL_FUNCTOR_OWNER_VERSION,
            domain: SOURCE_NESTED_FRAENKEL_FUNCTOR_OWNER_DOMAIN,
            ast: ast.clone(),
            module: module.clone(),
            resolved: resolved.clone(),
            resolver: resolver.clone(),
            shells,
            projections,
            symbols,
            allocation: allocation.clone(),
        };
        Ok(SourceNestedFraenkelFunctorOwnerHandoff {
            association,
            dependencies,
        })
    }
}

#[derive(Debug, Clone, Copy)]
struct ExactOwnerProfile {
    definition_block: ResolvedNodeId,
    functor_definition: ResolvedNodeId,
}

fn exact_owner_profile(
    resolver: &FraenkelGeneratorVariableSourceCollection,
) -> Option<ExactOwnerProfile> {
    if resolver.bindings().len() != 3 || resolver.uses().len() != 2 {
        return None;
    }
    let binding_zero = resolver
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(0))?;
    let binding_one = resolver
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(1))?;
    let binding_two = resolver
        .bindings()
        .get(FraenkelGeneratorVariableBindingId::new(2))?;
    let bindings = [binding_zero, binding_one, binding_two];
    if bindings
        .iter()
        .enumerate()
        .any(|(index, binding)| binding.source_ordinal() != index)
        || binding_zero.comprehension() == binding_one.comprehension()
        || binding_one.comprehension() != binding_two.comprehension()
    {
        return None;
    }
    if bindings.iter().any(|binding| {
        binding.definition_block() != binding_zero.definition_block()
            || binding.functor_definition() != binding_zero.functor_definition()
    }) {
        return None;
    }

    let use_zero = resolver.uses().get(0)?;
    let use_one = resolver.uses().get(1)?;
    let uses = [use_zero, use_one];
    if uses.iter().enumerate().any(|(index, link)| {
        link.source_ordinal() != index
            || link.role_source_ordinal() != index
            || link.role() != FraenkelGeneratorVariableUseRole::Mapper
            || link.definition_block() != binding_zero.definition_block()
            || link.functor_definition() != binding_zero.functor_definition()
            || link.comprehension() != binding_zero.comprehension()
            || link.role_owner() != use_zero.role_owner()
    }) || use_zero.binding() != FraenkelGeneratorVariableBindingId::new(1)
        || use_one.binding() != FraenkelGeneratorVariableBindingId::new(2)
    {
        return None;
    }

    Some(ExactOwnerProfile {
        definition_block: binding_zero.definition_block(),
        functor_definition: binding_zero.functor_definition(),
    })
}

fn validate_owner_provenance(
    shell: &DeclarationShell,
    parent: &DeclarationShell,
    module: &ModuleId,
    resolved: &SurfaceResolvedArena,
    profile: ExactOwnerProfile,
    projection: &SymbolDeclarationProjection,
) -> Result<(), SourceNestedFraenkelFunctorOwnerError> {
    let shell_node = resolved.resolved_node_for(shell.node_id());
    let parent_node = resolved.resolved_node_for(parent.node_id());
    let Some(functor_node) = resolved.arena().node(profile.functor_definition) else {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerProvenance);
    };
    let Some(definition_block_node) = resolved.arena().node(profile.definition_block) else {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerProvenance);
    };
    if shell.kind() != DeclarationShellKind::FunctorDefinition
        || shell.module() != module
        || shell.recovered()
        || parent.kind() != DeclarationShellKind::DefinitionBlock
        || parent.module() != module
        || parent.recovered()
        || shell_node != Some(profile.functor_definition)
        || parent_node != Some(profile.definition_block)
        || !matches!(functor_node.kind(), SurfaceNodeKind::FunctorDefinition)
        || !matches!(
            definition_block_node.kind(),
            SurfaceNodeKind::DefinitionBlockItem
        )
        || projection.shell() != shell.id()
    {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidOwnerProvenance);
    }
    Ok(())
}

fn validate_owner_allocation(
    symbols: &SymbolCollectionResult,
    allocation: &OwnerAllocation,
    module: &ModuleId,
    source_id: SourceId,
) -> Result<DefinitionId, SourceNestedFraenkelFunctorOwnerError> {
    let symbol_entries = symbols
        .env()
        .symbols()
        .iter()
        .filter(|entry| entry.symbol() == &allocation.symbol)
        .collect::<Vec<_>>();
    if symbol_entries.len() != 1 {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidSymbolAssociation);
    }
    let symbol_entry = symbol_entries[0];
    if symbol_entry.kind() != SymbolKind::Functor
        || symbol_entry.contribution() != allocation.contribution
        || symbol_entry.origin() != &allocation.origin
        || symbol_entry.origin().is_recovered()
    {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidSymbolAssociation);
    }

    let contributions = symbols
        .env()
        .contributions()
        .iter()
        .filter(|entry| entry.id() == allocation.contribution)
        .collect::<Vec<_>>();
    if contributions.len() != 1 {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidSymbolAssociation);
    }
    let contribution = contributions[0];
    if contribution.module() != module
        || !matches!(
            contribution.kind(),
            ContributionKind::LocalSource { source_id: actual } if *actual == source_id
        )
        || !contribution
            .effects()
            .symbols()
            .contains(&allocation.symbol)
    {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidSymbolAssociation);
    }

    let Some(definition) = allocation.definition else {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDefinitionAssociation);
    };
    let definition_entries = symbols
        .env()
        .definitions()
        .iter()
        .filter(|entry| entry.symbol() == &allocation.symbol)
        .collect::<Vec<_>>();
    if definition_entries.len() != 1 {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDefinitionAssociation);
    }
    let definition_entry = definition_entries[0];
    if definition_entry.id() != definition
        || definition_entry.kind() != DefinitionKind::Functor
        || definition_entry.symbol() != &allocation.symbol
        || definition_entry.contribution() != allocation.contribution
        || definition_entry.origin() != &allocation.origin
        || definition_entry.origin().is_recovered()
        || definition_entry.conflict().is_some()
        || !contribution.effects().definitions().contains(&definition)
    {
        return Err(SourceNestedFraenkelFunctorOwnerError::InvalidDefinitionAssociation);
    }
    Ok(definition)
}

/// Parser-backed per-kind signature projection extractor.
#[derive(Debug, Clone)]
pub struct SignatureProjectionExtractor<'a> {
    ast: &'a SurfaceAst,
    shells: &'a DeclarationShellSet,
    namespace: NamespacePath,
}

impl<'a> SignatureProjectionExtractor<'a> {
    /// Creates a parser-backed projection extractor.
    #[must_use]
    pub fn new(
        ast: &'a SurfaceAst,
        shells: &'a DeclarationShellSet,
        namespace: NamespacePath,
    ) -> Self {
        Self {
            ast,
            shells,
            namespace,
        }
    }

    /// Collects source symbols, bounded synonym/antonym relations and synonym locus mismatches.
    #[must_use]
    pub fn collect(&self, module: &ModuleId) -> SymbolCollectionResult {
        let projections = self.extract();
        let collector = SymbolCollector::new(self.ast.source_id, module, self.shells, &projections);
        if self.namespace != NamespacePath::new(module.path().as_str())
            || *self.shells != DeclarationShellCollector::new(self.ast, module).collect()
            || SurfaceResolvedArena::lower(self.ast, module).is_err()
            || self.ast.node_views().any(|node| {
                node.is_recovered()
                    || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_))
                    || node.range().source_id != self.ast.source_id
                    || node.range().start > node.range().end
                    || node.children().iter().collect::<BTreeSet<_>>().len()
                        != node.children().len()
                    || node
                        .child_views()
                        .any(|child| !source_range_contains(node.range(), child.range()))
            })
        {
            return collector.collect();
        }
        let originals = self
            .shells
            .declarations()
            .iter()
            .filter_map(|shell| {
                let view = self.ast.node_view(shell.node_id())?;
                let pattern = match shell.kind() {
                    DeclarationShellKind::FunctorDefinition => {
                        first_child_matching(view, is_functor_pattern)?
                    }
                    DeclarationShellKind::PredicateDefinition => {
                        first_child_matching(view, is_predicate_pattern)?
                    }
                    _ => return None,
                };
                let key = self.bound_pattern_key(shell, view, pattern, true)?;
                Some((shell, key))
            })
            .collect::<Vec<_>>();
        let mut synonym_candidates = Vec::new();
        for shell in self
            .shells
            .declarations()
            .iter()
            .filter(|shell| shell.kind() == DeclarationShellKind::NotationAlias)
        {
            let Some(view) = self.ast.node_view(shell.node_id()) else {
                continue;
            };
            let children = view.child_views().collect::<Vec<_>>();
            let [synonym, alternate, separator, original, terminator] = children.as_slice() else {
                continue;
            };
            let relation = match synonym.as_token() {
                Some(token) if token.kind == SurfaceTokenKind::ReservedWord => {
                    match token.text.as_ref() {
                        "synonym" => RelationKind::Synonym,
                        "antonym" => RelationKind::Antonym,
                        _ => continue,
                    }
                }
                _ => continue,
            };
            let target_kind = if relation == RelationKind::Synonym {
                DeclarationShellKind::FunctorDefinition
            } else {
                DeclarationShellKind::PredicateDefinition
            };
            if !matches!(separator.as_token(), Some(token) if token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "for")
                || !matches!(terminator.as_token(), Some(token) if token.kind == SurfaceTokenKind::ReservedSymbol && token.text.as_ref() == ";")
                || alternate.kind() != &SurfaceNodeKind::NotationPattern
                || original.kind() != &SurfaceNodeKind::NotationPattern
            {
                continue;
            }
            let Some((alternate_key, alternate_loci)) =
                self.bound_pattern_key(shell, view, *alternate, true)
            else {
                continue;
            };
            let Some((original_key, original_loci)) =
                self.bound_pattern_key(shell, view, *original, true)
            else {
                continue;
            };
            let candidates = originals
                .iter()
                .filter(|(target, (key, _))| {
                    target.kind() == target_kind
                        && target.range().end <= shell.range().start
                        && self
                            .definition_context_block(target)
                            .is_some_and(|block| block.range().end <= shell.range().start)
                        && *key == original_key
                })
                .collect::<Vec<_>>();
            if let [(target, _)] = candidates.as_slice() {
                let bijective = alternate_loci.len() == 2
                    && original_loci.len() == 2
                    && alternate_loci
                        .iter()
                        .all(|locus| original_loci.contains(locus))
                    && alternate.children().len() == 3
                    && original.children().len() == 3
                    && self
                        .ast
                        .node_view(target.node_id())
                        .and_then(|target| {
                            first_child_matching(target, |node| {
                                is_functor_pattern(node) || is_predicate_pattern(node)
                            })
                        })
                        .is_some_and(|pattern| pattern.children().len() == 3);
                if bijective
                    || (relation == RelationKind::Synonym
                        && alternate_key.arity != original_key.arity)
                {
                    synonym_candidates.push((shell.id(), target.id(), bijective));
                }
            }
        }
        collector.collect_targeted(None, &synonym_candidates).0
    }

    /// Extracts concrete parser-backed projections for represented shell kinds.
    #[must_use]
    pub fn extract(&self) -> Vec<SymbolDeclarationProjection> {
        // Shell IDs are local to this collection. Replays must derive their own contexts.
        let mut contexts = BTreeMap::new();
        let mut projections = self
            .shells
            .declarations()
            .iter()
            .filter_map(|shell| self.extract_shell(shell, &mut contexts))
            .collect::<Vec<_>>();
        projections.sort_by(|left, right| {
            left.shell()
                .cmp(&right.shell())
                .then_with(|| left.primary_spelling().cmp(right.primary_spelling()))
                .then_with(|| left.symbol_kind().cmp(&right.symbol_kind()))
        });
        projections
    }

    fn extract_shell(
        &self,
        shell: &DeclarationShell,
        contexts: &mut BTreeMap<DeclarationShellId, String>,
    ) -> Option<SymbolDeclarationProjection> {
        let view = self.ast.node_view(shell.node_id())?;
        match shell.kind() {
            DeclarationShellKind::Theorem => {
                self.label_projection(shell, view, SymbolKind::Theorem, DefinitionKind::Theorem)
            }
            DeclarationShellKind::Lemma => {
                self.label_projection(shell, view, SymbolKind::Lemma, DefinitionKind::Lemma)
            }
            DeclarationShellKind::AttributeDefinition => self.pattern_projection(
                shell,
                view,
                is_attribute_pattern,
                (SymbolKind::Attribute, DefinitionKind::Attribute),
                SymbolOverloadPolicy::Overloadable,
                contexts,
            ),
            DeclarationShellKind::PredicateDefinition => self.pattern_projection(
                shell,
                view,
                is_predicate_pattern,
                (SymbolKind::Predicate, DefinitionKind::Predicate),
                SymbolOverloadPolicy::Overloadable,
                contexts,
            ),
            DeclarationShellKind::FunctorDefinition => self.pattern_projection(
                shell,
                view,
                is_functor_pattern,
                (SymbolKind::Functor, DefinitionKind::Functor),
                SymbolOverloadPolicy::Overloadable,
                contexts,
            ),
            DeclarationShellKind::ModeDefinition => self.pattern_projection(
                shell,
                view,
                is_mode_pattern,
                (SymbolKind::Mode, DefinitionKind::Mode),
                SymbolOverloadPolicy::Overloadable,
                contexts,
            ),
            DeclarationShellKind::StructureDefinition => self.pattern_projection(
                shell,
                view,
                is_structure_pattern,
                (SymbolKind::Structure, DefinitionKind::Structure),
                SymbolOverloadPolicy::NonOverloadable,
                contexts,
            ),
            DeclarationShellKind::AlgorithmDefinition => self.algorithm_projection(shell, view),
            DeclarationShellKind::AttributeRedefinition
            | DeclarationShellKind::PredicateRedefinition
            | DeclarationShellKind::FunctorRedefinition
            | DeclarationShellKind::FieldRedefinition
            | DeclarationShellKind::PropertyRedefinition => {
                self.redefinition_projection(shell, view)
            }
            DeclarationShellKind::NotationAlias => self.notation_alias_projection(shell, view),
            DeclarationShellKind::PropertyClause => self.property_projection(shell, view),
            DeclarationShellKind::StructureField | DeclarationShellKind::StructureProperty => {
                self.selector_projection(shell, view)
            }
            DeclarationShellKind::ExistentialRegistration
            | DeclarationShellKind::ConditionalRegistration
            | DeclarationShellKind::FunctorialRegistration
            | DeclarationShellKind::ReductionRegistration => {
                self.registration_projection(shell, view)
            }
            DeclarationShellKind::Placeholder
            | DeclarationShellKind::Reserve
            | DeclarationShellKind::DefinitionBlock
            | DeclarationShellKind::RegistrationBlock
            | DeclarationShellKind::ClaimBlock
            | DeclarationShellKind::InheritanceDefinition
            | DeclarationShellKind::VisibilityWrapper
            | DeclarationShellKind::PropertyImplementation => None,
        }
    }

    fn label_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
        symbol_kind: SymbolKind,
        definition_kind: DefinitionKind,
    ) -> Option<SymbolDeclarationProjection> {
        let spelling = label_before_colon(view)?;
        Some(
            SymbolDeclarationProjection::new(
                shell.id(),
                self.namespace.clone(),
                spelling,
                symbol_kind,
            )
            .with_definition_kind(definition_kind)
            .with_signature(parser_signature(
                view,
                symbol_kind,
                definition_kind,
                None,
                None,
            )),
        )
    }

    fn pattern_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
        is_pattern: fn(&SurfaceNodeKind) -> bool,
        (symbol_kind, definition_kind): (SymbolKind, DefinitionKind),
        overload_policy: SymbolOverloadPolicy,
        contexts: &mut BTreeMap<DeclarationShellId, String>,
    ) -> Option<SymbolDeclarationProjection> {
        let pattern = first_child_matching(view, is_pattern).unwrap_or(view);
        let spelling = if symbol_kind == SymbolKind::Attribute {
            preferred_symbol_spelling(pattern).unwrap_or_else(|| normalized_token_shape(pattern))
        } else {
            normalized_token_shape(pattern)
        };
        if spelling.is_empty() {
            return None;
        }
        let notation = normalized_token_shape(pattern);
        let arity = (|| {
            let identifier_loci_arity = |loci: &[(SurfaceTokenKind, &str)]| {
                if loci.is_empty()
                    || loci.len().is_multiple_of(2)
                    || !loci.iter().enumerate().all(|(index, (kind, text))| {
                        if index % 2 == 0 {
                            *kind == SurfaceTokenKind::Identifier && !text.is_empty()
                        } else {
                            *kind == SurfaceTokenKind::ReservedSymbol && *text == ","
                        }
                    })
                {
                    None
                } else {
                    Some(loci.len().div_ceil(2))
                }
            };
            let is_functor = shell.kind() == DeclarationShellKind::FunctorDefinition;
            if is_functor || shell.kind() == DeclarationShellKind::PredicateDefinition {
                let (definition_kind, pattern_kind) = if is_functor {
                    (
                        SurfaceNodeKind::FunctorDefinition,
                        SurfaceNodeKind::FunctorPattern,
                    )
                } else {
                    (
                        SurfaceNodeKind::PredicateDefinition,
                        SurfaceNodeKind::PredicatePattern,
                    )
                };
                if view.kind() != &definition_kind
                    || shell_context(self.shells, shell).recovered
                    || view.is_recovered()
                    || pattern.kind() != &pattern_kind
                    || pattern.is_recovered()
                    || view
                        .child_views()
                        .filter(|child| is_pattern(child.kind()))
                        .count()
                        != 1
                {
                    return None;
                }
                let tokens = pattern
                    .child_views()
                    .map(|child| {
                        if child.is_recovered() || !child.children().is_empty() {
                            return None;
                        }
                        child
                            .as_token()
                            .map(|token| (token.kind, token.text.as_ref()))
                    })
                    .collect::<Option<Vec<_>>>()?;
                if tokens.len() != pattern.children().len() {
                    return None;
                }
                let mut count = None;
                for (head, (kind, text)) in tokens.iter().enumerate() {
                    if !matches!(
                        kind,
                        SurfaceTokenKind::Identifier
                            | SurfaceTokenKind::UserSymbol
                            | SurfaceTokenKind::LexemeRun
                    ) || text.is_empty()
                    {
                        continue;
                    }
                    let mut arity = 0;
                    let mut valid = true;
                    for side in [&tokens[..head], &tokens[head + 1..]] {
                        let loci = match side {
                            [] => continue,
                            [
                                (SurfaceTokenKind::ReservedSymbol, "("),
                                loci @ ..,
                                (SurfaceTokenKind::ReservedSymbol, ")"),
                            ] => loci,
                            _ => side,
                        };
                        let Some(slots) = identifier_loci_arity(loci) else {
                            valid = false;
                            break;
                        };
                        arity += slots;
                    }
                    if valid {
                        let arity = u32::try_from(arity).ok()?;
                        if count.is_some_and(|previous| previous != arity) {
                            return None;
                        }
                        count = Some(arity);
                    }
                }
                if is_functor
                    && tokens.len() >= 3
                    && [&tokens[0], &tokens[tokens.len() - 1]]
                        .into_iter()
                        .all(|(kind, text)| {
                            matches!(
                                kind,
                                SurfaceTokenKind::Identifier
                                    | SurfaceTokenKind::UserSymbol
                                    | SurfaceTokenKind::LexemeRun
                            ) && !text.is_empty()
                        })
                {
                    let interior = &tokens[1..tokens.len() - 1];
                    let loci = match interior {
                        [
                            (SurfaceTokenKind::ReservedSymbol, "("),
                            loci @ ..,
                            (SurfaceTokenKind::ReservedSymbol, ")"),
                        ] => loci,
                        _ => interior,
                    };
                    if let Some(slots) = identifier_loci_arity(loci) {
                        let arity = u32::try_from(slots).ok()?;
                        if count.is_some_and(|previous| previous != arity) {
                            return None;
                        }
                        count = Some(arity);
                    }
                }
                return count;
            }
            let is_structure = shell.kind() == DeclarationShellKind::StructureDefinition;
            if is_structure || shell.kind() == DeclarationShellKind::ModeDefinition {
                let (definition_kind, pattern_kind) = if is_structure {
                    (
                        SurfaceNodeKind::StructureDefinition,
                        SurfaceNodeKind::StructurePattern,
                    )
                } else {
                    (
                        SurfaceNodeKind::ModeDefinition,
                        SurfaceNodeKind::ModePattern,
                    )
                };
                if view.kind() != &definition_kind
                    || shell_context(self.shells, shell).recovered
                    || view.is_recovered()
                    || pattern.kind() != &pattern_kind
                    || pattern.is_recovered()
                    || view
                        .child_views()
                        .filter(|child| is_pattern(child.kind()))
                        .count()
                        != 1
                {
                    return None;
                }
                let tokens = pattern
                    .child_views()
                    .map(|child| {
                        if child.is_recovered() || !child.children().is_empty() {
                            return None;
                        }
                        child
                            .as_token()
                            .map(|token| (token.kind, token.text.as_ref()))
                    })
                    .collect::<Option<Vec<_>>>()?;
                if tokens.len() != pattern.children().len() {
                    return None;
                }
                let [(kind, name), tail @ ..] = tokens.as_slice() else {
                    return None;
                };
                if !matches!(
                    kind,
                    SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
                ) || name.is_empty()
                {
                    return None;
                }
                let parameters = match tail {
                    [] => return Some(0),
                    [
                        (SurfaceTokenKind::ReservedWord, "of" | "over"),
                        parameters @ ..,
                    ] => parameters,
                    [
                        (SurfaceTokenKind::ReservedSymbol, "["),
                        parameters @ ..,
                        (SurfaceTokenKind::ReservedSymbol, "]"),
                    ] => parameters,
                    _ => return None,
                };
                return u32::try_from(identifier_loci_arity(parameters)?).ok();
            }
            if shell.kind() != DeclarationShellKind::AttributeDefinition
                || view.kind() != &SurfaceNodeKind::AttributeDefinition
                || shell_context(self.shells, shell).recovered
                || view.is_recovered()
                || pattern.kind() != &SurfaceNodeKind::AttributePattern
                || pattern.is_recovered()
                || view
                    .child_views()
                    .filter(|child| is_attribute_pattern(child.kind()))
                    .count()
                    != 1
            {
                return None;
            }
            let children = pattern.child_views().collect::<Vec<_>>();
            if children.len() != pattern.children().len() {
                return None;
            }
            let (name, prefix) = match children.as_slice() {
                [name] => (*name, None),
                [prefix, name] if prefix.kind() == &SurfaceNodeKind::ParameterPrefix => {
                    (*name, Some(*prefix))
                }
                _ => return None,
            };
            if name.is_recovered()
                || !name.children().is_empty()
                || !matches!(name.as_token(), Some(token) if matches!(token.kind, SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol) && !token.text.is_empty())
            {
                return None;
            }
            let Some(prefix) = prefix else {
                return Some(0);
            };
            if prefix.is_recovered() {
                return None;
            }
            let tokens = prefix
                .child_views()
                .map(|child| {
                    if child.is_recovered() || !child.children().is_empty() {
                        return None;
                    }
                    child
                        .as_token()
                        .map(|token| (token.kind, token.text.as_ref()))
                })
                .collect::<Option<Vec<_>>>()?;
            if tokens.len() != prefix.children().len() {
                return None;
            }
            let atoms = match tokens.as_slice() {
                [atom, (SurfaceTokenKind::ReservedSymbol, "-")] => std::slice::from_ref(atom),
                [
                    (SurfaceTokenKind::ReservedSymbol, "("),
                    atoms @ ..,
                    (SurfaceTokenKind::ReservedSymbol, ")"),
                    (SurfaceTokenKind::ReservedSymbol, "-"),
                ] => atoms,
                _ => return None,
            };
            if atoms.is_empty()
                || atoms.len() % 2 == 0
                || !atoms.iter().enumerate().all(|(index, (kind, text))| {
                    if index % 2 == 0 {
                        matches!(
                            kind,
                            SurfaceTokenKind::Identifier | SurfaceTokenKind::Numeral
                        ) && !text.is_empty()
                    } else {
                        *kind == SurfaceTokenKind::ReservedSymbol && *text == ","
                    }
                })
            {
                return None;
            }
            u32::try_from(atoms.len().div_ceil(2)).ok()
        })();
        let functor_signature_key = match (symbol_kind, definition_kind) {
            (SymbolKind::Functor, DefinitionKind::Functor)
            | (SymbolKind::Predicate, DefinitionKind::Predicate) => {
                self.functor_signature_key(shell, view, &notation, None, contexts)
            }
            _ => None,
        };
        let mut projection = SymbolDeclarationProjection::new(
            shell.id(),
            self.namespace.clone(),
            spelling,
            symbol_kind,
        )
        .with_definition_kind(definition_kind)
        .with_overload_policy(overload_policy)
        .with_signature(parser_signature(
            view,
            symbol_kind,
            definition_kind,
            Some(&notation),
            arity,
        ));
        if let Some(arity) = arity {
            projection = projection.with_arity(arity);
        }
        if let Some(key) = functor_signature_key {
            projection = projection.with_functor_signature_key(key);
        }
        if !notation.is_empty() {
            projection = projection.with_notation_spelling(notation);
        }
        if lexer_visible_pattern(pattern) {
            projection =
                projection.with_parser_backed_lexical_summary_kind(LexicalSummaryKind::Notation);
        }
        Some(projection)
    }

    fn functor_signature_key(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
        pattern: &str,
        arity: Option<u32>,
        contexts: &mut BTreeMap<DeclarationShellId, String>,
    ) -> Option<FunctorSignatureKey> {
        if view.kind() == &SurfaceNodeKind::FunctorDefinition {
            let return_type = first_child_matching(view, is_type_expression)?;
            let argument_context = match self.definition_context_block(shell) {
                Some(block) => contexts
                    .entry(block.id())
                    .or_insert_with(|| self.definition_context_key(block))
                    .clone(),
                None => "_".to_owned(),
            };
            return Some(FunctorSignatureKey {
                argument_context,
                pattern: pattern.to_owned(),
                arity,
                return_type: Some(normalized_token_shape(return_type)),
            });
        }
        let pattern = first_child_matching(view, is_predicate_pattern)?;
        self.bound_pattern_key(shell, view, pattern, false)
            .map(|(key, _)| key)
    }

    fn bound_pattern_key(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
        pattern: SurfaceNodeView<'_>,
        parenthesized: bool,
    ) -> Option<(FunctorSignatureKey, Vec<SurfaceNodeId>)> {
        let block = self
            .ast
            .node_view(self.definition_context_block(shell)?.node_id())?;
        if !block.children().contains(&view.id())
            || self.ast.node_views().any(|node| {
                source_range_contains(block.range(), node.range())
                    && (node.is_recovered()
                        || matches!(node.kind(), SurfaceNodeKind::ErrorRecovery(_)))
            })
        {
            return None;
        }
        let mut parameters = BTreeMap::new();
        for parameter in block
            .child_views()
            .take_while(|child| child.id() != view.id())
        {
            match parameter.kind() {
                SurfaceNodeKind::Token(_)
                | SurfaceNodeKind::PredicateDefinition
                | SurfaceNodeKind::FunctorDefinition => continue,
                SurfaceNodeKind::DefinitionParameter => {}
                _ => return None,
            }
            if parameter.range().end > view.range().start {
                return None;
            }
            for segment in parameter.child_views() {
                if let Some(token) = segment.as_token() {
                    if matches!(
                        (token.kind, token.text.as_ref()),
                        (SurfaceTokenKind::ReservedWord, "let")
                            | (SurfaceTokenKind::ReservedSymbol, "," | ";")
                    ) {
                        continue;
                    }
                    return None;
                }
                if segment.kind() != &SurfaceNodeKind::QualifiedVariableSegment {
                    return None;
                }
                let parts = segment.child_views().collect::<Vec<_>>();
                let (ty, names) = parts.split_last()?;
                let (be, names) = names.split_last()?;
                if ty.kind() != &SurfaceNodeKind::TypeExpression
                    || !matches!(be.as_token(), Some(token) if token.kind == SurfaceTokenKind::ReservedWord && token.text.as_ref() == "be")
                    || names.is_empty()
                    || names.len() % 2 == 0
                {
                    return None;
                }
                let heads = ty.child_views().collect::<Vec<_>>();
                let [head] = heads.as_slice() else {
                    return None;
                };
                if head.kind() != &SurfaceNodeKind::TypeHead {
                    return None;
                }
                let tokens = head.child_views().collect::<Vec<_>>();
                let [token] = tokens.as_slice() else {
                    return None;
                };
                let token = token.as_token()?;
                if token.kind != SurfaceTokenKind::ReservedWord
                    || !matches!(token.text.as_ref(), "set" | "object")
                {
                    return None;
                }
                for (index, name) in names.iter().enumerate() {
                    let binder = name.id();
                    let name = name.as_token()?;
                    if index % 2 == 1 {
                        if name.kind != SurfaceTokenKind::ReservedSymbol
                            || name.text.as_ref() != ","
                        {
                            return None;
                        }
                    } else if name.kind != SurfaceTokenKind::Identifier
                        || parameters
                            .insert(name.text.as_ref(), (binder, token.text.as_ref()))
                            .is_some()
                    {
                        return None;
                    }
                }
            }
        }
        let mut loci = Vec::new();
        let mut types = Vec::new();
        let mut skeleton = Vec::new();
        let mut notation = false;
        for child in pattern.child_views() {
            let token = child.as_token()?;
            let text = token.text.as_ref();
            if token.kind == SurfaceTokenKind::Identifier && parameters.contains_key(text) {
                let (binder, ty) = parameters[text];
                if loci.contains(&binder) {
                    return None;
                }
                loci.push(binder);
                skeleton.push(("locus", types.len().to_string()));
                types.push(ty);
            } else if token.kind == SurfaceTokenKind::ReservedSymbol && text == "," {
                skeleton.push(("comma", String::new()));
            } else if parenthesized
                && token.kind == SurfaceTokenKind::ReservedSymbol
                && matches!(text, "(" | ")")
            {
                skeleton.push((if text == "(" { "open" } else { "close" }, String::new()));
            } else if matches!(
                token.kind,
                SurfaceTokenKind::Identifier
                    | SurfaceTokenKind::UserSymbol
                    | SurfaceTokenKind::LexemeRun
            ) && !notation
            {
                notation = true;
                skeleton.push(("notation", text.to_owned()));
            } else {
                return None;
            }
        }
        let head = skeleton.iter().position(|(kind, _)| *kind == "notation")?;
        if [&skeleton[..head], &skeleton[head + 1..]]
            .iter()
            .any(|side| {
                let mut side = *side;
                if side.first().is_some_and(|(kind, _)| *kind == "open")
                    && side.last().is_some_and(|(kind, _)| *kind == "close")
                {
                    side = &side[1..side.len() - 1];
                    if side.is_empty() {
                        return true;
                    }
                }
                !side.is_empty()
                    && (side.len() % 2 == 0
                        || side.iter().enumerate().any(|(index, (kind, _))| {
                            *kind != if index % 2 == 0 { "locus" } else { "comma" }
                        }))
            })
        {
            return None;
        }
        skeleton.retain(|(kind, _)| !matches!(*kind, "open" | "close"));
        Some((
            FunctorSignatureKey {
                argument_context: format!("{types:?}"),
                pattern: format!("{skeleton:?}"),
                arity: u32::try_from(types.len()).ok(),
                return_type: None,
            },
            loci,
        ))
    }

    fn definition_context_key(&self, block: &DeclarationShell) -> String {
        let Some(block_view) = self.ast.node_view(block.node_id()) else {
            return "_".to_owned();
        };
        let excluded = self
            .shells
            .declarations()
            .iter()
            .filter(|candidate| candidate.id() != block.id())
            .filter(|candidate| source_range_contains(block.range(), candidate.range()))
            .filter(|candidate| excludes_from_definition_context(candidate.kind()))
            .map(DeclarationShell::range)
            .collect::<Vec<_>>();
        let context = normalized_token_shape_excluding_ranges(block_view, &excluded);
        if context.is_empty() {
            "_".to_owned()
        } else {
            context
        }
    }

    fn definition_context_block(&self, shell: &DeclarationShell) -> Option<&DeclarationShell> {
        let mut current = shell.parent();
        while let Some(id) = current {
            let context = self.shells.declaration(id)?;
            if context.kind() == DeclarationShellKind::DefinitionBlock {
                return Some(context);
            }
            current = context.parent();
        }
        None
    }

    fn algorithm_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
    ) -> Option<SymbolDeclarationProjection> {
        let mut header = view.child_views();
        let termination = header.next()?;
        let spelling = if termination.kind() == &SurfaceNodeKind::AlgorithmTerminationClause
            && view
                .child_views()
                .nth(3)
                .and_then(|node| node.as_token())
                .is_some_and(|token| token.text.as_ref() == ":")
        {
            let [terminating] = termination.children() else {
                return None;
            };
            let terminating = self.ast.node_view(*terminating)?.as_token()?;
            let keyword = header.next()?.as_token()?;
            let label = header.next()?.as_token()?;
            let colon = header.next()?.as_token()?;
            let name = header.next()?.as_token()?;
            if terminating.kind != SurfaceTokenKind::ReservedWord
                || terminating.text.as_ref() != "terminating"
                || keyword.kind != SurfaceTokenKind::ReservedWord
                || keyword.text.as_ref() != "algorithm"
                || label.kind != SurfaceTokenKind::Identifier
                || colon.kind != SurfaceTokenKind::ReservedSymbol
                || name.kind != SurfaceTokenKind::Identifier
            {
                return None;
            }
            name.text.to_string()
        } else {
            identifier_after_keyword(view, "algorithm")?
        };
        Some(
            SymbolDeclarationProjection::new(
                shell.id(),
                self.namespace.clone(),
                spelling,
                SymbolKind::Algorithm,
            )
            .with_definition_kind(DefinitionKind::Algorithm)
            .with_signature(parser_signature(
                view,
                SymbolKind::Algorithm,
                DefinitionKind::Algorithm,
                None,
                None,
            )),
        )
    }

    fn redefinition_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
    ) -> Option<SymbolDeclarationProjection> {
        let spelling = preferred_symbol_spelling(view)?;
        let notation = normalized_token_shape(view);
        let mut projection = SymbolDeclarationProjection::new(
            shell.id(),
            self.namespace.clone(),
            spelling,
            SymbolKind::Redefinition,
        )
        .with_definition_kind(DefinitionKind::Redefinition)
        .with_identity_slot(format!(
            "redefinition:{}",
            declaration_shell_kind_key(shell.kind())
        ))
        .with_signature(parser_signature(
            view,
            SymbolKind::Redefinition,
            DefinitionKind::Redefinition,
            Some(&notation),
            None,
        ));
        if !notation.is_empty() {
            projection = projection.with_notation_spelling(notation);
        }
        Some(projection)
    }

    fn notation_alias_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
    ) -> Option<SymbolDeclarationProjection> {
        let alias_kind = if first_reserved_word(view).as_deref() == Some("antonym") {
            (SymbolKind::Antonym, DefinitionKind::Antonym)
        } else {
            (SymbolKind::Synonym, DefinitionKind::Synonym)
        };
        let pattern = first_child_matching(view, is_notation_pattern).unwrap_or(view);
        let spelling = preferred_symbol_spelling(pattern)?;
        let notation = normalized_token_shape(pattern);
        let mut projection = SymbolDeclarationProjection::new(
            shell.id(),
            self.namespace.clone(),
            spelling,
            alias_kind.0,
        )
        .with_definition_kind(alias_kind.1)
        .with_identity_slot(format!("relation:{}", symbol_kind_key(alias_kind.0)))
        .with_signature(parser_signature(
            view,
            alias_kind.0,
            alias_kind.1,
            Some(&notation),
            None,
        ));
        if !notation.is_empty() {
            projection = projection.with_notation_spelling(notation);
        }
        if lexer_visible_pattern(pattern) {
            projection =
                projection.with_parser_backed_lexical_summary_kind(LexicalSummaryKind::Notation);
        }
        Some(projection)
    }

    fn property_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
    ) -> Option<SymbolDeclarationProjection> {
        let spelling = first_reserved_word(view).or_else(|| preferred_symbol_spelling(view))?;
        Some(
            SymbolDeclarationProjection::new(
                shell.id(),
                self.namespace.clone(),
                spelling,
                SymbolKind::Attribute,
            )
            .with_definition_kind(DefinitionKind::Attribute)
            .with_identity_slot("property-clause")
            .with_signature(parser_signature(
                view,
                SymbolKind::Attribute,
                DefinitionKind::Attribute,
                None,
                None,
            )),
        )
    }

    fn selector_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
    ) -> Option<SymbolDeclarationProjection> {
        // A user symbol in the field type is not the declared selector.
        let spelling = first_token_text(view, SurfaceTokenKind::Identifier)?;
        Some(
            SymbolDeclarationProjection::new(
                shell.id(),
                self.namespace.clone(),
                spelling,
                SymbolKind::Selector,
            )
            .with_definition_kind(DefinitionKind::Selector)
            .with_identity_slot(format!(
                "selector:{}",
                declaration_shell_kind_key(shell.kind())
            ))
            .with_signature(parser_signature(
                view,
                SymbolKind::Selector,
                DefinitionKind::Selector,
                None,
                None,
            )),
        )
    }

    fn registration_projection(
        &self,
        shell: &DeclarationShell,
        view: SurfaceNodeView<'_>,
    ) -> Option<SymbolDeclarationProjection> {
        let spelling = label_before_colon(view)?;
        let registration_kind = match shell.kind() {
            DeclarationShellKind::ReductionRegistration => RegistrationKind::Reduction,
            DeclarationShellKind::ExistentialRegistration
            | DeclarationShellKind::ConditionalRegistration
            | DeclarationShellKind::FunctorialRegistration => RegistrationKind::Cluster,
            _ => return None,
        };
        Some(
            SymbolDeclarationProjection::new(
                shell.id(),
                self.namespace.clone(),
                spelling,
                SymbolKind::Registration,
            )
            .with_registration_kind(registration_kind)
            .with_signature(parser_signature(
                view,
                SymbolKind::Registration,
                DefinitionKind::Registration,
                None,
                None,
            )),
        )
    }
}

/// Opaque declaration symbol collector.
#[derive(Debug, Clone)]
pub struct SymbolCollector<'a> {
    source_id: SourceId,
    module: &'a ModuleId,
    shells: &'a DeclarationShellSet,
    projections: &'a [SymbolDeclarationProjection],
}

impl<'a> SymbolCollector<'a> {
    /// Creates a symbol collector over declaration shells and explicit
    /// symbol-bearing projections.
    #[must_use]
    pub const fn new(
        source_id: SourceId,
        module: &'a ModuleId,
        shells: &'a DeclarationShellSet,
        projections: &'a [SymbolDeclarationProjection],
    ) -> Self {
        Self {
            source_id,
            module,
            shells,
            projections,
        }
    }

    /// Collects opaque symbol entries and duplicate/overload metadata.
    #[must_use]
    pub fn collect(self) -> SymbolCollectionResult {
        self.collect_targeted(None, &[]).0
    }

    /// Collects symbols while optionally retaining the allocation row for one
    /// already authenticated declaration shell. The public collection path
    /// remains a count- and environment-only result by passing no target.
    fn collect_targeted(
        self,
        target: Option<DeclarationShellId>,
        synonym_candidates: &[(DeclarationShellId, DeclarationShellId, bool)],
    ) -> (SymbolCollectionResult, Vec<OwnerAllocation>) {
        let mut indexes = SymbolEnvIndexes::default();
        let contribution = indexes.contributions.insert(
            self.module.clone(),
            ContributionKind::LocalSource {
                source_id: self.source_id,
            },
            self.contribution_anchor(),
        );

        let mut collected = Vec::new();
        let mut diagnostic_drafts = Vec::new();

        for projection in sorted_projections(self.projections) {
            let Some(shell) = self.shells.declaration(projection.shell()) else {
                diagnostic_drafts.push(DiagnosticDraft::missing_shell(projection, self.source_id));
                continue;
            };
            let context_recovered = shell_context(self.shells, shell).recovered;
            if !symbol_bearing_shell(shell.kind()) {
                if !suppress_dependent_diagnostic_for_recovered_shell(context_recovered) {
                    diagnostic_drafts.push(DiagnosticDraft::context_only(shell, projection));
                }
                continue;
            }
            collected.push(CollectedProjection::new(
                self.source_id,
                self.module,
                self.shells,
                shell,
                projection,
                contribution,
            ));
        }

        let conflicts = classify_conflicts(&collected, &mut diagnostic_drafts);
        let mut synonym_targets = BTreeMap::new();
        for (alias_shell, original_shell, bijective) in synonym_candidates {
            let Some(alias) = collected
                .iter()
                .find(|item| item.shell.id() == *alias_shell)
            else {
                continue;
            };
            let Some(original) = collected
                .iter()
                .find(|item| item.shell.id() == *original_shell)
            else {
                continue;
            };
            let (
                relation,
                alias_definition,
                original_kind,
                original_definition,
                original_shell_kind,
            ) = match alias.projection.symbol_kind() {
                SymbolKind::Synonym => (
                    RelationKind::Synonym,
                    DefinitionKind::Synonym,
                    SymbolKind::Functor,
                    DefinitionKind::Functor,
                    DeclarationShellKind::FunctorDefinition,
                ),
                SymbolKind::Antonym if *bijective => (
                    RelationKind::Antonym,
                    DefinitionKind::Antonym,
                    SymbolKind::Predicate,
                    DefinitionKind::Predicate,
                    DeclarationShellKind::PredicateDefinition,
                ),
                _ => continue,
            };
            if alias.recovered
                || original.recovered
                || conflicts.contains_key(&alias.symbol)
                || conflicts.contains_key(&original.symbol)
                || alias.projection.definition_kind() != Some(alias_definition)
                || original.projection.symbol_kind() != original_kind
                || original.projection.definition_kind() != Some(original_definition)
                || alias.projection.namespace() != original.projection.namespace()
                || alias.shell.kind() != DeclarationShellKind::NotationAlias
                || original.shell.kind() != original_shell_kind
                || [alias, original].iter().any(|item| {
                    item.origin.source_id() != self.source_id
                        || item.origin.module_id() != self.module
                        || item.origin.anchor() != &SourceAnchor::Range(item.shell.range())
                        || item.contribution != contribution
                })
            {
                continue;
            }
            if *bijective {
                synonym_targets.insert(alias.symbol.clone(), (relation, original.symbol.clone()));
                continue;
            }
            diagnostic_drafts.push(DiagnosticDraft {
                class: SymbolDiagnosticClass::SynonymLociMismatch,
                shell: Some(alias.shell.id()),
                spelling: alias.projection.primary_spelling().to_owned(),
                range: alias.shell.range(),
                candidates: vec![original.symbol.clone()],
                overload_key: None,
            });
        }
        let (diagnostics, diagnostic_by_group) = finalize_diagnostics(diagnostic_drafts);
        for diagnostic in &diagnostics {
            indexes
                .contributions
                .add_diagnostic(contribution, diagnostic.id());
        }

        let mut allocations = Vec::new();
        for item in &collected {
            if let Some(allocation) = self.insert_symbol(
                &mut indexes,
                item,
                conflicts.get(&item.symbol),
                target,
                synonym_targets.get(&item.symbol),
            ) {
                allocations.push(allocation);
            }
        }

        insert_overload_groups(&mut indexes, &collected, contribution, &diagnostic_by_group);

        (
            SymbolCollectionResult {
                env: SymbolEnv::new(self.module.clone(), indexes),
                diagnostics,
            },
            allocations,
        )
    }

    fn contribution_anchor(&self) -> SourceAnchor {
        self.shells
            .declarations()
            .iter()
            .find(|shell| shell.kind() != DeclarationShellKind::PropertyImplementation)
            .map(|shell| SourceAnchor::Range(shell.range()))
            .unwrap_or(SourceAnchor::Point {
                source_id: self.source_id,
                offset: 0,
            })
    }

    fn insert_symbol(
        &self,
        indexes: &mut SymbolEnvIndexes,
        item: &CollectedProjection,
        conflict: Option<&DeclarationConflictClass>,
        target: Option<DeclarationShellId>,
        synonym_target: Option<&(RelationKind, SymbolId)>,
    ) -> Option<OwnerAllocation> {
        let signature = item.signature.clone();
        let mut symbol_entry = SymbolEntry::new(
            item.symbol.clone(),
            item.projection.symbol_kind(),
            item.projection.namespace().clone(),
            item.projection.primary_spelling(),
            item.origin.clone(),
            item.contribution,
        )
        .with_visibility(item.visibility)
        .with_export_status(item.export_status)
        .with_signature(signature.clone());
        if let Some(notation) = &item.projection.notation_spelling {
            symbol_entry = symbol_entry.with_notation_spelling(notation.clone());
        }
        if let Some((relation, target)) = synonym_target {
            symbol_entry =
                symbol_entry.with_relations(vec![RelationMetadata::new(*relation, target.clone())]);
        }
        indexes.symbols.insert(symbol_entry);
        indexes
            .contributions
            .add_symbol(item.contribution, item.symbol.clone());
        if let Some((summary_kind, spelling)) = lexical_summary_projection(item) {
            let summary = indexes.lexical_summaries.insert(
                item.symbol.clone(),
                item.projection.namespace().clone(),
                spelling,
                summary_kind,
                item.projection.arity,
                item.contribution,
            );
            indexes
                .contributions
                .add_lexical_summary(item.contribution, summary);
        }

        let mut definition_id = None;
        if let Some(definition_kind) = item.projection.definition_kind() {
            let mut definition = DefinitionShell::new(
                item.symbol.clone(),
                definition_kind,
                item.origin.clone(),
                item.contribution,
            )
            .with_visibility(item.visibility)
            .with_signature(signature.clone());
            if let Some(arity) = item.projection.arity {
                definition = definition.with_arity(arity);
            }
            if let Some(notation) = &item.projection.notation_spelling {
                definition = definition.with_notation_shape(notation.clone());
            }
            if item.recovered {
                definition = definition.with_conflict(DeclarationConflictClass::RecoveredShell);
            } else if let Some(conflict) = conflict {
                definition = definition.with_conflict(conflict.clone());
            }
            let allocated_definition_id = indexes.definitions.insert(definition);
            definition_id = Some(allocated_definition_id);
            indexes
                .contributions
                .add_definition(item.contribution, allocated_definition_id);
        }

        if let Some(registration_kind) = item.projection.registration_kind() {
            let registration_id = indexes.registrations.insert(
                Some(item.symbol.clone()),
                registration_kind,
                signature,
                item.origin.clone(),
                item.contribution,
            );
            if let Some(registration) = indexes.registrations.get_mut(registration_id) {
                registration
                    .set_visibility(item.visibility)
                    .set_export_status(item.export_status);
            }
            indexes
                .contributions
                .add_registration(item.contribution, registration_id);
        }

        (target == Some(item.shell.id())).then(|| OwnerAllocation {
            shell: item.shell.id(),
            symbol: item.symbol.clone(),
            origin: item.origin.clone(),
            contribution: item.contribution,
            definition: definition_id,
        })
    }
}

#[derive(Debug, Clone)]
struct CollectedProjection<'a> {
    shell: &'a DeclarationShell,
    projection: &'a SymbolDeclarationProjection,
    selector_owner: Option<DeclarationShellId>,
    symbol: SymbolId,
    origin: SemanticOrigin,
    signature: SignatureShell,
    visibility: Visibility,
    export_status: ExportStatus,
    recovered: bool,
    contribution: SourceContributionId,
}

impl<'a> CollectedProjection<'a> {
    fn new(
        source_id: SourceId,
        module: &ModuleId,
        shells: &DeclarationShellSet,
        shell: &'a DeclarationShell,
        projection: &'a SymbolDeclarationProjection,
        contribution: SourceContributionId,
    ) -> Self {
        let context = shell_context(shells, shell);
        let selector_owner = selector_conflict_owner(shells, shell, projection.symbol_kind());
        let origin = shell_origin(source_id, module, shell, &context);
        let visibility = context.visibility;
        let export_status = shell_export_status(visibility, context.recovered);
        let symbol = symbol_id(module, shell, projection, contribution, &context);
        let signature = if context.recovered {
            default_signature(shell, projection, &context)
        } else {
            projection
                .signature
                .clone()
                .unwrap_or_else(|| default_signature(shell, projection, &context))
        };
        Self {
            shell,
            projection,
            selector_owner,
            symbol,
            origin,
            signature,
            visibility,
            export_status,
            recovered: context.recovered,
            contribution,
        }
    }

    fn conflict_key(&self) -> ConflictKey {
        ConflictKey {
            namespace: self.projection.namespace().clone(),
            spelling: self.projection.primary_spelling().to_owned(),
            kind: self.projection.symbol_kind(),
            selector_owner: self.selector_owner,
        }
    }

    fn overload_key(&self) -> OverloadKey {
        OverloadKey::new(
            self.projection.namespace().clone(),
            overload_spelling(self.projection),
            self.projection.symbol_kind(),
            self.projection.arity,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ConflictKey {
    namespace: NamespacePath,
    spelling: String,
    kind: SymbolKind,
    selector_owner: Option<DeclarationShellId>,
}

fn selector_conflict_owner(
    shells: &DeclarationShellSet,
    shell: &DeclarationShell,
    kind: SymbolKind,
) -> Option<DeclarationShellId> {
    if kind == SymbolKind::Attribute && shell.kind() == DeclarationShellKind::PropertyClause {
        // Algebraic properties belong to a declaration, not the module.
        // Checker also validates adjacency to the owner in the full AST.
        let block = shell.parent()?;
        let owner = shells.declarations().iter().rev().find(|prior| {
            prior.ordinal() < shell.ordinal()
                && prior.parent() == Some(block)
                && prior.kind() != DeclarationShellKind::PropertyClause
        })?;
        return (owner.kind() == DeclarationShellKind::FunctorDefinition).then_some(owner.id());
    }
    if kind == SymbolKind::Redefinition
        && matches!(
            shell.kind(),
            DeclarationShellKind::FieldRedefinition | DeclarationShellKind::PropertyRedefinition
        )
    {
        let mut current = shell.parent();
        while let Some(id) = current {
            let owner = shells.declaration(id)?;
            if owner.kind() == DeclarationShellKind::InheritanceDefinition {
                // Mappings refer to existing members. Repeating the child member
                // across correspondences is not a duplicate declaration; Checker
                // independently enforces complete, nonduplicated parent coverage.
                return Some(shell.id());
            }
            current = owner.parent();
        }
    }
    if kind != SymbolKind::Selector {
        return None;
    }

    let mut current = shell.parent();
    while let Some(id) = current {
        let context = shells.declaration(id)?;
        if context.kind() == DeclarationShellKind::StructureDefinition {
            return Some(id);
        }
        current = context.parent();
    }
    None
}

#[derive(Debug, Clone)]
struct DiagnosticDraft {
    class: SymbolDiagnosticClass,
    shell: Option<DeclarationShellId>,
    spelling: String,
    range: SourceRange,
    candidates: Vec<SymbolId>,
    overload_key: Option<OverloadKey>,
}

impl DiagnosticDraft {
    fn missing_shell(projection: &SymbolDeclarationProjection, source_id: SourceId) -> Self {
        Self {
            class: SymbolDiagnosticClass::MissingShell,
            shell: Some(projection.shell()),
            spelling: projection.primary_spelling().to_owned(),
            range: SourceRange {
                source_id,
                start: 0,
                end: 0,
            },
            candidates: Vec::new(),
            overload_key: None,
        }
    }

    fn context_only(shell: &DeclarationShell, projection: &SymbolDeclarationProjection) -> Self {
        Self {
            class: SymbolDiagnosticClass::ContextOnlyShell,
            shell: Some(shell.id()),
            spelling: projection.primary_spelling().to_owned(),
            range: shell.range(),
            candidates: Vec::new(),
            overload_key: None,
        }
    }

    fn duplicate(candidates: &[&CollectedProjection<'_>]) -> Self {
        let first = candidates[0];
        Self {
            class: SymbolDiagnosticClass::DuplicateDeclaration,
            shell: Some(first.shell.id()),
            spelling: first.projection.primary_spelling().to_owned(),
            range: first.shell.range(),
            candidates: sorted_symbols(candidates),
            overload_key: None,
        }
    }

    fn illegal_overload(
        candidates: &[&CollectedProjection<'_>],
        class: SymbolDiagnosticClass,
    ) -> Self {
        let first = candidates[0];
        Self {
            class,
            shell: Some(first.shell.id()),
            spelling: overload_spelling(first.projection),
            range: first.shell.range(),
            candidates: sorted_symbols(candidates),
            overload_key: Some(first.overload_key()),
        }
    }

    fn same_argument_signature_conflict(
        candidates: &[&CollectedProjection<'_>],
        class: SymbolDiagnosticClass,
    ) -> Self {
        let first = candidates[0];
        Self {
            class,
            shell: Some(first.shell.id()),
            spelling: overload_spelling(first.projection),
            range: first.shell.range(),
            candidates: candidates
                .iter()
                .map(|candidate| candidate.symbol.clone())
                .collect(),
            overload_key: Some(first.overload_key()),
        }
    }
}

fn classify_conflicts(
    collected: &[CollectedProjection<'_>],
    diagnostic_drafts: &mut Vec<DiagnosticDraft>,
) -> BTreeMap<SymbolId, DeclarationConflictClass> {
    let mut conflicts = classify_illegal_overload_groups(collected, diagnostic_drafts);
    conflicts.extend(classify_same_argument_signature_conflicts(
        collected,
        diagnostic_drafts,
    ));
    let mut groups: BTreeMap<ConflictKey, Vec<&CollectedProjection<'_>>> = BTreeMap::new();
    for item in collected {
        if suppress_dependent_diagnostic_for_recovered_shell(item.recovered) {
            continue;
        }
        if item.projection.overload_policy() == SymbolOverloadPolicy::Overloadable {
            continue;
        }
        groups.entry(item.conflict_key()).or_default().push(item);
    }

    for mut candidates in groups.into_values() {
        candidates.sort_by(collected_projection_cmp);
        if candidates.len() < 2 {
            continue;
        }
        if candidates
            .iter()
            .any(|candidate| conflicts.contains_key(&candidate.symbol))
        {
            continue;
        }

        diagnostic_drafts.push(DiagnosticDraft::duplicate(&candidates));
        for candidate in candidates {
            conflicts.insert(
                candidate.symbol.clone(),
                DeclarationConflictClass::DuplicateSpelling,
            );
        }
    }
    conflicts
}

fn classify_same_argument_signature_conflicts(
    collected: &[CollectedProjection<'_>],
    diagnostic_drafts: &mut Vec<DiagnosticDraft>,
) -> BTreeMap<SymbolId, DeclarationConflictClass> {
    let mut groups: BTreeMap<FunctorArgumentSignatureKey, Vec<&CollectedProjection<'_>>> =
        BTreeMap::new();
    for item in collected {
        if suppress_dependent_diagnostic_for_recovered_shell(item.recovered) {
            continue;
        }
        if item.projection.overload_policy() != SymbolOverloadPolicy::Overloadable {
            continue;
        }
        if !matches!(
            (
                item.projection.symbol_kind(),
                item.projection.definition_kind()
            ),
            (SymbolKind::Functor, Some(DefinitionKind::Functor))
                | (SymbolKind::Predicate, Some(DefinitionKind::Predicate))
        ) {
            continue;
        }
        let Some(key) = &item.projection.functor_signature_key else {
            continue;
        };
        groups
            .entry(key.argument_key(
                item.projection.namespace().clone(),
                item.projection.symbol_kind(),
                item.projection.primary_spelling().to_owned(),
            ))
            .or_default()
            .push(item);
    }

    let mut conflicts = BTreeMap::new();
    for mut candidates in groups.into_values() {
        candidates.sort_by(collected_projection_cmp);
        if candidates.len() < 2 {
            continue;
        }
        let mut return_keys = candidates
            .iter()
            .filter_map(|candidate| candidate.projection.functor_signature_key.as_ref())
            .map(|key| key.return_type.as_deref())
            .collect::<Vec<_>>();
        return_keys.sort_unstable();
        return_keys.dedup();
        let (diagnostic_class, conflict_class) = if return_keys.len() < 2 {
            (
                SymbolDiagnosticClass::SameSignatureDefinitionConflict,
                DeclarationConflictClass::SameSignatureDefinitionConflict,
            )
        } else {
            (
                SymbolDiagnosticClass::SameSignatureReturnConflict,
                DeclarationConflictClass::SameSignatureReturnConflict,
            )
        };

        diagnostic_drafts.push(DiagnosticDraft::same_argument_signature_conflict(
            &candidates,
            diagnostic_class,
        ));
        for candidate in candidates {
            conflicts.insert(candidate.symbol.clone(), conflict_class.clone());
        }
    }
    conflicts
}

fn classify_illegal_overload_groups(
    collected: &[CollectedProjection<'_>],
    diagnostic_drafts: &mut Vec<DiagnosticDraft>,
) -> BTreeMap<SymbolId, DeclarationConflictClass> {
    let mut groups: BTreeMap<OverloadKey, Vec<&CollectedProjection<'_>>> = BTreeMap::new();
    for item in collected {
        if suppress_dependent_diagnostic_for_recovered_shell(item.recovered) {
            continue;
        }
        if item.projection.overload_policy() == SymbolOverloadPolicy::IllegalGroup {
            groups.entry(item.overload_key()).or_default().push(item);
        }
    }

    let mut conflicts = BTreeMap::new();
    for mut candidates in groups.into_values() {
        candidates.sort_by(collected_projection_cmp);
        if candidates.len() < 2 {
            continue;
        }
        diagnostic_drafts.push(DiagnosticDraft::illegal_overload(
            &candidates,
            SymbolDiagnosticClass::IllegalOverloadGroup,
        ));
        for candidate in candidates {
            conflicts.insert(
                candidate.symbol.clone(),
                DeclarationConflictClass::IllegalOverloadGroup,
            );
        }
    }
    conflicts
}

fn insert_overload_groups(
    indexes: &mut SymbolEnvIndexes,
    collected: &[CollectedProjection<'_>],
    contribution: SourceContributionId,
    diagnostic_by_group: &BTreeMap<OverloadKey, DiagnosticAnchorId>,
) {
    let mut groups: BTreeMap<OverloadKey, Vec<SymbolId>> = BTreeMap::new();
    for item in collected {
        if matches!(
            item.projection.overload_policy(),
            SymbolOverloadPolicy::Overloadable | SymbolOverloadPolicy::IllegalGroup
        ) {
            groups
                .entry(item.overload_key())
                .or_default()
                .push(item.symbol.clone());
        }
    }

    for (key, mut candidates) in groups {
        candidates.sort();
        candidates.dedup();
        if candidates.len() < 2 {
            continue;
        }
        let diagnostic = diagnostic_by_group.get(&key).copied();
        let group_id = indexes.overloads.insert(key, candidates, contribution);
        if let Some(diagnostic) = diagnostic {
            indexes.overloads.add_diagnostic(group_id, diagnostic);
            indexes
                .contributions
                .add_diagnostic(contribution, diagnostic);
        }
        indexes
            .contributions
            .add_overload_group(contribution, group_id);
    }
}

fn finalize_diagnostics(
    mut drafts: Vec<DiagnosticDraft>,
) -> (
    Vec<SymbolDiagnostic>,
    BTreeMap<OverloadKey, DiagnosticAnchorId>,
) {
    for draft in &mut drafts {
        let mut seen = BTreeSet::new();
        draft
            .candidates
            .retain(|candidate| seen.insert(candidate.clone()));
    }
    drafts.sort_by(diagnostic_draft_cmp);
    let mut diagnostic_by_group = BTreeMap::new();
    let diagnostics = drafts
        .into_iter()
        .enumerate()
        .map(|(index, draft)| {
            let id = DiagnosticAnchorId::new(index);
            if let Some(overload_key) = draft.overload_key {
                diagnostic_by_group.insert(overload_key, id);
            }
            SymbolDiagnostic {
                id,
                class: draft.class,
                shell: draft.shell,
                spelling: draft.spelling,
                range: draft.range,
                candidates: draft.candidates,
            }
        })
        .collect();
    (diagnostics, diagnostic_by_group)
}

fn sorted_projections(
    projections: &[SymbolDeclarationProjection],
) -> Vec<&SymbolDeclarationProjection> {
    let mut sorted = projections.iter().collect::<Vec<_>>();
    sorted.sort_by(|left, right| {
        left.shell()
            .cmp(&right.shell())
            .then_with(|| left.namespace().cmp(right.namespace()))
            .then_with(|| left.primary_spelling().cmp(right.primary_spelling()))
            .then_with(|| left.symbol_kind().cmp(&right.symbol_kind()))
            .then_with(|| left.notation_spelling.cmp(&right.notation_spelling))
            .then_with(|| left.definition_kind.cmp(&right.definition_kind))
            .then_with(|| left.registration_kind.cmp(&right.registration_kind))
            .then_with(|| left.arity.cmp(&right.arity))
            .then_with(|| left.overload_policy.cmp(&right.overload_policy))
            .then_with(|| left.identity_slot.cmp(&right.identity_slot))
            .then_with(|| left.lexical_summary_kind.cmp(&right.lexical_summary_kind))
            .then_with(|| left.signature.cmp(&right.signature))
    });
    sorted
}

fn symbol_bearing_shell(kind: DeclarationShellKind) -> bool {
    matches!(
        kind,
        DeclarationShellKind::Theorem
            | DeclarationShellKind::Lemma
            | DeclarationShellKind::AttributeDefinition
            | DeclarationShellKind::PredicateDefinition
            | DeclarationShellKind::FunctorDefinition
            | DeclarationShellKind::ModeDefinition
            | DeclarationShellKind::StructureDefinition
            | DeclarationShellKind::AlgorithmDefinition
            | DeclarationShellKind::AttributeRedefinition
            | DeclarationShellKind::PredicateRedefinition
            | DeclarationShellKind::FunctorRedefinition
            | DeclarationShellKind::NotationAlias
            | DeclarationShellKind::PropertyClause
            | DeclarationShellKind::StructureField
            | DeclarationShellKind::StructureProperty
            | DeclarationShellKind::FieldRedefinition
            | DeclarationShellKind::PropertyRedefinition
            | DeclarationShellKind::ExistentialRegistration
            | DeclarationShellKind::ConditionalRegistration
            | DeclarationShellKind::FunctorialRegistration
            | DeclarationShellKind::ReductionRegistration
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ShellContext {
    visibility: Visibility,
    recovered: bool,
    structural_path: Vec<StructuralPathStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct StructuralPathStep {
    kind: DeclarationShellKind,
    sibling_ordinal: usize,
}

fn shell_context(shells: &DeclarationShellSet, shell: &DeclarationShell) -> ShellContext {
    let mut visibility = Visibility::Public;
    let mut recovered = false;
    let mut current = Some(shell.id());
    while let Some(id) = current {
        let Some(context_shell) = shells.declaration(id) else {
            break;
        };
        recovered = recovered
            || context_shell.recovered()
            || matches!(
                context_shell.visibility().state(),
                DeclarationShellVisibilityState::Recovered
            );
        if matches!(
            context_shell.visibility().state(),
            DeclarationShellVisibilityState::Private | DeclarationShellVisibilityState::Recovered
        ) {
            visibility = Visibility::Private;
        }
        current = context_shell.parent();
    }

    ShellContext {
        visibility,
        recovered,
        structural_path: structural_path(shells, shell),
    }
}

const fn shell_export_status(visibility: Visibility, recovered: bool) -> ExportStatus {
    if recovered {
        return ExportStatus::LocalOnly;
    }
    match visibility {
        Visibility::Public => ExportStatus::Exported,
        Visibility::Private => ExportStatus::LocalOnly,
    }
}

fn shell_origin(
    source_id: SourceId,
    module: &ModuleId,
    shell: &DeclarationShell,
    context: &ShellContext,
) -> SemanticOrigin {
    let origin = SemanticOrigin::new(
        source_id,
        module.clone(),
        SourceAnchor::Range(shell.range()),
        origin_structural_path(&context.structural_path),
    );
    if context.recovered {
        origin.recovered()
    } else {
        origin
    }
}

fn symbol_id(
    module: &ModuleId,
    shell: &DeclarationShell,
    projection: &SymbolDeclarationProjection,
    contribution: SourceContributionId,
    context: &ShellContext,
) -> SymbolId {
    let kind = symbol_kind_key(projection.symbol_kind());
    let namespace = escape_component(projection.namespace().as_str());
    let primary = escape_component(projection.primary_spelling());
    let notation = projection
        .notation_spelling
        .as_deref()
        .map(escape_component)
        .unwrap_or_else(|| "_".to_owned());
    let slot = identity_slot(projection);
    let owner = structural_path_key(&context.structural_path);
    let local = format!(
        concat!(
            "contribution={}:namespace={}:owner={}:shell={}:kind={}:",
            "name={}:notation={}:arity={}:definition={}:registration={}:policy={}:slot={}"
        ),
        contribution.index(),
        namespace,
        owner,
        declaration_shell_kind_key(shell.kind()),
        kind,
        primary,
        notation,
        projection
            .arity
            .map(|arity| arity.to_string())
            .unwrap_or_else(|| "_".to_owned()),
        projection
            .definition_kind
            .map(definition_kind_key)
            .unwrap_or("_"),
        projection
            .registration_kind
            .map(registration_kind_key)
            .unwrap_or("_"),
        overload_policy_key(projection.overload_policy),
        slot
    );
    let fqn = format!(
        "{}::{}::{}",
        module.package().as_str(),
        module.path().as_str(),
        local
    );
    SymbolId::new(
        module.clone(),
        LocalSymbolId::new(local),
        FullyQualifiedName::new(fqn),
    )
}

fn default_signature(
    shell: &DeclarationShell,
    projection: &SymbolDeclarationProjection,
    context: &ShellContext,
) -> SignatureShell {
    if context.recovered {
        SignatureShell::Malformed {
            class: "recovered-shell".to_owned(),
        }
    } else {
        SignatureShell::Opaque {
            schema: "symbol-collection-v1".to_owned(),
            payload: format!(
                "{}:{}:{}:{}",
                declaration_shell_kind_key(shell.kind()),
                projection.primary_spelling(),
                structural_path_key(&context.structural_path),
                identity_slot(projection)
            ),
        }
    }
}

fn parser_signature(
    view: SurfaceNodeView<'_>,
    symbol_kind: SymbolKind,
    definition_kind: DefinitionKind,
    notation: Option<&str>,
    arity: Option<u32>,
) -> SignatureShell {
    SignatureShell::Opaque {
        schema: "parser-signature-v1".to_owned(),
        payload: format!(
            "node={};symbol={};definition={};primary_tokens={};notation={};arity={};roles={}",
            surface_node_kind_key(view.kind()),
            symbol_kind_key(symbol_kind),
            definition_kind_key(definition_kind),
            normalized_token_shape(view),
            notation.unwrap_or("_"),
            arity
                .map(|arity| arity.to_string())
                .unwrap_or_else(|| "_".to_owned()),
            direct_structural_roles(view)
        ),
    }
}

fn lexical_summary_projection(
    item: &CollectedProjection<'_>,
) -> Option<(LexicalSummaryKind, String)> {
    if item.export_status == ExportStatus::LocalOnly
        || suppress_dependent_diagnostic_for_recovered_shell(item.recovered)
    {
        return None;
    }
    let kind = item.projection.lexical_summary_kind?;
    let spelling = if item.projection.symbol_kind() == SymbolKind::Attribute {
        item.projection.primary_spelling()
    } else {
        item.projection
            .notation_spelling()
            .unwrap_or_else(|| item.projection.primary_spelling())
    };
    Some((kind, spelling.to_owned()))
}

fn first_child_matching<'a>(
    view: SurfaceNodeView<'a>,
    matches_kind: fn(&SurfaceNodeKind) -> bool,
) -> Option<SurfaceNodeView<'a>> {
    view.child_views().find(|child| matches_kind(child.kind()))
}

fn label_before_colon(view: SurfaceNodeView<'_>) -> Option<String> {
    let tokens = flattened_tokens(view);
    tokens.windows(2).find_map(|window| {
        let (kind, text) = window[0];
        let (_, next) = window[1];
        if matches!(
            kind,
            SurfaceTokenKind::Identifier | SurfaceTokenKind::UserSymbol
        ) && next == ":"
        {
            Some(text.to_owned())
        } else {
            None
        }
    })
}

fn identifier_after_keyword(view: SurfaceNodeView<'_>, keyword: &str) -> Option<String> {
    let tokens = flattened_tokens(view);
    tokens.windows(2).find_map(|window| {
        let (_, text) = window[0];
        let (next_kind, next_text) = window[1];
        if text == keyword && next_kind == SurfaceTokenKind::Identifier {
            Some(next_text.to_owned())
        } else {
            None
        }
    })
}

fn preferred_symbol_spelling(view: SurfaceNodeView<'_>) -> Option<String> {
    first_token_text(view, SurfaceTokenKind::UserSymbol)
        .or_else(|| first_token_text(view, SurfaceTokenKind::LexemeRun))
        .or_else(|| first_token_text(view, SurfaceTokenKind::Identifier))
}

fn first_reserved_word(view: SurfaceNodeView<'_>) -> Option<String> {
    first_token_text(view, SurfaceTokenKind::ReservedWord)
}

fn first_token_text(view: SurfaceNodeView<'_>, kind: SurfaceTokenKind) -> Option<String> {
    flattened_tokens(view)
        .into_iter()
        .find_map(|(token_kind, text)| (token_kind == kind).then(|| text.to_owned()))
}

fn normalized_token_shape(view: SurfaceNodeView<'_>) -> String {
    flattened_tokens(view)
        .into_iter()
        .filter(|(kind, _)| {
            matches!(
                *kind,
                SurfaceTokenKind::Identifier
                    | SurfaceTokenKind::ReservedWord
                    | SurfaceTokenKind::ReservedSymbol
                    | SurfaceTokenKind::UserSymbol
                    | SurfaceTokenKind::LexemeRun
                    | SurfaceTokenKind::Numeral
            )
        })
        .map(|(_, text)| text)
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalized_token_shape_excluding_ranges(
    view: SurfaceNodeView<'_>,
    excluded_ranges: &[SourceRange],
) -> String {
    flattened_tokens_excluding_ranges(view, excluded_ranges)
        .into_iter()
        .filter(|(kind, _)| {
            matches!(
                *kind,
                SurfaceTokenKind::Identifier
                    | SurfaceTokenKind::ReservedWord
                    | SurfaceTokenKind::ReservedSymbol
                    | SurfaceTokenKind::UserSymbol
                    | SurfaceTokenKind::LexemeRun
                    | SurfaceTokenKind::Numeral
            )
        })
        .map(|(_, text)| text)
        .collect::<Vec<_>>()
        .join(" ")
}

fn lexer_visible_pattern(view: SurfaceNodeView<'_>) -> bool {
    flattened_tokens(view).into_iter().any(|(kind, _)| {
        matches!(
            kind,
            SurfaceTokenKind::UserSymbol | SurfaceTokenKind::LexemeRun
        )
    })
}

fn flattened_tokens(view: SurfaceNodeView<'_>) -> Vec<(SurfaceTokenKind, &str)> {
    let mut tokens = Vec::new();
    collect_tokens(view, &mut tokens);
    tokens
}

fn flattened_tokens_excluding_ranges<'a>(
    view: SurfaceNodeView<'a>,
    excluded_ranges: &[SourceRange],
) -> Vec<(SurfaceTokenKind, &'a str)> {
    let mut tokens = Vec::new();
    collect_tokens_excluding_ranges(view, excluded_ranges, &mut tokens);
    tokens
}

fn collect_tokens<'a>(view: SurfaceNodeView<'a>, tokens: &mut Vec<(SurfaceTokenKind, &'a str)>) {
    if let Some(token) = view.as_token() {
        tokens.push((token.kind, token.text.as_ref()));
        return;
    }
    for child in view.child_views() {
        collect_tokens(child, tokens);
    }
}

fn collect_tokens_excluding_ranges<'a>(
    view: SurfaceNodeView<'a>,
    excluded_ranges: &[SourceRange],
    tokens: &mut Vec<(SurfaceTokenKind, &'a str)>,
) {
    if excludes_from_definition_context_node(view.kind()) {
        return;
    }
    if excluded_ranges
        .iter()
        .any(|range| source_range_contains(*range, view.range()))
    {
        return;
    }
    if let Some(token) = view.as_token() {
        tokens.push((token.kind, token.text.as_ref()));
        return;
    }
    for child in view.child_views() {
        collect_tokens_excluding_ranges(child, excluded_ranges, tokens);
    }
}

fn source_range_contains(parent: SourceRange, child: SourceRange) -> bool {
    parent.source_id == child.source_id && parent.start <= child.start && child.end <= parent.end
}

fn direct_structural_roles(view: SurfaceNodeView<'_>) -> String {
    view.child_views()
        .filter(|child| child.kind().is_structural())
        .map(|child| surface_node_kind_key(child.kind()))
        .collect::<Vec<_>>()
        .join(",")
}

fn is_attribute_pattern(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::AttributePattern)
}

fn is_predicate_pattern(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::PredicatePattern)
}

fn is_functor_pattern(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::FunctorPattern)
}

fn is_type_expression(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::TypeExpression)
}

fn is_mode_pattern(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::ModePattern)
}

fn is_structure_pattern(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::StructurePattern)
}

fn is_notation_pattern(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::NotationPattern)
}

fn excludes_from_definition_context(kind: DeclarationShellKind) -> bool {
    matches!(
        kind,
        DeclarationShellKind::Theorem
            | DeclarationShellKind::Lemma
            | DeclarationShellKind::AttributeDefinition
            | DeclarationShellKind::PredicateDefinition
            | DeclarationShellKind::FunctorDefinition
            | DeclarationShellKind::ModeDefinition
            | DeclarationShellKind::StructureDefinition
            | DeclarationShellKind::AlgorithmDefinition
            | DeclarationShellKind::ExistentialRegistration
            | DeclarationShellKind::ConditionalRegistration
            | DeclarationShellKind::FunctorialRegistration
            | DeclarationShellKind::ReductionRegistration
            | DeclarationShellKind::AttributeRedefinition
            | DeclarationShellKind::PredicateRedefinition
            | DeclarationShellKind::FunctorRedefinition
            | DeclarationShellKind::NotationAlias
            | DeclarationShellKind::PropertyClause
            | DeclarationShellKind::StructureField
            | DeclarationShellKind::StructureProperty
            | DeclarationShellKind::InheritanceDefinition
            | DeclarationShellKind::FieldRedefinition
            | DeclarationShellKind::PropertyRedefinition
    )
}

fn excludes_from_definition_context_node(kind: &SurfaceNodeKind) -> bool {
    matches!(kind, SurfaceNodeKind::VisibilityMarker)
}

fn structural_path(
    shells: &DeclarationShellSet,
    shell: &DeclarationShell,
) -> Vec<StructuralPathStep> {
    let mut ids = Vec::new();
    let mut current = Some(shell.id());
    while let Some(id) = current {
        let Some(context_shell) = shells.declaration(id) else {
            break;
        };
        ids.push(id);
        current = context_shell.parent();
    }
    ids.reverse();
    ids.into_iter()
        .filter_map(|id| shells.declaration(id))
        .map(|context_shell| StructuralPathStep {
            kind: context_shell.kind(),
            sibling_ordinal: sibling_ordinal(shells, context_shell),
        })
        .collect()
}

fn sibling_ordinal(shells: &DeclarationShellSet, shell: &DeclarationShell) -> usize {
    shells
        .declarations()
        .iter()
        .filter(|candidate| candidate.parent() == shell.parent())
        .filter(|candidate| candidate.kind() != DeclarationShellKind::PropertyImplementation)
        .filter(|candidate| candidate.ordinal() <= shell.ordinal())
        .count()
        .saturating_sub(1)
}

fn origin_structural_path(path: &[StructuralPathStep]) -> Vec<u32> {
    path.iter()
        .flat_map(|step| {
            [
                declaration_shell_kind_code(step.kind),
                usize_to_u32(step.sibling_ordinal),
            ]
        })
        .collect()
}

fn structural_path_key(path: &[StructuralPathStep]) -> String {
    path.iter()
        .map(|step| {
            format!(
                "{}#{}",
                declaration_shell_kind_key(step.kind),
                step.sibling_ordinal
            )
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn identity_slot(projection: &SymbolDeclarationProjection) -> String {
    projection
        .identity_slot
        .as_deref()
        .map(escape_component)
        .unwrap_or_else(|| {
            format!(
                "{}:{}:{}:{}",
                overload_policy_key(projection.overload_policy),
                projection
                    .arity
                    .map(|arity| arity.to_string())
                    .unwrap_or_else(|| "_".to_owned()),
                projection
                    .definition_kind
                    .map(definition_kind_key)
                    .unwrap_or("_"),
                projection
                    .registration_kind
                    .map(registration_kind_key)
                    .unwrap_or("_")
            )
        })
}

fn escape_component(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(':', "\\c")
        .replace('|', "\\p")
        .replace('/', "\\s")
}

fn overload_spelling(projection: &SymbolDeclarationProjection) -> String {
    projection
        .notation_spelling
        .clone()
        .unwrap_or_else(|| projection.primary_spelling().to_owned())
}

fn sorted_symbols(candidates: &[&CollectedProjection<'_>]) -> Vec<SymbolId> {
    let mut symbols = candidates
        .iter()
        .map(|candidate| candidate.symbol.clone())
        .collect::<Vec<_>>();
    symbols.sort();
    symbols
}

fn collected_projection_cmp(
    left: &&CollectedProjection<'_>,
    right: &&CollectedProjection<'_>,
) -> Ordering {
    left.shell
        .ordinal()
        .cmp(&right.shell.ordinal())
        .then_with(|| left.symbol.cmp(&right.symbol))
}

fn diagnostic_draft_cmp(left: &DiagnosticDraft, right: &DiagnosticDraft) -> Ordering {
    range_key(left.range)
        .cmp(&range_key(right.range))
        .then_with(|| left.class.cmp(&right.class))
        .then_with(|| left.spelling.cmp(&right.spelling))
        .then_with(|| left.candidates.cmp(&right.candidates))
        .then_with(|| left.shell.cmp(&right.shell))
}

const fn range_key(range: SourceRange) -> (usize, usize) {
    (range.start, range.end)
}

fn usize_to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn symbol_kind_key(kind: SymbolKind) -> &'static str {
    match kind {
        SymbolKind::Predicate => "predicate",
        SymbolKind::Functor => "functor",
        SymbolKind::Mode => "mode",
        SymbolKind::Attribute => "attribute",
        SymbolKind::Structure => "structure",
        SymbolKind::Selector => "selector",
        SymbolKind::Registration => "registration",
        SymbolKind::Theorem => "theorem",
        SymbolKind::Lemma => "lemma",
        SymbolKind::Algorithm => "algorithm",
        SymbolKind::Scheme => "scheme",
        SymbolKind::Template => "template",
        SymbolKind::Synonym => "synonym",
        SymbolKind::Antonym => "antonym",
        SymbolKind::Redefinition => "redefinition",
        SymbolKind::Builtin => "builtin",
    }
}

fn definition_kind_key(kind: DefinitionKind) -> &'static str {
    match kind {
        DefinitionKind::Predicate => "predicate",
        DefinitionKind::Functor => "functor",
        DefinitionKind::Mode => "mode",
        DefinitionKind::Attribute => "attribute",
        DefinitionKind::Structure => "structure",
        DefinitionKind::Registration => "registration",
        DefinitionKind::Theorem => "theorem",
        DefinitionKind::Lemma => "lemma",
        DefinitionKind::Algorithm => "algorithm",
        DefinitionKind::Scheme => "scheme",
        DefinitionKind::Template => "template",
        DefinitionKind::Synonym => "synonym",
        DefinitionKind::Antonym => "antonym",
        DefinitionKind::Redefinition => "redefinition",
        DefinitionKind::Selector => "selector",
    }
}

fn registration_kind_key(kind: RegistrationKind) -> &'static str {
    match kind {
        RegistrationKind::Cluster => "cluster",
        RegistrationKind::Identify => "identify",
        RegistrationKind::Reduction => "reduction",
        RegistrationKind::Property => "property",
    }
}

fn overload_policy_key(policy: SymbolOverloadPolicy) -> &'static str {
    match policy {
        SymbolOverloadPolicy::NonOverloadable => "non-overloadable",
        SymbolOverloadPolicy::Overloadable => "overloadable",
        SymbolOverloadPolicy::IllegalGroup => "illegal-group",
    }
}

fn surface_node_kind_key(kind: &SurfaceNodeKind) -> String {
    format!("{:?}", kind.syntax_kind())
}

const fn declaration_shell_kind_code(kind: DeclarationShellKind) -> u32 {
    match kind {
        DeclarationShellKind::Placeholder => 0,
        DeclarationShellKind::Reserve => 1,
        DeclarationShellKind::Theorem => 2,
        DeclarationShellKind::Lemma => 3,
        DeclarationShellKind::DefinitionBlock => 4,
        DeclarationShellKind::RegistrationBlock => 5,
        DeclarationShellKind::ClaimBlock => 6,
        DeclarationShellKind::AttributeDefinition => 7,
        DeclarationShellKind::PredicateDefinition => 8,
        DeclarationShellKind::FunctorDefinition => 9,
        DeclarationShellKind::ModeDefinition => 10,
        DeclarationShellKind::StructureDefinition => 11,
        DeclarationShellKind::AlgorithmDefinition => 12,
        DeclarationShellKind::AttributeRedefinition => 13,
        DeclarationShellKind::PredicateRedefinition => 14,
        DeclarationShellKind::FunctorRedefinition => 15,
        DeclarationShellKind::NotationAlias => 16,
        DeclarationShellKind::PropertyClause => 17,
        DeclarationShellKind::StructureField => 18,
        DeclarationShellKind::StructureProperty => 19,
        DeclarationShellKind::InheritanceDefinition => 20,
        DeclarationShellKind::FieldRedefinition => 21,
        DeclarationShellKind::PropertyRedefinition => 22,
        DeclarationShellKind::ExistentialRegistration => 23,
        DeclarationShellKind::ConditionalRegistration => 24,
        DeclarationShellKind::FunctorialRegistration => 25,
        DeclarationShellKind::ReductionRegistration => 26,
        DeclarationShellKind::VisibilityWrapper => 27,
        DeclarationShellKind::PropertyImplementation => 28,
    }
}

fn declaration_shell_kind_key(kind: DeclarationShellKind) -> &'static str {
    match kind {
        DeclarationShellKind::Placeholder => "placeholder",
        DeclarationShellKind::Reserve => "reserve",
        DeclarationShellKind::Theorem => "theorem",
        DeclarationShellKind::Lemma => "lemma",
        DeclarationShellKind::DefinitionBlock => "definition-block",
        DeclarationShellKind::RegistrationBlock => "registration-block",
        DeclarationShellKind::ClaimBlock => "claim-block",
        DeclarationShellKind::AttributeDefinition => "attribute-definition",
        DeclarationShellKind::PredicateDefinition => "predicate-definition",
        DeclarationShellKind::FunctorDefinition => "functor-definition",
        DeclarationShellKind::ModeDefinition => "mode-definition",
        DeclarationShellKind::StructureDefinition => "structure-definition",
        DeclarationShellKind::AlgorithmDefinition => "algorithm-definition",
        DeclarationShellKind::AttributeRedefinition => "attribute-redefinition",
        DeclarationShellKind::PredicateRedefinition => "predicate-redefinition",
        DeclarationShellKind::FunctorRedefinition => "functor-redefinition",
        DeclarationShellKind::NotationAlias => "notation-alias",
        DeclarationShellKind::PropertyClause => "property-clause",
        DeclarationShellKind::StructureField => "structure-field",
        DeclarationShellKind::StructureProperty => "structure-property",
        DeclarationShellKind::InheritanceDefinition => "inheritance-definition",
        DeclarationShellKind::FieldRedefinition => "field-redefinition",
        DeclarationShellKind::PropertyRedefinition => "property-redefinition",
        DeclarationShellKind::ExistentialRegistration => "existential-registration",
        DeclarationShellKind::ConditionalRegistration => "conditional-registration",
        DeclarationShellKind::FunctorialRegistration => "functorial-registration",
        DeclarationShellKind::ReductionRegistration => "reduction-registration",
        DeclarationShellKind::VisibilityWrapper => "visibility-wrapper",
        DeclarationShellKind::PropertyImplementation => "property-implementation",
    }
}

/// Derives unpublished body-free token signatures for original public statements.
pub fn source_public_theorem_signature_candidates(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<Option<BTreeMap<SymbolId, SignatureShell>>, String> {
    let Some(formulas) =
        crate::labels::source_public_theorem_formula_candidates(ast, source, symbols)?
    else {
        return Ok(None);
    };
    let mut signatures = BTreeMap::new();
    for (owner, formula) in formulas {
        let mut pending = vec![formula];
        let mut payload = String::new();
        while let Some(id) = pending.pop() {
            let node = ast.node_view(id).expect("validated formula subtree");
            if let Some(token) = node.as_token() {
                if !matches!(
                    token.kind,
                    SurfaceTokenKind::Identifier
                        | SurfaceTokenKind::ReservedWord
                        | SurfaceTokenKind::ReservedSymbol
                        | SurfaceTokenKind::Numeral
                        | SurfaceTokenKind::LexemeRun
                        | SurfaceTokenKind::UserSymbol
                ) || token.text.is_empty()
                {
                    return Ok(None);
                }
                let Ok(length) = u32::try_from(token.text.len()) else {
                    return Ok(None);
                };
                payload.push_str(&format!(
                    "{}:{length}:{}",
                    token.kind.syntax_kind() as u16,
                    token.text
                ));
            }
            pending.extend(node.children().iter().rev().copied());
        }
        if payload.is_empty() {
            return Ok(None);
        }
        signatures.insert(
            owner,
            SignatureShell::Opaque {
                schema: "source-theorem-statement-tokens-v1".to_owned(),
                payload,
            },
        );
    }
    Ok(Some(signatures))
}

/// Projects unpublished original algorithm declarations without proof acceptance metadata.
pub fn source_public_algorithm_export_candidates(
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    identity: &mizar_artifact::module_summary::ModuleSummaryIdentity,
) -> Result<Option<Vec<mizar_artifact::module_summary::ExportedSymbolSummary>>, String> {
    let ast = validated_source_symbol_ast(source, symbols)?;
    identity
        .canonical_json()
        .map_err(|error| error.to_string())?;
    if identity.package_id != source.module().package().as_str()
        || identity.module_path != source.module().path().as_str()
    {
        return Err("export identity does not match source module".to_owned());
    }
    let children = |node: SurfaceNodeView<'_>, kind, count| {
        node.kind() == &kind && node.children().len() == count
    };
    let token = |node: SurfaceNodeView<'_>, kind, text: &str| {
        node.as_token()
            .is_some_and(|actual| actual.kind == kind && actual.text.as_ref() == text)
    };
    let root = ast.root_view().unwrap();
    let units = root
        .child_views()
        .filter(|node| !matches!(node.kind(), SurfaceNodeKind::Token(_)))
        .collect::<Vec<_>>();
    let [unit] = units.as_slice() else {
        return Ok(None);
    };
    if !matches!(root.kind(), SurfaceNodeKind::Root)
        || !children(*unit, SurfaceNodeKind::CompilationUnit, 1)
    {
        return Ok(None);
    }
    let list = unit.child_views().next().unwrap();
    if !matches!(list.kind(), SurfaceNodeKind::ItemList) {
        return Ok(None);
    }
    let shells = DeclarationShellCollector::new(&ast, source.module()).collect();
    let algorithms = symbols
        .symbols()
        .iter()
        .filter(|owner| owner.kind() == SymbolKind::Algorithm)
        .collect::<Vec<_>>();
    let items = list.child_views().collect::<Vec<_>>();
    if items.is_empty() {
        return Ok((shells.is_empty() && algorithms.is_empty()).then(Vec::new));
    }
    let [block] = items.as_slice() else {
        return Ok(None);
    };
    if !children(*block, SurfaceNodeKind::DefinitionBlockItem, 5) {
        return Ok(None);
    }
    let content = block.child_views().collect::<Vec<_>>();
    let parameter = content[1];
    if !token(content[0], SurfaceTokenKind::ReservedWord, "definition")
        || !token(content[3], SurfaceTokenKind::ReservedWord, "end")
        || !token(content[4], SurfaceTokenKind::ReservedSymbol, ";")
        || !children(parameter, SurfaceNodeKind::DefinitionParameter, 3)
    {
        return Ok(None);
    }
    let parameters = parameter.child_views().collect::<Vec<_>>();
    let segment = parameters[1];
    if !token(parameters[0], SurfaceTokenKind::ReservedWord, "let")
        || !token(parameters[2], SurfaceTokenKind::ReservedSymbol, ";")
        || !children(segment, SurfaceNodeKind::QualifiedVariableSegment, 3)
    {
        return Ok(None);
    }
    let segments = segment.child_views().collect::<Vec<_>>();
    let Some(formal) = segments[0]
        .as_token()
        .filter(|actual| actual.kind == SurfaceTokenKind::Identifier && !actual.text.is_empty())
    else {
        return Ok(None);
    };
    if !token(segments[1], SurfaceTokenKind::ReservedWord, "be")
        && !token(segments[1], SurfaceTokenKind::ReservedWord, "being")
    {
        return Ok(None);
    }
    let target = content[2];
    let algorithm = if matches!(target.kind(), SurfaceNodeKind::VisibleItem) {
        if target.children().len() != 2 {
            return Ok(None);
        }
        let visible = target.child_views().collect::<Vec<_>>();
        if !children(visible[0], SurfaceNodeKind::VisibilityMarker, 1) {
            return Ok(None);
        }
        let marker = visible[0].child_views().next().unwrap();
        if !token(marker, SurfaceTokenKind::ReservedWord, "public")
            && !token(marker, SurfaceTokenKind::ReservedWord, "private")
        {
            return Ok(None);
        }
        visible[1]
    } else {
        target
    };
    let parts = algorithm.child_views().collect::<Vec<_>>();
    let header = if let [termination, rest @ ..] = parts.as_slice()
        && matches!(
            termination.kind(),
            SurfaceNodeKind::AlgorithmTerminationClause
        ) {
        if termination.children().len() != 1
            || !token(
                termination.child_views().next().unwrap(),
                SurfaceTokenKind::ReservedWord,
                "terminating",
            )
        {
            return Ok(None);
        }
        rest
    } else {
        parts.as_slice()
    };
    let [
        keyword,
        name,
        formals,
        arrow,
        result_type,
        clauses @ ..,
        body,
        semi,
    ] = header
    else {
        return Ok(None);
    };
    if !matches!(algorithm.kind(), SurfaceNodeKind::AlgorithmDefinition)
        || !token(*keyword, SurfaceTokenKind::ReservedWord, "algorithm")
        || !matches!(name.as_token(), Some(actual) if actual.kind == SurfaceTokenKind::Identifier && !actual.text.is_empty())
        || !children(*formals, SurfaceNodeKind::AlgorithmParameters, 3)
        || !token(*arrow, SurfaceTokenKind::ReservedSymbol, "->")
        || !matches!(body.kind(), SurfaceNodeKind::AlgorithmBody)
        || !token(*semi, SurfaceTokenKind::ReservedSymbol, ";")
    {
        return Ok(None);
    }
    let formals = formals.child_views().collect::<Vec<_>>();
    if !token(formals[0], SurfaceTokenKind::ReservedSymbol, "(")
        || !token(
            formals[1],
            SurfaceTokenKind::Identifier,
            formal.text.as_ref(),
        )
        || !token(formals[2], SurfaceTokenKind::ReservedSymbol, ")")
    {
        return Ok(None);
    }
    for ty in [segments[2], *result_type] {
        if !children(ty, SurfaceNodeKind::TypeExpression, 1) {
            return Ok(None);
        }
        let head = ty.child_views().next().unwrap();
        if !children(head, SurfaceNodeKind::TypeHead, 1)
            || !token(
                head.child_views().next().unwrap(),
                SurfaceTokenKind::ReservedWord,
                "object",
            )
        {
            return Ok(None);
        }
    }
    if let [ensures] = clauses {
        if !children(*ensures, SurfaceNodeKind::AlgorithmEnsuresClause, 2) {
            return Ok(None);
        }
        let formula = ensures.child_views().collect::<Vec<_>>();
        if !token(formula[0], SurfaceTokenKind::ReservedWord, "ensures")
            || !children(formula[1], SurfaceNodeKind::FormulaExpression, 1)
        {
            return Ok(None);
        }
        let equality = formula[1].child_views().next().unwrap();
        if !children(equality, SurfaceNodeKind::BuiltinPredicateApplication, 3) {
            return Ok(None);
        }
        let operands = equality.child_views().collect::<Vec<_>>();
        if !token(operands[1], SurfaceTokenKind::ReservedSymbol, "=") {
            return Ok(None);
        }
        for (term, spelling) in [(operands[0], "result"), (operands[2], formal.text.as_ref())] {
            if !children(term, SurfaceNodeKind::TermExpression, 1) {
                return Ok(None);
            }
            let reference = term.child_views().next().unwrap();
            if !children(reference, SurfaceNodeKind::TermReference, 1)
                || !token(
                    reference.child_views().next().unwrap(),
                    SurfaceTokenKind::Identifier,
                    spelling,
                )
            {
                return Ok(None);
            }
        }
    } else if !clauses.is_empty() {
        return Ok(None);
    }
    let [_, algorithm_shell] = shells.declarations() else {
        return Ok(None);
    };
    let [owner] = algorithms.as_slice() else {
        return Ok(None);
    };
    let origin = shell_origin(
        ast.source_id,
        source.module(),
        algorithm_shell,
        &shell_context(&shells, algorithm_shell),
    );
    if !shells.exports().is_empty()
        || owner.origin() != &origin
        || !token(
            *name,
            SurfaceTokenKind::Identifier,
            owner.primary_spelling(),
        )
    {
        return Ok(None);
    }
    match (owner.visibility(), owner.export_status()) {
        (Visibility::Private, ExportStatus::LocalOnly) => return Ok(Some(Vec::new())),
        (Visibility::Public, ExportStatus::Exported) => {}
        _ => return Ok(None),
    }
    let mut tokens = flattened_tokens(parameter);
    for child in &parts[..parts.len() - 2] {
        tokens.extend(flattened_tokens(*child));
    }
    let range = algorithm_shell.range();
    let mut row = mizar_artifact::module_summary::ExportedSymbolSummary {
        origin_id: owner.symbol().fqn().as_str().to_owned(),
        fully_qualified_name: owner.symbol().fqn().as_str().to_owned(),
        namespace_path: owner
            .namespace()
            .as_str()
            .split('.')
            .map(str::to_owned)
            .collect(),
        visibility: "public".to_owned(),
        declaration_kind: "algorithm".to_owned(),
        source_range: mizar_artifact::module_summary::SourceRangeSummary {
            start_byte: u64::try_from(range.start)
                .map_err(|_| "source algorithm range start exceeds u64".to_owned())?,
            end_byte: u64::try_from(range.end)
                .map_err(|_| "source algorithm range end exceeds u64".to_owned())?,
        },
        rendered_signature: tokens
            .into_iter()
            .map(|(_, text)| text)
            .collect::<Vec<_>>()
            .join(" "),
        interface_fingerprint: mizar_session::Hash::from_bytes([0; mizar_session::Hash::BYTE_LEN]),
        proof_status: None,
    };
    row.interface_fingerprint = row
        .compute_interface_fingerprint(
            mizar_artifact::module_summary::current_schema_version(),
            identity,
        )
        .map_err(|error| error.to_string())?;
    Ok(Some(vec![row]))
}

/// Projects unpublished original public theorem rows without proof acceptance metadata.
pub fn source_public_theorem_export_candidates(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    identity: &mizar_artifact::module_summary::ModuleSummaryIdentity,
) -> Result<Option<Vec<mizar_artifact::module_summary::ExportedSymbolSummary>>, String> {
    let Some(formulas) =
        crate::labels::source_public_theorem_formula_candidates(ast, source, symbols)?
    else {
        return Ok(None);
    };
    render_theorem_headers(ast, source, symbols, identity, formulas)
}

// Render already selected original declarations. Eligibility belongs to each producer.
pub(crate) fn render_theorem_headers(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
    identity: &mizar_artifact::module_summary::ModuleSummaryIdentity,
    formulas: BTreeMap<SymbolId, SurfaceNodeId>,
) -> Result<Option<Vec<mizar_artifact::module_summary::ExportedSymbolSummary>>, String> {
    identity
        .canonical_json()
        .map_err(|error| error.to_string())?;
    if identity.package_id != source.module().package().as_str()
        || identity.module_path != source.module().path().as_str()
    {
        return Err("export identity does not match source module".to_owned());
    }
    let shells = DeclarationShellCollector::new(ast, source.module()).collect();
    let mut rows = Vec::new();
    for (symbol, formula) in formulas {
        let Some(owner) = symbols.symbols().get(&symbol) else {
            return Ok(None);
        };
        let (shell_kind, declaration_kind) = match owner.kind() {
            SymbolKind::Theorem => (DeclarationShellKind::Theorem, "theorem"),
            SymbolKind::Lemma => (DeclarationShellKind::Lemma, "lemma"),
            _ => return Ok(None),
        };
        let mut matching = shells.declarations().iter().filter(|shell| {
            shell.kind() == shell_kind
                && shell_origin(
                    ast.source_id,
                    source.module(),
                    shell,
                    &shell_context(&shells, shell),
                ) == *owner.origin()
        });
        let Some(shell) = matching.next() else {
            return Ok(None);
        };
        if matching.next().is_some() {
            return Ok(None);
        }
        let Some(item) = ast.node_view(shell.node_id()) else {
            return Ok(None);
        };
        if item.is_recovered() || item.children().iter().filter(|id| **id == formula).count() != 1 {
            return Ok(None);
        }
        let mut tokens = Vec::new();
        for child in item.children() {
            let mut pending = vec![*child];
            while let Some(id) = pending.pop() {
                let Some(node) = ast.node_view(id) else {
                    return Ok(None);
                };
                if node.is_recovered() {
                    return Ok(None);
                }
                if let Some(token) = node.as_token() {
                    if !matches!(
                        token.kind,
                        SurfaceTokenKind::Identifier
                            | SurfaceTokenKind::ReservedWord
                            | SurfaceTokenKind::ReservedSymbol
                            | SurfaceTokenKind::Numeral
                            | SurfaceTokenKind::LexemeRun
                            | SurfaceTokenKind::UserSymbol
                    ) || token.text.is_empty()
                    {
                        return Ok(None);
                    }
                    tokens.push(token.text.as_ref());
                }
                pending.extend(node.children().iter().rev().copied());
            }
            if *child == formula {
                break;
            }
        }
        if tokens.is_empty() {
            return Ok(None);
        }
        let range = shell.range();
        if range.source_id != ast.source_id || range.start > range.end {
            return Ok(None);
        }
        let mut row = mizar_artifact::module_summary::ExportedSymbolSummary {
            origin_id: owner.symbol().fqn().as_str().to_owned(),
            fully_qualified_name: owner.symbol().fqn().as_str().to_owned(),
            namespace_path: owner
                .namespace()
                .as_str()
                .split('.')
                .map(str::to_owned)
                .collect(),
            visibility: "public".to_owned(),
            declaration_kind: declaration_kind.to_owned(),
            source_range: mizar_artifact::module_summary::SourceRangeSummary {
                start_byte: u64::try_from(range.start)
                    .map_err(|_| "source theorem range start exceeds u64".to_owned())?,
                end_byte: u64::try_from(range.end)
                    .map_err(|_| "source theorem range end exceeds u64".to_owned())?,
            },
            rendered_signature: tokens.join(" "),
            interface_fingerprint: mizar_session::Hash::from_bytes(
                [0; mizar_session::Hash::BYTE_LEN],
            ),
            proof_status: None,
        };
        row.interface_fingerprint = row
            .compute_interface_fingerprint(
                mizar_artifact::module_summary::current_schema_version(),
                identity,
            )
            .map_err(|error| error.to_string())?;
        rows.push(row);
    }
    rows.sort_by(|left, right| {
        left.fully_qualified_name
            .cmp(&right.fully_qualified_name)
            .then_with(|| left.origin_id.cmp(&right.origin_id))
    });
    Ok(Some(rows))
}

/// Composes original theorem semantics, signatures, labels and citation dependencies.
pub fn source_theorem_module_candidates(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<Option<(crate::resolved_ast::ResolvedAst, SymbolEnv)>, String> {
    let Some(resolved) = crate::resolved_ast::source_theorem_resolved_ast(ast, source, symbols)?
    else {
        return Ok(None);
    };
    let Some(signatures) = source_public_theorem_signature_candidates(ast, source, symbols)? else {
        return Ok(None);
    };
    let Some(labels) =
        crate::labels::source_theorem_label_reference_candidates(ast, source, symbols)?
    else {
        return Ok(None);
    };
    let mut indexes = SymbolEnvIndexes {
        imports: symbols.imports().clone(),
        exports: symbols.exports().clone(),
        symbols: crate::env::SymbolIndex::new(),
        labels: labels.index().clone(),
        definitions: crate::env::DefinitionIndex::new(),
        overloads: symbols.overloads().clone(),
        registrations: symbols.registrations().clone(),
        lexical_summaries: symbols.lexical_summaries().clone(),
        namespace_graph: symbols.namespace_graph().clone(),
        declaration_dependencies: symbols.declaration_dependencies().clone(),
        contributions: symbols.contributions().clone(),
        module_summaries: symbols.module_summaries().clone(),
    };
    for label in indexes.labels.iter() {
        if indexes.contributions.get(label.contribution()).is_none() {
            return Ok(None);
        }
        indexes
            .contributions
            .add_label(label.contribution(), label.origin_path().clone());
    }
    let shells = DeclarationShellCollector::new(ast, source.module()).collect();
    let mut dependencies: BTreeMap<SymbolId, Vec<crate::env::DeclarationDependencyId>> =
        BTreeMap::new();
    for (_, reference) in resolved.label_refs().iter() {
        let crate::resolved_ast::LabelResolution::Resolved(target) = reference.resolution() else {
            return Ok(None);
        };
        if indexes
            .labels
            .get(target.origin())
            .is_none_or(|label| label.kind() != target.kind())
        {
            return Ok(None);
        }
        let [theorem, _, _] = reference.origin().structural_path() else {
            return Ok(None);
        };
        let mut owners = shells.declarations().iter().filter(|shell| {
            shell.node_id().index() == *theorem as usize
                && matches!(
                    shell.kind(),
                    DeclarationShellKind::Theorem | DeclarationShellKind::Lemma
                )
        });
        let Some(shell) = owners.next() else {
            return Ok(None);
        };
        if owners.next().is_some() {
            return Ok(None);
        }
        let context = shell_context(&shells, shell);
        let origin = shell_origin(ast.source_id, source.module(), shell, &context);
        let kind = match shell.kind() {
            DeclarationShellKind::Theorem => SymbolKind::Theorem,
            DeclarationShellKind::Lemma => SymbolKind::Lemma,
            _ => unreachable!(),
        };
        let mut owners = symbols
            .symbols()
            .iter()
            .filter(|entry| entry.kind() == kind && entry.origin() == &origin);
        let Some(owner) = owners.next() else {
            return Ok(None);
        };
        if owners.next().is_some()
            || indexes.contributions.get(owner.contribution()).is_none()
            || symbols
                .definitions()
                .by_symbol(owner.symbol())
                .is_none_or(|definition| definition.contribution() != owner.contribution())
        {
            return Ok(None);
        }
        let edge = indexes.declaration_dependencies.insert(
            crate::env::DependencyEndpoint::Symbol(owner.symbol().clone()),
            crate::env::DependencyEndpoint::Label(target.origin().clone()),
            crate::env::DeclarationDependencyKind::LabelCitation,
            SourceAnchor::Range(reference.site().range()),
            owner.contribution(),
        );
        indexes
            .contributions
            .add_declaration_dependency(owner.contribution(), edge);
        dependencies
            .entry(owner.symbol().clone())
            .or_default()
            .push(edge);
    }
    let mut remaining = signatures.clone();
    for entry in symbols.symbols().iter() {
        let mut entry = entry.clone();
        if entry.visibility() == Visibility::Public {
            let Some(signature) = remaining.remove(entry.symbol()) else {
                return Ok(None);
            };
            entry = entry.with_signature(signature);
        }
        indexes.symbols.insert(entry);
    }
    if !remaining.is_empty() {
        return Ok(None);
    }
    let mut remaining = signatures;
    let mut definitions = symbols.definitions().iter().collect::<Vec<_>>();
    definitions.sort_by_key(|entry| entry.id().index());
    for entry in definitions {
        let mut all_dependencies = entry.dependencies().to_vec();
        all_dependencies.extend(dependencies.remove(entry.symbol()).unwrap_or_default());
        let mut shell = DefinitionShell::new(
            entry.symbol().clone(),
            entry.kind(),
            entry.origin().clone(),
            entry.contribution(),
        )
        .with_visibility(entry.visibility())
        .with_parameters(entry.parameters().to_vec())
        .with_binders(entry.binders().to_vec())
        .with_dependencies(all_dependencies);
        if let Some(arity) = entry.arity() {
            shell = shell.with_arity(arity);
        }
        if let Some(notation) = entry.notation_shape() {
            shell = shell.with_notation_shape(notation);
        }
        if let Some(doc) = entry.doc_attachment() {
            shell = shell.with_doc_attachment(doc.clone());
        }
        if let Some(conflict) = entry.conflict() {
            shell = shell.with_conflict(conflict.clone());
        }
        let signature = if entry.visibility() == Visibility::Public {
            let Some(signature) = remaining.remove(entry.symbol()) else {
                return Ok(None);
            };
            Some(signature)
        } else {
            entry.signature().cloned()
        };
        if let Some(signature) = signature {
            shell = shell.with_signature(signature);
        }
        if indexes.definitions.insert(shell) != entry.id() {
            return Ok(None);
        }
    }
    if !remaining.is_empty() || !dependencies.is_empty() {
        return Ok(None);
    }
    Ok(Some((
        resolved,
        SymbolEnv::new(symbols.module_id().clone(), indexes),
    )))
}

/// Constructs the original structural arena and unaugmented source collector environment.
pub fn source_theorem_module_original_inputs(
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<Option<(SurfaceResolvedArena, SymbolEnv)>, String> {
    let shells = DeclarationShellCollector::new(ast, module).collect();
    let collected =
        SignatureProjectionExtractor::new(ast, &shells, NamespacePath::new(module.path().as_str()))
            .collect(module);
    if !collected.diagnostics().is_empty() {
        return Ok(None);
    }
    let arena = SurfaceResolvedArena::lower(ast, module).map_err(|error| error.to_string())?;
    Ok(Some((arena, collected.into_env())))
}

/// Projects bounded source-shaped semantics from the genuine theorem module pair.
pub fn source_theorem_module_semantic_payload(
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<Option<(crate::resolved_ast::ResolvedAst, SymbolEnv, Vec<u8>)>, String> {
    let domain = b"mizar-resolve/source-theorem-module-semantics/v1\0";
    let mut size = domain.len();
    for field in [module.package().as_str(), module.path().as_str()] {
        let Some(next) = u64::try_from(field.len())
            .ok()
            .and_then(|_| size.checked_add(8))
            .and_then(|size| size.checked_add(field.len()))
        else {
            return Ok(None);
        };
        if next > 32 * 1024 * 1024 {
            return Ok(None);
        }
        size = next;
    }
    let Some((source, original)) = source_theorem_module_original_inputs(ast, module)? else {
        return Ok(None);
    };
    Ok(source_theorem_module_candidates(ast, &source, &original)?.and_then(|(resolved, env)| {
        use crate::resolved_ast::{LabelKind, LabelResolution, NameResolution, NodeReferenceKey,
            NodeResolutionState, RecoveryState};
        if resolved.module_id() != module || env.module_id() != module
            || resolved.source_id() != ast.source_id
            || resolved.imports().imports().next().is_some()
            || resolved.imports().exports().next().is_some()
            || !resolved.imports().canonical_import_modules().is_empty()
            || !env.imports().is_empty() || !env.exports().is_empty()
            || !env.overloads().is_empty() || !env.registrations().is_empty()
            || !env.lexical_summaries().is_empty() || !env.namespace_graph().is_empty()
            || !env.module_summaries().is_empty() { return None; }
        let scalar = |bytes: &mut Vec<u8>, value: usize| -> Option<()> {
            let value = u64::try_from(value).ok()?;
            if bytes.len().checked_add(8)? > 32 * 1024 * 1024 { return None; }
            bytes.extend_from_slice(&value.to_le_bytes());
            Some(())
        };
        let text = |bytes: &mut Vec<u8>, value: &str| -> Option<()> {
            if bytes.len().checked_add(8)?.checked_add(value.len())? > 32 * 1024 * 1024 { return None; }
            scalar(bytes, value.len())?;
            bytes.extend_from_slice(value.as_bytes());
            Some(())
        };
        let origin = |bytes: &mut Vec<u8>, value: &SemanticOrigin| -> Option<()> {
            if value.module_id() != module || value.is_recovered() || value.import_edge().is_some() { return None; }
            scalar(bytes, value.structural_path().len())?;
            for part in value.structural_path() { scalar(bytes, usize::try_from(*part).ok()?)?; }
            Some(())
        };
        let fqn = |bytes: &mut Vec<u8>, value: &SymbolId| -> Option<()> {
            if value.module() != module { return None; }
            text(bytes, value.fqn().as_str())
        };
        let mut bytes = Vec::with_capacity(size);
        bytes.extend_from_slice(domain);
        text(&mut bytes, module.package().as_str())?;
        text(&mut bytes, module.path().as_str())?;
        scalar(&mut bytes, resolved.nodes().root().index())?;
        scalar(&mut bytes, resolved.nodes().len())?;
        for (id, node) in resolved.nodes().iter() {
            if node.recovery() != RecoveryState::Normal { return None; }
            match node.kind() {
                SurfaceNodeKind::Root | SurfaceNodeKind::CompilationUnit | SurfaceNodeKind::ItemList
                | SurfaceNodeKind::VisibleItem | SurfaceNodeKind::VisibilityMarker
                | SurfaceNodeKind::JustificationClause | SurfaceNodeKind::ReferenceList
                | SurfaceNodeKind::Token(_) | SurfaceNodeKind::TheoremItem | SurfaceNodeKind::LemmaItem
                | SurfaceNodeKind::ProofBlock | SurfaceNodeKind::LetStatement
                | SurfaceNodeKind::ConclusionStatement | SurfaceNodeKind::Proposition
                | SurfaceNodeKind::FormulaExpression
                | SurfaceNodeKind::QuantifiedFormula(mizar_syntax::SurfaceQuantifierKind::Universal)
                | SurfaceNodeKind::QuantifierVariableSegment | SurfaceNodeKind::QualifiedVariableSegment
                | SurfaceNodeKind::TypeExpression | SurfaceNodeKind::TypeHead
                | SurfaceNodeKind::BuiltinPredicateApplication | SurfaceNodeKind::TermExpression
                | SurfaceNodeKind::TermReference | SurfaceNodeKind::NumeralTerm | SurfaceNodeKind::Reference => {}
                _ => return None,
            }
            scalar(&mut bytes, id.index())?;
            scalar(&mut bytes, usize::from(node.kind().syntax_kind() as u16))?;
            if let SurfaceNodeKind::Token(token) = node.kind() {
                match token.kind {
                    SurfaceTokenKind::Identifier | SurfaceTokenKind::ReservedWord
                    | SurfaceTokenKind::ReservedSymbol | SurfaceTokenKind::Numeral
                    | SurfaceTokenKind::LexemeRun | SurfaceTokenKind::UserSymbol
                    | SurfaceTokenKind::AnnotationMarker | SurfaceTokenKind::StringLiteral
                    | SurfaceTokenKind::ErrorRecovery | SurfaceTokenKind::Unknown => {}
                    _ => return None,
                }
                scalar(&mut bytes, usize::from(token.kind.syntax_kind() as u16))?;
                text(&mut bytes, &token.text)?;
            }
            scalar(&mut bytes, node.children().len())?;
            for child in node.children() { scalar(&mut bytes, child.index())?; }
            scalar(&mut bytes, match node.resolution() {
                NodeResolutionState::NotApplicable => 0, NodeResolutionState::Resolved => 1,
                _ => return None,
            })?;
            match node.reference_key() {
                None => scalar(&mut bytes, 0)?,
                Some(NodeReferenceKey::Name(id)) => { scalar(&mut bytes, 1)?; scalar(&mut bytes, id.index())?; }
                Some(NodeReferenceKey::Label(id)) => { scalar(&mut bytes, 2)?; scalar(&mut bytes, id.index())?; }
                _ => return None,
            }
            origin(&mut bytes, node.origin())?;
        }
        scalar(&mut bytes, resolved.name_refs().len())?;
        for (id, entry) in resolved.name_refs().iter() {
            let NameResolution::ResolvedBuiltin(target) = entry.resolution() else { return None; };
            if entry.recovery() != RecoveryState::Normal { return None; }
            scalar(&mut bytes, id.index())?;
            scalar(&mut bytes, entry.site().node().index())?;
            text(&mut bytes, entry.site().spelling())?;
            text(&mut bytes, target.builtin().as_str())?;
            text(&mut bytes, target.spelling())?;
            origin(&mut bytes, entry.origin())?;
        }
        scalar(&mut bytes, resolved.label_refs().len())?;
        for (id, entry) in resolved.label_refs().iter() {
            let LabelResolution::Resolved(target) = entry.resolution() else { return None; };
            if entry.recovery() != RecoveryState::Normal || target.kind() != LabelKind::Theorem { return None; }
            scalar(&mut bytes, id.index())?;
            scalar(&mut bytes, entry.site().node().index())?;
            text(&mut bytes, entry.site().spelling())?;
            text(&mut bytes, target.origin().as_str())?;
            origin(&mut bytes, entry.origin())?;
        }
        scalar(&mut bytes, env.symbols().len())?;
        for entry in env.symbols().iter() {
            if entry.notation_spelling().is_some() || !entry.relations().is_empty() { return None; }
            fqn(&mut bytes, entry.symbol())?;
            scalar(&mut bytes, match entry.kind() { SymbolKind::Theorem => 0, SymbolKind::Lemma => 1, _ => return None })?;
            scalar(&mut bytes, match entry.visibility() { Visibility::Private => 0, Visibility::Public => 1 })?;
            scalar(&mut bytes, match entry.export_status() { ExportStatus::LocalOnly => 0, ExportStatus::Exported => 1, _ => return None })?;
            text(&mut bytes, entry.namespace().as_str())?;
            text(&mut bytes, entry.primary_spelling())?;
            scalar(&mut bytes, entry.contribution().index())?;
            let Some(SignatureShell::Opaque { schema, payload }) = entry.signature() else { return None; };
            text(&mut bytes, schema)?;
            text(&mut bytes, payload)?;
            origin(&mut bytes, entry.origin())?;
        }
        scalar(&mut bytes, env.labels().len())?;
        for entry in env.labels().iter() {
            if entry.kind() != LabelKind::Theorem || entry.recovery() != RecoveryState::Normal { return None; }
            text(&mut bytes, entry.origin_path().as_str())?;
            scalar(&mut bytes, match entry.visibility() { Visibility::Private => 0, Visibility::Public => 1 })?;
            scalar(&mut bytes, match entry.export_status() { ExportStatus::LocalOnly => 0, ExportStatus::Exported => 1, _ => return None })?;
            text(&mut bytes, entry.namespace().as_str())?;
            text(&mut bytes, entry.primary_spelling())?;
            scalar(&mut bytes, entry.contribution().index())?;
            origin(&mut bytes, entry.origin())?;
        }
        scalar(&mut bytes, env.definitions().len())?;
        for entry in env.definitions().iter() {
            if !entry.parameters().is_empty() || !entry.binders().is_empty() || entry.arity().is_some()
                || entry.notation_shape().is_some() || entry.doc_attachment().is_some() || entry.conflict().is_some() { return None; }
            scalar(&mut bytes, entry.id().index())?;
            fqn(&mut bytes, entry.symbol())?;
            scalar(&mut bytes, match entry.kind() { DefinitionKind::Theorem => 0, DefinitionKind::Lemma => 1, _ => return None })?;
            scalar(&mut bytes, match entry.visibility() { Visibility::Private => 0, Visibility::Public => 1 })?;
            scalar(&mut bytes, entry.contribution().index())?;
            let Some(SignatureShell::Opaque { schema, payload }) = entry.signature() else { return None; };
            text(&mut bytes, schema)?;
            text(&mut bytes, payload)?;
            origin(&mut bytes, entry.origin())?;
            scalar(&mut bytes, entry.dependencies().len())?;
            for dependency in entry.dependencies() { scalar(&mut bytes, dependency.index())?; }
        }
        scalar(&mut bytes, env.declaration_dependencies().len())?;
        for entry in env.declaration_dependencies().iter() {
            let (crate::env::DependencyEndpoint::Symbol(source), crate::env::DependencyEndpoint::Label(target)) = (entry.source(), entry.target()) else { return None; };
            if entry.kind() != crate::env::DeclarationDependencyKind::LabelCitation { return None; }
            scalar(&mut bytes, entry.id().index())?;
            fqn(&mut bytes, source)?;
            text(&mut bytes, target.as_str())?;
            scalar(&mut bytes, entry.contribution().index())?;
        }
        scalar(&mut bytes, env.contributions().iter().count())?;
        for entry in env.contributions().iter() {
            if entry.module() != module || !matches!(entry.kind(), ContributionKind::LocalSource { source_id } if *source_id == ast.source_id) { return None; }
            let effects = entry.effects();
            if !effects.overload_groups().is_empty() || !effects.registrations().is_empty()
                || !effects.lexical_summaries().is_empty() || !effects.namespace_edges().is_empty()
                || !effects.imports().is_empty() || !effects.exports().is_empty() || !effects.diagnostics().is_empty() { return None; }
            scalar(&mut bytes, entry.id().index())?;
            scalar(&mut bytes, effects.symbols().len())?;
            for symbol in effects.symbols() { fqn(&mut bytes, symbol)?; }
            scalar(&mut bytes, effects.definitions().len())?;
            for definition in effects.definitions() { scalar(&mut bytes, definition.index())?; }
            scalar(&mut bytes, effects.labels().len())?;
            for label in effects.labels() { text(&mut bytes, label.as_str())?; }
            scalar(&mut bytes, effects.declaration_dependencies().len())?;
            for dependency in effects.declaration_dependencies() { scalar(&mut bytes, dependency.index())?; }
        }
        Some((resolved, env, bytes))
    }))
}

/// Stores the genuine source-profile theorem metadata pair through Syntax storage.
pub fn source_theorem_module_candidates_canonical_bytes(
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<Option<Vec<u8>>, String> {
    let Some(nested) = ast.canonical_bytes() else {
        return Ok(None);
    };
    let domain = b"mizar-resolve/source-theorem-module-storage/v1\0";
    let fields = [
        module.package().as_str().as_bytes(),
        module.path().as_str().as_bytes(),
        nested.as_slice(),
    ];
    let mut size = domain.len();
    for field in fields {
        let Some(next) = size
            .checked_add(8)
            .and_then(|size| size.checked_add(field.len()))
        else {
            return Ok(None);
        };
        if next > 32 * 1024 * 1024 {
            return Ok(None);
        }
        size = next;
    }
    let Some((arena, env)) = source_theorem_module_original_inputs(ast, module)? else {
        return Ok(None);
    };
    if source_theorem_module_candidates(ast, &arena, &env)?.is_none() {
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(size);
    bytes.extend_from_slice(domain);
    for field in fields {
        let Ok(length) = u64::try_from(field.len()) else {
            return Ok(None);
        };
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(field);
    }
    Ok(Some(bytes))
}

/// Replays stored source syntax under caller-supplied source and module identities.
pub fn source_theorem_module_candidates_from_canonical_bytes(
    bytes: &[u8],
    source_id: SourceId,
    module: &ModuleId,
) -> Option<(crate::resolved_ast::ResolvedAst, SymbolEnv)> {
    if bytes.len() > 32 * 1024 * 1024 {
        return None;
    }
    let mut rest = bytes.strip_prefix(b"mizar-resolve/source-theorem-module-storage/v1\0")?;
    let mut fields = [&[][..]; 3];
    for field in &mut fields {
        let length = u64::from_le_bytes(rest.get(..8)?.try_into().ok()?);
        rest = rest.get(8..)?;
        let length = usize::try_from(length).ok()?;
        *field = rest.get(..length)?;
        rest = rest.get(length..)?;
    }
    if !rest.is_empty()
        || fields[0] != module.package().as_str().as_bytes()
        || fields[1] != module.path().as_str().as_bytes()
    {
        return None;
    }
    let ast = SurfaceAst::from_canonical_bytes(fields[2], source_id)?;
    let (arena, env) = source_theorem_module_original_inputs(&ast, module).ok()??;
    source_theorem_module_candidates(&ast, &arena, &env).ok()?
}

#[cfg(test)]
mod tests;
