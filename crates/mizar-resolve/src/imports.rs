//! Semantic import graph construction.
//!
//! This module resolves source-shaped import path candidates into canonical
//! module candidates, records path/alias recovery, and builds the deterministic
//! accepted acyclic graph used by later import, name, and symbol resolution
//! tasks. Clean frontend preludes also produce immutable public-summary views;
//! full recovered-directive handling remains later work.

mod interface;
pub use interface::{LockedWorkspace, ModuleResolver};

use crate::module_index::{
    IndexedModuleId, ModuleIndexInput, ModuleIndexProviderError, NamespaceIndexEntry, NamespaceRoot,
};
use crate::resolved_ast::ModuleId;
use mizar_artifact::module_summary::{
    DependencyInterfaceRef, ExportedLabelSummary, ExportedSymbolSummary, ModuleReexportSummary,
    ModuleSummary, ModuleSummaryIdentity,
};
use mizar_artifact::store::CanonicalJson;
use mizar_session::{Hash, ModulePath, PackageId, SourceAnchor, SourceId, SourceRange};
use mizar_syntax::{SurfaceAst, SurfaceNode, SurfaceNodeId, SurfaceNodeKind, SurfaceTokenKind};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// Import path prefix before canonical module identity resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ImportPathPrefix {
    /// Package-local or namespace-qualified path with no relative marker.
    Unprefixed,
    /// `.` path relative to the current module's containing module directory.
    Current,
    /// `..` path relative to the parent of the containing module directory.
    Parent,
}

/// Source-shaped import path candidate collected before semantic validation.
///
/// Branch imports are represented as one candidate per branch member. The
/// optional branch provenance fields preserve both the shared base span and
/// member span from the resolver's parsed-import collector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPathCandidate {
    components: Vec<String>,
    prefix: ImportPathPrefix,
    alias: Option<String>,
    alias_range: Option<SourceRange>,
    range: SourceRange,
    ordinal: usize,
    branch_base_range: Option<SourceRange>,
    branch_member_range: Option<SourceRange>,
    recovered: bool,
}

impl ImportPathCandidate {
    /// Collects the represented, unrecovered top-level import prelude.
    /// The caller supplies a trusted parser output; this does not authenticate source text.
    pub fn from_surface_ast(ast: &SurfaceAst) -> Option<Vec<Self>> {
        let root = ast.node(ast.root()?)?;
        if !matches!(root.kind, SurfaceNodeKind::Root) || root.recovered {
            return None;
        }
        let units = root
            .children
            .iter()
            .map(|id| import_child(ast, root, *id))
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .filter(|child| matches!(child.kind, SurfaceNodeKind::CompilationUnit))
            .collect::<Vec<_>>();
        let [unit] = units.as_slice() else {
            return None;
        };
        if unit.recovered || unit.children.len() != 1 {
            return None;
        }
        let items = import_child(ast, unit, unit.children[0])?;
        if !matches!(items.kind, SurfaceNodeKind::ItemList) || items.recovered {
            return None;
        }
        let mut candidates = Vec::new();
        let mut prelude_open = true;
        let mut previous_end = items.range.start;
        for id in &items.children {
            let item = import_child(ast, items, *id)?;
            if item.range.start < previous_end
                || item.recovered
                || matches!(item.kind, SurfaceNodeKind::ErrorRecovery(_))
            {
                return None;
            }
            previous_end = item.range.end;
            if matches!(item.kind, SurfaceNodeKind::ImportItem) {
                if !prelude_open || !valid_import_subtree(ast, item) {
                    return None;
                }
                let children = &item.children;
                if children.len() < 3
                    || !import_token(
                        ast,
                        item,
                        children[0],
                        SurfaceTokenKind::ReservedWord,
                        "import",
                    )
                    || !import_token(
                        ast,
                        item,
                        *children.last()?,
                        SurfaceTokenKind::ReservedSymbol,
                        ";",
                    )
                    || children.len().is_multiple_of(2)
                {
                    return None;
                }
                for (index, id) in children[1..children.len() - 1].iter().enumerate() {
                    if index % 2 == 1 {
                        if !import_token(ast, item, *id, SurfaceTokenKind::ReservedSymbol, ",") {
                            return None;
                        }
                        continue;
                    }
                    let decl = import_child(ast, item, *id)?;
                    match decl.kind {
                        SurfaceNodeKind::ImportAliasDecl => {
                            candidates.push(import_alias_candidate(ast, decl, candidates.len())?);
                        }
                        SurfaceNodeKind::ModuleBranchImport => {
                            candidates.extend(branch_import_candidates(
                                ast,
                                decl,
                                candidates.len(),
                            )?);
                        }
                        _ => return None,
                    }
                }
            } else {
                prelude_open = false;
            }
        }
        Some(candidates)
    }

    /// Maps trusted frontend stubs for provisional lexical-summary lookup.
    /// Does not establish recovery-free syntax or replace AST import validation.
    pub fn from_frontend_imports(
        request: &mizar_frontend::lexical_env::LexicalEnvironmentRequest<'_>,
    ) -> Option<Vec<Self>> {
        use mizar_frontend::preprocess::ImportStubRelativePrefix;

        request
            .import_stubs
            .iter()
            .enumerate()
            .map(|(ordinal, stub)| {
                if std::iter::once(&stub.span)
                    .chain(std::iter::once(&stub.path.span))
                    .chain(stub.path.source_segments.iter())
                    .chain(stub.alias.iter().map(|alias| &alias.span))
                    .any(|range| range.source_id != request.source_id || range.start > range.end)
                {
                    return None;
                }
                let prefix = match stub.path.relative {
                    None => ImportPathPrefix::Unprefixed,
                    Some(ImportStubRelativePrefix::Current) => ImportPathPrefix::Current,
                    Some(ImportStubRelativePrefix::Parent) => ImportPathPrefix::Parent,
                };
                let mut candidate = Self::new(
                    stub.path
                        .components
                        .iter()
                        .map(ToString::to_string)
                        .collect(),
                    prefix,
                    stub.alias.as_ref().map(|alias| alias.spelling.to_string()),
                    stub.span,
                    ordinal,
                );
                if let Some(alias) = &stub.alias {
                    candidate = candidate.with_alias_range(alias.span);
                }
                match stub.path.source_segments.as_slice() {
                    [_] => {}
                    [base, member] => candidate = candidate.with_branch_provenance(*base, *member),
                    _ => return None,
                }
                Some(candidate)
            })
            .collect()
    }

    /// Creates an import path candidate.
    #[must_use]
    pub fn new(
        components: Vec<String>,
        prefix: ImportPathPrefix,
        alias: Option<String>,
        range: SourceRange,
        ordinal: usize,
    ) -> Self {
        Self {
            components,
            prefix,
            alias,
            alias_range: None,
            range,
            ordinal,
            branch_base_range: None,
            branch_member_range: None,
            recovered: false,
        }
    }

    /// Attaches the exact alias span from the source directive.
    #[must_use]
    pub const fn with_alias_range(mut self, range: SourceRange) -> Self {
        self.alias_range = Some(range);
        self
    }

    /// Attaches branch-import base and member provenance.
    #[must_use]
    pub const fn with_branch_provenance(
        mut self,
        base_range: SourceRange,
        member_range: SourceRange,
    ) -> Self {
        self.branch_base_range = Some(base_range);
        self.branch_member_range = Some(member_range);
        self
    }

    /// Marks a parser-recovered candidate that should stay explicit.
    #[must_use]
    pub const fn with_recovered(mut self) -> Self {
        self.recovered = true;
        self
    }

    /// Returns normalized path components.
    #[must_use]
    pub fn components(&self) -> &[String] {
        &self.components
    }

    /// Returns the relative or unprefixed path marker.
    #[must_use]
    pub const fn prefix(&self) -> ImportPathPrefix {
        self.prefix
    }

    /// Returns the explicit alias spelling, if present.
    #[must_use]
    pub fn alias(&self) -> Option<&str> {
        self.alias.as_deref()
    }

    /// Returns the explicit alias source span, if present.
    #[must_use]
    pub const fn alias_range(&self) -> Option<SourceRange> {
        self.alias_range
    }

    /// Returns the candidate source span.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns the shared branch base span, if this came from a branch import.
    #[must_use]
    pub const fn branch_base_range(&self) -> Option<SourceRange> {
        self.branch_base_range
    }

    /// Returns the branch member span, if this came from a branch import.
    #[must_use]
    pub const fn branch_member_range(&self) -> Option<SourceRange> {
        self.branch_member_range
    }

    /// Returns whether parser recovery was involved.
    #[must_use]
    pub const fn recovered(&self) -> bool {
        self.recovered
    }

    fn spelling(&self) -> String {
        path_spelling(self.prefix, &self.components)
    }

    fn effective_alias(&self) -> Option<String> {
        self.alias
            .clone()
            .or_else(|| self.components.last().cloned())
    }
}

/// Comparison-local expectations, checked against a separately pinned tree.
/// Imports are (complete clause range, path spelling, explicit alias, full target path).
pub struct ComparisonModule<'a> {
    pub tree: &'a str,
    pub path: &'a str,
    pub text_hash: Hash,
    pub imports: &'a [(mizar_session::TextRange, &'a str, Option<&'a str>, &'a str)],
}

// Use the frontend's span bridge and parser without creating a package or
// requesting summaries. Parse only the prelude until all bindings are known.
fn comparison_syntax(
    path: &str,
    (source_id, text): (SourceId, &str),
    dependencies: Option<&[mizar_lexer::ModuleLexicalSummary]>,
    located: bool,
) -> Result<
    (
        SurfaceAst,
        BTreeMap<usize, mizar_lexer::ExportedSymbolShape>,
    ),
    String,
> {
    use mizar_frontend::lexing::{TokenizeRequest, tokenize};
    use mizar_frontend::parsing::{MizarParserSeam, ParseRequest, ParserInputs, ParserSeam};
    use mizar_frontend::preprocess::{
        LexicalSourceMap, LexicalText, PreprocessedSource, lexical_hash,
    };
    use mizar_frontend::span_bridge::SpanBridge;
    let invalid = || format!("{path}: invalid source");
    let mut raw = mizar_lexer::preprocess_source_for_lexing(text);
    if !raw.diagnostics.is_empty() {
        return Err(invalid());
    }
    if dependencies.is_none() {
        let scan = mizar_lexer::scan_import_prelude(
            &mizar_lexer::scan_raw(&raw.lexical_text).map_err(|_| invalid())?,
        );
        if !scan.diagnostics.is_empty() {
            return Err(invalid());
        }
        let end = if scan.imports.is_empty() {
            0
        } else {
            raw.preprocess_map
                .source_ranges_for_lexical(mizar_lexer::SourceSpan::new(
                    scan.end.checked_sub(1).ok_or_else(invalid)?,
                    scan.end,
                ))
                .ok_or_else(invalid)?
                .last()
                .ok_or_else(invalid)?
                .end
        };
        raw = mizar_lexer::preprocess_source_for_lexing(text.get(..end).ok_or_else(invalid)?);
    }
    let mut bridge = SpanBridge::new();
    bridge
        .register_source(
            source_id,
            mizar_session::LineMap::new(source_id, text),
            None,
        )
        .map_err(|_| invalid())?;
    bridge
        .register_preprocess_map(source_id, &raw.lexical_text, raw.preprocess_map.clone())
        .map_err(|_| invalid())?;
    let lexical_text = LexicalText {
        text: raw.lexical_text.into(),
    };
    let input = PreprocessedSource {
        source_id,
        lexical_hash: lexical_hash(&lexical_text),
        source_map: LexicalSourceMap {
            source_id,
            lexical_text_len: lexical_text.text.len(),
            preprocess_map: raw.preprocess_map,
        },
        lexical_text,
        comments: vec![],
        doc_comments: vec![],
        import_stubs: vec![],
        diagnostics: vec![],
    };
    let inputs = dependencies.unwrap_or_default();
    let imports = inputs
        .iter()
        .map(|s| mizar_lexer::ResolvedImport {
            module_id: s.module_id.clone(),
        })
        .collect::<Vec<_>>();
    let env = mizar_lexer::build_lexical_environment(&imports, inputs).map_err(|_| invalid())?;
    let policy = ParserInputs::from_active_environment(mizar_session::Edition::new("2026"), &env);
    let plan = policy
        .string_required_positions
        .parser_lexing_plan(input.lexical_text.as_str());
    let request = TokenizeRequest::with_plan(&input, &env, plan)
        .with_current_module(mizar_lexer::ModuleId::new(path));
    let tokens = tokenize(request, &bridge).map_err(|_| invalid())?;
    let output = MizarParserSeam.parse(ParseRequest::new(&tokens, policy));
    if let Some(d) = output.diagnostics.first()
        && d.code == mizar_syntax::SyntaxDiagnosticCode::UnexpectedTopLevelToken
    {
        return Err(comparison_error(path, d.primary, "unsupported declaration"));
    }
    if located {
        if let Some(d) = tokens.diagnostics.first() {
            return Err(comparison_error(path, d.primary, "invalid lexical source"));
        }
        if let Some(d) = output.diagnostics.first() {
            return Err(comparison_error(path, d.primary, "invalid syntax"));
        }
    }
    let ast = output.ast.ok_or_else(invalid)?;
    // With no recognized item start the parser can produce an expression
    // and an empty item list. Only a genuinely tokenless module is empty.
    if let Some(first) = tokens.tokens.first()
        && ast
            .node_views()
            .find_map(|v| v.as_item_list())
            .is_none_or(|v| v.children().is_empty())
    {
        return Err(comparison_error(
            path,
            first.span,
            "unsupported declaration",
        ));
    }
    if !tokens.diagnostics.is_empty()
        || !output.diagnostics.is_empty()
        || ast
            .node_views()
            .any(|n| n.is_recovered() || n.as_recovery().is_some())
        || !ast.token_views().all(|n| {
            let r = n.range();
            text.get(r.start..r.end) == n.as_token().map(|t| t.text.as_ref())
        })
    {
        return Err(invalid());
    }
    let mut locals = BTreeMap::new();
    for local in tokens.local_declarations.user_symbols {
        let mapped = bridge
            .lexical_span(source_id, local.declared_at.into())
            .map_err(|_| invalid())?;
        let r = mapped.primary;
        if mapped.kind != mizar_session::MappedSourceRangeKind::Exact
            || local.source_module.as_str() != path
            || text.get(r.start..r.end) != Some(&local.spelling)
            || locals.contains_key(&r.start)
        {
            return Err(comparison_error(path, r, "invalid lexical declaration"));
        }
        locals.insert(
            r.start,
            mizar_lexer::ExportedSymbolShape {
                spelling: local.spelling,
                symbol_id: local.symbol_id,
                source_module: local.source_module,
                export_rank: local.export_rank,
                kind: local.kind,
                arity: local.arity,
                operator: local.operator,
            },
        );
    }
    Ok((ast, locals))
}

fn comparison_error(path: &str, r: SourceRange, reason: &str) -> String {
    format!("{path}[{}..{}]: {reason}", r.start, r.end)
}

/// One exact source projection, ordered from the bound receiver outwards.
#[derive(Debug, Clone)]
pub struct OriginalSelection {
    pub owner: mizar_lexer::SymbolId,
    pub ordinal: usize,
    pub declaration: SourceRange,
    pub selector: SourceRange,
    pub type_site: SourceRange,
    /// None is the builtin set, never an unresolved type.
    pub result: Option<mizar_lexer::SymbolId>,
}

/// A written operand and the declaration slot it matches, without proof authority.
#[derive(Debug)]
pub struct OriginalArgument {
    pub slot: usize,
    pub formal: SourceRange,
    pub domain: Option<mizar_lexer::SymbolId>,
    pub actual: SourceRange,
    pub binding: SourceRange,
    pub selections: Vec<OriginalSelection>,
}

type OriginalDomain = (SourceRange, Option<mizar_lexer::SymbolId>);
type Layouts =
    BTreeMap<mizar_lexer::SymbolId, BTreeMap<String, (usize, SourceRange, OriginalDomain)>>;

// Keep original declaration identities separate from the public lexical input.
// Theorems have a statement site, never a lexical symbol or a justification.
struct OriginalDeclaration {
    range: SourceRange,
    name: SourceRange,
    private: Option<SourceRange>,
    symbol: Option<(SourceRange, mizar_lexer::ExportedSymbolShape)>,
    formula: Option<SourceRange>,
    // Parameter type sites in declaration order, then the functor result.
    // None denotes precisely the built-in set.
    domains: Vec<OriginalDomain>,
    binders: Vec<SourceRange>,
    written: Vec<usize>,
    declared_to_written: Vec<usize>,
}

// Return the offending written position if the declaration slots aren't a bijection.
fn declared_to_written(written: &[usize]) -> Result<Vec<usize>, usize> {
    let mut inverse = vec![written.len(); written.len()];
    for (position, &slot) in written.iter().enumerate() {
        let entry = inverse.get_mut(slot).ok_or(position)?;
        if *entry != written.len() {
            return Err(position);
        }
        *entry = position;
    }
    Ok(inverse)
}

fn original_domain(
    path: &str,
    text: &str,
    r: SourceRange,
    structures: &BTreeMap<&str, BTreeSet<mizar_lexer::SymbolId>>,
) -> Result<OriginalDomain, String> {
    match &text[r.start..r.end] {
        "set" => Ok((r, None)),
        name => structures
            .get(name)
            .filter(|ids| ids.len() == 1)
            .map(|ids| (r, ids.first().cloned()))
            .ok_or_else(|| comparison_error(path, r, "unknown or ambiguous Structure")),
    }
}

fn comparison_declarations(
    path: &str,
    text: &str,
    ast: &SurfaceAst,
    mut locals: BTreeMap<usize, mizar_lexer::ExportedSymbolShape>,
    inputs: &[mizar_lexer::ModuleLexicalSummary],
    mut layouts: Option<&mut Layouts>,
) -> Result<Vec<OriginalDeclaration>, String> {
    use mizar_lexer::UserSymbolKind as S;
    use mizar_syntax::SurfaceNodeKind as K;
    let error = |r, reason: &str| comparison_error(path, r, reason);
    let node = |id: &SurfaceNodeId| ast.node(*id).unwrap();
    let spelling = |r: SourceRange| &text[r.start..r.end];
    let mut structures = BTreeMap::new();
    let mut private_types = BTreeSet::new();
    let mut heads = BTreeSet::new();
    for shape in inputs.iter().flat_map(|i| &i.exported_symbols) {
        if shape.kind == S::Structure {
            structures
                .entry(shape.spelling.as_str())
                .or_insert_with(BTreeSet::new)
                .insert(shape.symbol_id.clone());
        }
        heads.insert(shape.spelling.clone());
    }
    let items = ast
        .node_views()
        .find_map(|v| v.as_item_list())
        .ok_or_else(|| format!("{path}: no items"))?;
    let mut rows = Vec::new();
    let mut names = BTreeSet::new();
    for item in items.child_views() {
        let id = item.id();
        let children = match (item.kind(), item.children()) {
            (K::ImportItem, _) => continue,
            (K::DefinitionBlockItem, [start, body @ .., end, semi])
                if node(start).token_text() == Some("definition")
                    && node(end).token_text() == Some("end")
                    && node(semi).token_text() == Some(";") =>
            {
                body
            }
            _ => std::slice::from_ref(&id),
        };
        let mut parameters = Vec::new();
        let mut binders = BTreeMap::new();
        let mut sites = Vec::new();
        for child in children {
            let mut decl = node(child);
            let mut private = None;
            if let (K::VisibleItem, [marker, inner]) = (&decl.kind, decl.children.as_slice()) {
                match spelling(node(marker).range) {
                    "public" => (),
                    "private" => private = Some(node(marker).range),
                    _ => return Err(error(decl.range, "unsupported visibility")),
                }
                decl = node(inner);
            }
            let range = decl.range;
            let unsupported = || error(range, "unsupported declaration");
            let mut result = None;
            let mut members = BTreeMap::new();
            let (name, pattern, formula) = match (&decl.kind, decl.children.as_slice()) {
                (K::DefinitionParameter, [_, segment, _]) => {
                    let [vars @ .., be, ty] = node(segment).children.as_slice() else {
                        return Err(unsupported());
                    };
                    if node(be).token_text() != Some("be") || vars.is_empty() {
                        return Err(unsupported());
                    }
                    let ty = original_domain(path, text, node(ty).range, &structures)?;
                    for var in vars.iter().step_by(2) {
                        if binders
                            .insert(node(var).token_text().ok_or_else(unsupported)?, sites.len())
                            .is_some()
                        {
                            return Err(error(node(var).range, "duplicate binder"));
                        }
                        sites.push(node(var).range);
                        parameters.push(ty.clone());
                    }
                    continue;
                }
                (K::TheoremItem, [open, role, name, colon, formula, tail @ .., semi])
                    if layouts.is_some()
                        && node(open).token_text() == Some("open")
                        && node(role).token_text() == Some("theorem")
                        && node(colon).token_text() == Some(":")
                        && (tail.is_empty()
                            || matches!(tail, [proof] if matches!(node(proof).kind, K::ProofBlock | K::JustificationClause)))
                        && node(semi).token_text() == Some(";") =>
                {
                    (name, None, Some(node(formula).range))
                }
                (K::TheoremItem, [role, name, colon, formula, ..])
                    if node(role).token_text() == Some("theorem")
                        && node(colon).token_text() == Some(":") =>
                {
                    (name, None, Some(node(formula).range))
                }
                (K::PredicateDefinition, [_, name, _, pat, _, formula, _]) => {
                    (name, Some((pat, S::Predicate)), Some(node(formula).range))
                }
                (K::FunctorDefinition, [_, name, _, pat, _, ty, _, _, _]) => {
                    result = Some(original_domain(path, text, node(ty).range, &structures)?);
                    (name, Some((pat, S::Functor)), None)
                }
                (K::StructureDefinition, [_, pat, _, fields @ .., _, _])
                    if parameters.is_empty()
                        && node(pat).children.len() == 1
                        && !fields.is_empty() =>
                {
                    let mut seen = BTreeSet::new();
                    for field in fields {
                        let field = node(field);
                        let (K::StructureField, [_, name, _, ty, _]) =
                            (&field.kind, field.children.as_slice())
                        else {
                            return Err(error(field.range, "unsupported member"));
                        };
                        if !seen.insert(node(name).token_text()) {
                            return Err(error(node(name).range, "duplicate field"));
                        }
                        if layouts.is_some() {
                            // Publish this owner only after checking every edge. Even
                            // unused edges must point strictly backwards in dependency
                            // and declaration order, excluding self and mutual cycles.
                            if spelling(node(ty).range) == spelling(node(pat).range) {
                                return Err(error(node(ty).range, "cyclic Structure field"));
                            }
                            let target = original_domain(path, text, node(ty).range, &structures)?;
                            if private.is_none()
                                && target
                                    .1
                                    .as_ref()
                                    .is_some_and(|id| private_types.contains(id))
                            {
                                return Err(error(target.0, "private Structure in public field"));
                            }
                            members.insert(
                                spelling(node(name).range).to_owned(),
                                (members.len(), field.range, target),
                            );
                        } else if spelling(node(ty).range) != "set" {
                            return Err(error(node(ty).range, "unsupported field type"));
                        }
                    }
                    (pat, Some((pat, S::Structure)), None)
                }
                _ => return Err(unsupported()),
            };
            let name = node(name).range;
            if !names.insert(spelling(name)) {
                return Err(error(name, "competing label"));
            }
            let mut row = OriginalDeclaration {
                range,
                name,
                private,
                symbol: None,
                formula,
                domains: parameters.iter().cloned().chain(result).collect(),
                binders: sites.clone(),
                written: Vec::new(),
                declared_to_written: Vec::new(),
            };
            if let Some((pat, kind)) = pattern {
                let pat = node(pat);
                let r = pat.range;
                let shape = locals
                    .remove(&r.start)
                    .ok_or_else(|| error(r, "missing lexical owner"))?;
                if shape.kind != kind || !mizar_lexer::is_identifier(&shape.spelling) {
                    return Err(error(r, "unsupported lexical head"));
                }
                if !heads.insert(shape.spelling.clone()) {
                    let reason = if kind == S::Predicate {
                        "competing predicate"
                    } else {
                        "competing declaration"
                    };
                    return Err(error(r, reason));
                }
                if kind == S::Structure {
                    if let Some(map) = layouts.as_deref_mut() {
                        map.insert(shape.symbol_id.clone(), members);
                    }
                    structures.insert(spelling(r), BTreeSet::from([shape.symbol_id.clone()]));
                    if private.is_some() {
                        private_types.insert(shape.symbol_id.clone());
                    }
                } else if kind == S::Functor
                    && let [head] = pat.children.as_slice()
                {
                    if !binders.is_empty()
                        || node(head).token_text() != Some(&shape.spelling)
                        || shape.arity != mizar_lexer::UserSymbolArity::exact(0)
                    {
                        return Err(unsupported());
                    }
                } else {
                    let [head, open, loci @ .., close] = pat.children.as_slice() else {
                        return Err(unsupported());
                    };
                    if node(head).token_text() != Some(&shape.spelling)
                        || node(open).token_text() != Some("(")
                        || node(close).token_text() != Some(")")
                        || loci.len() + 1 != binders.len() * 2
                        || usize::from(shape.arity.minimum) != binders.len()
                        || shape.arity.maximum != Some(shape.arity.minimum)
                        || loci
                            .iter()
                            .skip(1)
                            .step_by(2)
                            .any(|id| node(id).token_text() != Some(","))
                    {
                        return Err(error(r, "invalid pattern"));
                    }
                    for locus in loci.iter().step_by(2) {
                        let token = node(locus);
                        let &slot = token
                            .token_text()
                            .and_then(|word| binders.get(word))
                            .ok_or_else(|| error(token.range, "foreign locus"))?;
                        row.written.push(slot);
                    }
                    row.declared_to_written = declared_to_written(&row.written)
                        .map_err(|i| error(node(&loci[2 * i]).range, "duplicate locus"))?;
                }
                row.symbol = Some((r, shape));
            }
            if private.is_none()
                && let Some((r, _)) = row
                    .domains
                    .iter()
                    .find(|(_, ty)| ty.as_ref().is_some_and(|id| private_types.contains(id)))
            {
                return Err(error(*r, "private Structure in public signature"));
            }
            rows.push(row);
        }
    }
    if let Some((&start, shape)) = locals.first_key_value() {
        return Err(format!(
            "{path}[{start}..{}]: unmatched lexical declaration",
            start + shape.spelling.len()
        ));
    }
    Ok(rows)
}

/// Compare a public prefix predicate (full path, label, pattern range) and
/// unqualified application locations. The caller authenticates the Git inventory.
/// Success establishes only source ownership, never types, truth or a citation.
pub fn compare_original_predicate_owner(
    tree: &str,
    originals: &BTreeMap<&str, (SourceId, &str)>,
    modules: &[ComparisonModule<'_>],
    selected: (&str, &str, mizar_session::TextRange),
    calls: &[(&str, mizar_session::TextRange)],
) -> Result<(), String> {
    compare_original(tree, originals, modules, selected, calls, false).map(drop)
}

/// Compare exact domains in call order and written argument order on the
/// caller-authenticated originals. Open statements are locations only.
/// No declaration, theorem, guard or proof is admitted.
pub fn compare_original_predicate_arguments(
    tree: &str,
    originals: &BTreeMap<&str, (SourceId, &str)>,
    modules: &[ComparisonModule<'_>],
    selected: (&str, &str, mizar_session::TextRange),
    calls: &[(&str, mizar_session::TextRange)],
) -> Result<Vec<Vec<OriginalArgument>>, String> {
    compare_original(tree, originals, modules, selected, calls, true)
}

struct OriginalSources<'a> {
    edges: BTreeMap<&'a str, Vec<&'a str>>,
    syntax: BTreeMap<&'a str, (SurfaceAst, Vec<OriginalDeclaration>)>,
    lexical: BTreeMap<&'a str, mizar_lexer::ModuleLexicalSummary>,
    layouts: Layouts,
}

fn original_sources<'a>(
    tree: &str,
    originals: &BTreeMap<&str, (SourceId, &str)>,
    modules: &[ComparisonModule<'a>],
    owner: &str,
    typed: bool,
    mut inspect: impl FnMut(&str, usize, &OriginalDeclaration) -> Result<(), String>,
) -> Result<OriginalSources<'a>, String> {
    let mut ids = std::collections::HashSet::new();
    let mut edges = BTreeMap::new();
    if tree.len() != 40
        || !tree
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(format!("{owner}: invalid tree"));
    }
    for module in modules {
        let path = module.path;
        let &(id, text) = originals
            .get(path)
            .ok_or_else(|| format!("{path}: missing original"))?;
        if module.tree != tree
            || module.text_hash != mizar_session::hash_text(text)
            || !path
                .strip_suffix(".miz")
                .is_some_and(|p| p.split('/').all(mizar_lexer::is_identifier))
            || !ids.insert(id)
            || edges.insert(path, Vec::new()).is_some()
        {
            return Err(format!("{path}: inconsistent original"));
        }
    }
    if originals.len() != modules.len() || !edges.contains_key(owner) {
        return Err(format!("{owner}: incomplete inventory"));
    }
    let mut preludes = BTreeMap::new();
    for module in modules {
        let path = module.path;
        let parsed = comparison_syntax(path, originals[path], None, false)
            .ok()
            .and_then(|(ast, _)| ImportPathCandidate::from_surface_ast(&ast))
            .ok_or_else(|| format!("{path}: invalid prelude"))?;
        let mut aliases = BTreeMap::new();
        for (i, import) in parsed.iter().enumerate() {
            let r = import.range();
            let at = format!("{path}[{}..{}]", r.start, r.end);
            let Some(&(range, spelling, alias, target)) = module.imports.get(i) else {
                return Err(format!("{at}: missing metadata"));
            };
            let mut base = path.split('/').collect::<Vec<_>>();
            base.pop();
            match import.prefix() {
                ImportPathPrefix::Current => (),
                ImportPathPrefix::Parent if base.pop().is_some() => (),
                _ => return Err(format!("{at}: unsupported root")),
            }
            base.extend(import.components().iter().map(String::as_str));
            if import.branch_member_range().is_some()
                || (range.start, range.end) != (r.start, r.end)
                || import.spelling() != spelling
                || import.alias() != alias
                || originals[path]
                    .1
                    .get(r.start..r.start.saturating_add(spelling.len()))
                    != Some(spelling)
                || import
                    .alias_range()
                    .and_then(|a| originals[path].1.get(a.start..a.end))
                    != alias
                || target != format!("{}.miz", base.join("/"))
                || !originals.contains_key(target)
            {
                return Err(format!("{at}: inconsistent import"));
            }
            let name = import
                .effective_alias()
                .ok_or_else(|| format!("{at}: missing qualifier"))?;
            if name == "core" || reserved_namespace_root(&name).is_some() {
                return Err(format!("{at}: reserved qualifier {name}"));
            }
            if let Some((prior, first)) = aliases.insert(name.clone(), (target, at.clone()))
                && prior != target
            {
                return Err(format!(
                    "{first} -> {prior}, {at} -> {target}: conflicting qualifier {name}"
                ));
            }
            edges.get_mut(path).unwrap().push(target);
        }
        if parsed.len() != module.imports.len() {
            return Err(format!("{path}: extra metadata"));
        }
        preludes.insert(path, parsed);
    }
    let mut order = Vec::new();
    let mut done = BTreeSet::<&str>::new();
    while done.len() < edges.len() {
        let Some((&next, _)) = edges.iter().find(|(p, deps)| {
            !done.contains(**p) && deps.iter().all(|target| done.contains(target))
        }) else {
            return Err(format!(
                "{}: import cycle",
                edges.keys().find(|p| !done.contains(**p)).unwrap()
            ));
        };
        done.insert(next);
        order.push(next);
    }

    let mut syntax = BTreeMap::new();
    let mut lexical = BTreeMap::<&str, mizar_lexer::ModuleLexicalSummary>::new();
    let mut heads = BTreeSet::new();
    let mut layouts = Layouts::new();
    for path in order {
        let inputs = edges[path]
            .iter()
            .map(|p| lexical[p].clone())
            .collect::<Vec<_>>();
        let (ast, locals) = comparison_syntax(path, originals[path], Some(&inputs), typed)?;
        if ImportPathCandidate::from_surface_ast(&ast).as_ref() != Some(&preludes[path]) {
            return Err(format!("{path}: inconsistent prelude"));
        }
        let mut public = Vec::new();
        let text = originals[path].1;
        let rows = comparison_declarations(
            path,
            text,
            &ast,
            locals,
            &inputs,
            typed.then_some(&mut layouts),
        )?;
        for (index, row) in rows.iter().enumerate() {
            if row.private.is_none()
                && let Some((r, ref shape)) = row.symbol
            {
                if shape.kind == mizar_lexer::UserSymbolKind::Predicate
                    && !heads.insert(shape.spelling.clone())
                {
                    return Err(comparison_error(path, r, "competing predicate"));
                }
                public.push(shape.clone());
            }
            inspect(path, index, row)?;
        }
        let input = mizar_lexer::ModuleLexicalSummary::from_exported_symbols(
            mizar_lexer::ModuleId::new(path),
            public,
        )
        .ok_or_else(|| format!("{path}: invalid lexical declarations"))?;
        lexical.insert(path, input);
        syntax.insert(path, (ast, rows));
    }
    Ok(OriginalSources {
        edges,
        syntax,
        lexical,
        layouts,
    })
}

fn compare_original(
    tree: &str,
    originals: &BTreeMap<&str, (SourceId, &str)>,
    modules: &[ComparisonModule<'_>],
    (owner, label, pattern): (&str, &str, mizar_session::TextRange),
    calls: &[(&str, mizar_session::TextRange)],
    typed: bool,
) -> Result<Vec<Vec<OriginalArgument>>, String> {
    use mizar_syntax::SurfaceNodeKind as K;
    let mut declared = None;
    let OriginalSources {
        edges,
        syntax,
        lexical,
        layouts,
    } = original_sources(
        tree,
        originals,
        modules,
        owner,
        typed,
        |path, index, row| {
            if &originals[path].1[row.name.start..row.name.end] == label {
                if let Some(marker) = row.private {
                    if path == owner {
                        return Err(comparison_error(path, marker, "non-public"));
                    }
                } else if let Some((r, shape)) = &row.symbol
                    && path == owner
                    && (r.start, r.end) == (pattern.start, pattern.end)
                    && shape.kind == mizar_lexer::UserSymbolKind::Predicate
                {
                    declared = Some((index, shape.spelling.clone()));
                } else {
                    return Err(comparison_error(path, row.name, "competing label"));
                }
            }
            Ok(())
        },
    )?;
    let site = format!("{owner}[{}..{}]", pattern.start, pattern.end);
    let (index, head) =
        declared.ok_or_else(|| format!("{site}: missing public predicate {label}"))?;
    let predicate = &syntax[owner].1[index];
    let end = predicate.range.end;
    let mut compared = Vec::new();
    for &(path, at) in calls {
        let location = format!("{path}[{}..{}]", at.start, at.end);
        let Some((ast, rows)) = syntax.get(path) else {
            return Err(format!("{location}: missing caller"));
        };
        if (path != owner && !edges[path].contains(&owner)) || (path == owner && at.start < end) {
            return Err(format!("{location}: invisible owner"));
        }
        let found = ast.node_views().find(|node| {
            let r = node.range();
            node.kind() == &K::PredicateApplication
                && node.children().len() == 1
                && (r.start, r.end) == (at.start, at.end)
                && node
                    .child_views()
                    .next()
                    .and_then(|v| v.child_views().next())
                    .is_some_and(|h| {
                        let r = h.range();
                        h.kind() == &K::PredicateHead
                            && originals[path].1.get(r.start..r.end) == Some(head.as_str())
                    })
        });
        let caller = rows.iter().find(|row| {
            row.formula
                .is_some_and(|f| f.start <= at.start && at.end <= f.end)
        });
        let (Some(call), Some(caller)) = (found, caller) else {
            return Err(format!("{location}: missing application"));
        };
        if !typed {
            continue;
        }
        let text = originals[path].1;
        let spelling = |r: SourceRange| &text[r.start..r.end];
        let error = |r, reason: &str| comparison_error(path, r, reason);
        let node = |id: &SurfaceNodeId| ast.node(*id).unwrap();
        let mut scope = caller
            .binders
            .iter()
            .zip(&caller.domains)
            .map(|(&r, ty)| (spelling(r), (r, ty.1.clone())))
            .collect::<BTreeMap<_, _>>();
        let mut structures = BTreeMap::new();
        for shape in edges[path]
            .iter()
            .flat_map(|p| &lexical[p].exported_symbols)
            .chain(
                rows.iter()
                    .filter(|row| row.range.end <= caller.range.start)
                    .filter_map(|row| row.symbol.as_ref().map(|(_, s)| s)),
            )
            .filter(|s| s.kind == mizar_lexer::UserSymbolKind::Structure)
        {
            structures
                .entry(shape.spelling.as_str())
                .or_insert_with(BTreeSet::new)
                .insert(shape.symbol_id.clone());
        }
        // Follow just the enclosing formula path. Sibling quantifiers and
        // proof tails cannot introduce bindings at this occurrence.
        let mut cursor = ast
            .node_views()
            .find(|v| {
                Some(v.range()) == caller.formula
                    && matches!(
                        v.kind(),
                        K::FormulaExpression | K::FormulaDefiniens | K::PredicateApplication
                    )
            })
            .ok_or_else(|| format!("{location}: missing formula"))?;
        while cursor.id() != call.id() {
            match cursor.kind() {
                K::QuantifiedFormula(_) => {
                    let mut local = BTreeSet::new();
                    for segment in cursor
                        .child_views()
                        .filter(|v| v.kind() == &K::QuantifierVariableSegment)
                    {
                        let [vars @ .., be, ty] = segment.children() else {
                            return Err(error(segment.range(), "untyped quantifier"));
                        };
                        if !matches!(node(be).token_text(), Some("be" | "being"))
                            || node(ty).kind != K::TypeExpression
                        {
                            return Err(error(segment.range(), "untyped quantifier"));
                        }
                        let (_, domain) = original_domain(path, text, node(ty).range, &structures)?;
                        for var in vars.iter().step_by(2) {
                            let site = node(var).range;
                            if !local.insert(spelling(site)) {
                                return Err(error(site, "duplicate binder"));
                            }
                            scope.insert(spelling(site), (site, domain.clone()));
                        }
                    }
                }
                K::FormulaExpression
                | K::FormulaDefiniens
                | K::ParenthesizedFormula
                | K::BinaryFormula(_)
                | K::PrefixFormula(_) => (),
                _ => return Err(error(cursor.range(), "unsupported scope")),
            }
            cursor = cursor
                .child_views()
                .find(|v| v.range().start <= at.start && at.end <= v.range().end)
                .ok_or_else(|| format!("{location}: missing application"))?;
        }
        if scope.contains_key(head.as_str()) {
            return Err(error(call.range(), "shadowed predicate"));
        }
        let segment = node(&call.children()[0]);
        let args = match segment.children.as_slice() {
            [_, open, args @ .., close]
                if node(open).token_text() == Some("(")
                    && node(close).token_text() == Some(")") =>
            {
                args
            }
            [_, arg] => std::slice::from_ref(arg),
            _ => return Err(error(call.range(), "unsupported arguments")),
        };
        if args.len() + 1 != predicate.written.len() * 2 {
            return Err(error(call.range(), "wrong arity"));
        }
        let mut arguments = Vec::new();
        for (arg, &slot) in args.iter().step_by(2).zip(&predicate.written) {
            let actual = node(arg).range;
            let mut term = node(arg);
            let mut keys = Vec::new();
            let base = loop {
                match (&term.kind, term.children.as_slice()) {
                    (K::TermExpression, [inner]) | (K::ParenthesizedTerm, [_, inner, _]) => {
                        term = node(inner)
                    }
                    (K::SelectorAccess, [receiver, _, key]) => {
                        keys.push(node(key).range);
                        term = node(receiver);
                    }
                    (K::TermReference, [name]) => break node(name).range,
                    _ => return Err(error(term.range, "unsupported operand")),
                }
            };
            let (binding, mut domain) = scope
                .get(spelling(base))
                .cloned()
                .ok_or_else(|| error(base, "unknown binding"))?;
            let mut selections = Vec::new();
            for selector in keys.into_iter().rev() {
                let owner = domain.ok_or_else(|| error(selector, "selector on set"))?;
                let &(ordinal, declaration, (type_site, ref result)) = layouts
                    .get(&owner)
                    .and_then(|fields| fields.get(spelling(selector)))
                    .ok_or_else(|| error(selector, "unknown field"))?;
                domain = result.clone();
                selections.push(OriginalSelection {
                    owner,
                    ordinal,
                    declaration,
                    selector,
                    type_site,
                    result: domain.clone(),
                });
            }
            arguments.push(OriginalArgument {
                slot,
                formal: predicate.binders[slot],
                domain,
                actual,
                binding,
                selections,
            });
        }
        for (slot, &position) in predicate.declared_to_written.iter().enumerate() {
            let argument = &arguments[position];
            if argument.domain != predicate.domains[slot].1 {
                return Err(error(argument.actual, "operand type mismatch"));
            }
        }
        compared.push(arguments);
    }
    Ok(compared)
}

type OriginalBinding = (SourceRange, OriginalDomain);
type LocatedExpression = (SourceRange, OriginalExpression);
type OriginalOperand = (usize, OriginalBinding, LocatedExpression);

/// Source comparison only. Each child carries its original UTF-8 range.
/// A binding identifies the declaration token and its written type site.
/// Neither statements nor definientia are admitted or unfolded.
#[derive(Debug, Clone)]
pub enum OriginalExpression {
    OpenStatement {
        label: SourceRange,
        body: Box<LocatedExpression>,
    },
    PredicateBody {
        label: SourceRange,
        symbol: mizar_lexer::SymbolId,
        pattern: SourceRange,
        parameters: Vec<OriginalBinding>,
        written: Vec<usize>,
        body: Box<LocatedExpression>,
    },
    Quantified {
        kind: mizar_syntax::SurfaceQuantifierKind,
        bindings: Vec<OriginalBinding>,
        condition: Option<Box<LocatedExpression>>,
        body: Box<LocatedExpression>,
    },
    Binary(
        (SourceRange, mizar_syntax::SurfaceFormulaConnective),
        Box<LocatedExpression>,
        Box<LocatedExpression>,
    ),
    Member(Box<LocatedExpression>, SourceRange, Box<LocatedExpression>),
    Group(Box<LocatedExpression>),
    Apply {
        symbol: mizar_lexer::SymbolId,
        declaration: SourceRange,
        head: SourceRange,
        /// Actuals in written order, with declaration slot and typed formal.
        arguments: Vec<OriginalOperand>,
        /// Predicates have no result domain. Functors retain their written result type.
        result: Option<OriginalDomain>,
    },
    Bound(OriginalBinding),
    Field(Box<LocatedExpression>, OriginalSelection),
}

impl OriginalExpression {
    fn term_domain(&self) -> Option<&Option<mizar_lexer::SymbolId>> {
        match self {
            Self::Bound((_, (_, ty)))
            | Self::Apply {
                result: Some((_, ty)),
                ..
            } => Some(ty),
            Self::Field(_, field) => Some(&field.result),
            Self::Group(inner) => inner.1.term_domain(),
            _ => None,
        }
    }
}

struct FormulaReader<'a> {
    path: &'a str,
    text: &'a str,
    ast: &'a SurfaceAst,
    layouts: &'a Layouts,
    structures: BTreeMap<&'a str, BTreeSet<mizar_lexer::SymbolId>>,
    roots: BTreeMap<&'a str, &'a OriginalDeclaration>,
}

impl<'a> FormulaReader<'a> {
    fn read(
        &self,
        id: SurfaceNodeId,
        scope: &BTreeMap<&'a str, OriginalBinding>,
    ) -> Result<LocatedExpression, String> {
        use OriginalExpression as E;
        use mizar_lexer::UserSymbolKind as S;
        use mizar_syntax::{SurfaceNodeKind as K, SurfaceQuantifierKind as Q};
        let node = |id: &SurfaceNodeId| self.ast.node(*id).unwrap();
        let spelling = |r: SourceRange| &self.text[r.start..r.end];
        let error = |r, reason: &str| comparison_error(self.path, r, reason);
        let n = node(&id);
        let r = n.range;
        let unsupported = || error(r, "unsupported expression");
        let child = |id: &SurfaceNodeId| self.read(*id, scope);
        let call = |head: &SurfaceNodeId, args: &[SurfaceNodeId], kind| {
            let head = node(head).range;
            let name = spelling(head);
            if scope.contains_key(name) {
                return Err(error(head, "shadowed application"));
            }
            let decl = self
                .roots
                .get(name)
                .ok_or_else(|| error(head, "unknown application"))?;
            let (_, shape) = decl.symbol.as_ref().unwrap();
            if shape.kind != kind || decl.private.is_some() {
                return Err(error(head, "inaccessible application"));
            }
            let args = match args {
                [open, args @ .., close]
                    if node(open).token_text() == Some("(")
                        && node(close).token_text() == Some(")") =>
                {
                    args
                }
                [] | [_] => args,
                _ => return Err(unsupported()),
            };
            if args.len() != (decl.written.len() * 2).saturating_sub(1) {
                return Err(error(r, "wrong arity"));
            }
            let mut arguments = Vec::new();
            for (arg, &slot) in args.iter().step_by(2).zip(&decl.written) {
                let actual = child(arg)?;
                arguments.push((
                    slot,
                    (decl.binders[slot], decl.domains[slot].clone()),
                    actual,
                ));
            }
            for (slot, &position) in decl.declared_to_written.iter().enumerate() {
                let actual = &arguments[position].2;
                if actual.1.term_domain() != Some(&decl.domains[slot].1) {
                    return Err(error(actual.0, "operand type mismatch"));
                }
            }
            Ok(E::Apply {
                symbol: shape.symbol_id.clone(),
                declaration: decl.range,
                head,
                arguments,
                result: decl.domains.get(decl.binders.len()).cloned(),
            })
        };
        let expression = match (&n.kind, n.children.as_slice()) {
            (
                K::FormulaDefiniens
                | K::FormulaExpression
                | K::TermExpression
                | K::PredicateApplication,
                [inner],
            ) => return child(inner),
            (K::ParenthesizedTerm | K::ParenthesizedFormula, [_, inner, _]) => {
                E::Group(Box::new(child(inner)?))
            }
            (K::QuantifiedFormula(kind), [_, parts @ ..]) => {
                let last = parts
                    .iter()
                    .rposition(|p| node(p).kind == K::QuantifierVariableSegment)
                    .ok_or_else(unsupported)?;
                let (segments, tail) = parts.split_at(last + 1);
                let mut nested = scope.clone();
                let mut bindings = Vec::new();
                let mut names = BTreeSet::new();
                for segment in segments.iter().step_by(2).map(node) {
                    let [vars @ .., be, ty] = segment.children.as_slice() else {
                        return Err(error(segment.range, "untyped quantifier"));
                    };
                    if vars.is_empty()
                        || !matches!(node(be).token_text(), Some("be" | "being"))
                        || node(ty).kind != K::TypeExpression
                    {
                        return Err(error(segment.range, "untyped quantifier"));
                    }
                    let domain =
                        original_domain(self.path, self.text, node(ty).range, &self.structures)?;
                    for var in vars.iter().step_by(2) {
                        let site = node(var).range;
                        if !names.insert(spelling(site)) {
                            return Err(error(site, "duplicate binder"));
                        }
                        nested.insert(spelling(site), (site, domain.clone()));
                        bindings.push((site, domain.clone()));
                    }
                }
                let (condition, body) = match (kind, tail) {
                    (Q::Universal, [_, guard, _, body]) => {
                        (Some(Box::new(self.read(*guard, &nested)?)), body)
                    }
                    (Q::Universal | Q::Existential, [_, body]) => (None, body),
                    _ => return Err(unsupported()),
                };
                E::Quantified {
                    kind: *kind,
                    bindings,
                    condition,
                    body: Box::new(self.read(*body, &nested)?),
                }
            }
            (K::BinaryFormula(op), [a, token, b]) if !op.repeated => E::Binary(
                (node(token).range, op.connective),
                Box::new(child(a)?),
                Box::new(child(b)?),
            ),
            (K::BuiltinPredicateApplication, [a, op, b])
                if node(op).token_text() == Some("in") && !self.roots.contains_key("in") =>
            {
                let left = child(a)?;
                let right = child(b)?;
                if right.1.term_domain() != Some(&None) {
                    return Err(error(right.0, "membership requires set"));
                }
                E::Member(Box::new(left), node(op).range, Box::new(right))
            }
            (K::PredicateSegment, [head, args @ ..]) if node(head).kind == K::PredicateHead => {
                call(head, args, S::Predicate)?
            }
            (K::ApplicationTerm, [head, args @ ..]) if node(head).kind == K::TermReference => {
                call(head, args, S::Functor)?
            }
            (K::TermReference, [name]) => match scope.get(spelling(r)) {
                Some(binding) => E::Bound(binding.clone()),
                None => call(name, &[], S::Functor)?,
            },
            (K::SelectorAccess, [base, _, field]) => {
                let receiver = child(base)?;
                let selector = node(field).range;
                let Some(Some(owner)) = receiver.1.term_domain() else {
                    return Err(error(selector, "selector on set"));
                };
                let &(ordinal, declaration, (type_site, ref result)) = self
                    .layouts
                    .get(owner)
                    .and_then(|fields| fields.get(spelling(selector)))
                    .ok_or_else(|| error(selector, "unknown field"))?;
                let field = OriginalSelection {
                    owner: owner.clone(),
                    ordinal,
                    declaration,
                    selector,
                    type_site,
                    result: result.clone(),
                };
                E::Field(Box::new(receiver), field)
            }
            _ => return Err(unsupported()),
        };
        Ok((r, expression))
    }
}

/// Collect entire open statements and predicate bodies in selection order.
/// Select by path, label and exact declaration span on caller-pinned originals.
/// Only the selected formulas are typed. Referenced bodies are never assumed.
pub fn compare_original_formulas(
    tree: &str,
    originals: &BTreeMap<&str, (SourceId, &str)>,
    modules: &[ComparisonModule<'_>],
    selected: &[(&str, &str, mizar_session::TextRange)],
) -> Result<Vec<LocatedExpression>, String> {
    use mizar_lexer::UserSymbolKind as S;
    use mizar_syntax::SurfaceNodeKind as K;
    let &(owner, ..) = selected.first().ok_or("missing selection")?;
    let sources = original_sources(tree, originals, modules, owner, true, |_, _, _| Ok(()))?;
    let mut formulas = Vec::new();
    for &(path, label, site) in selected {
        let missing = || {
            format!(
                "{path}[{}..{}]: missing formula {label}",
                site.start, site.end
            )
        };
        let (ast, rows) = sources.syntax.get(path).ok_or_else(missing)?;
        let text = originals[path].1;
        let row = rows
            .iter()
            .find(|row| {
                (row.range.start, row.range.end) == (site.start, site.end)
                    && &text[row.name.start..row.name.end] == label
            })
            .ok_or_else(missing)?;
        if let Some(marker) = row.private {
            return Err(comparison_error(path, marker, "non-public"));
        }
        let decl = ast
            .node_views()
            .find(|v| {
                v.range() == row.range
                    && matches!(v.kind(), K::PredicateDefinition | K::TheoremItem)
            })
            .ok_or_else(missing)?;
        let body = decl
            .child_views()
            .find(|v| Some(v.range()) == row.formula)
            .ok_or_else(missing)?;
        let mut reader = FormulaReader {
            path,
            text,
            ast,
            layouts: &sources.layouts,
            structures: BTreeMap::new(),
            roots: BTreeMap::new(),
        };
        let imported = sources.edges[path]
            .iter()
            .flat_map(|p| &sources.syntax[p].1)
            .filter(|d| d.private.is_none());
        for prior in imported.chain(rows.iter().take_while(|d| d.range.start < row.range.start)) {
            if let Some((_, shape)) = &prior.symbol {
                let name = shape.spelling.as_str();
                if shape.kind == S::Structure {
                    if prior.private.is_none() {
                        reader
                            .structures
                            .entry(name)
                            .or_default()
                            .insert(shape.symbol_id.clone());
                    }
                } else if let Some(other) = reader.roots.insert(name, prior)
                    && other.range != prior.range
                {
                    return Err(comparison_error(path, row.name, "ambiguous application"));
                }
            }
        }
        let parameters = row
            .binders
            .iter()
            .copied()
            .zip(row.domains.iter().cloned())
            .collect::<Vec<_>>();
        let scope = parameters
            .iter()
            .map(|b| (&text[b.0.start..b.0.end], b.clone()))
            .collect();
        let body = Box::new(reader.read(body.id(), &scope)?);
        let label = row.name;
        let expression = match &row.symbol {
            Some((pattern, shape)) if shape.kind == S::Predicate => {
                OriginalExpression::PredicateBody {
                    label,
                    symbol: shape.symbol_id.clone(),
                    pattern: *pattern,
                    parameters,
                    written: row.written.clone(),
                    body,
                }
            }
            None if decl
                .child_views()
                .next()
                .and_then(|v| v.as_token())
                .is_some_and(|t| t.text.as_ref() == "open") =>
            {
                OriginalExpression::OpenStatement { label, body }
            }
            _ => return Err(missing()),
        };
        formulas.push((row.range, expression));
    }
    Ok(formulas)
}

fn predicate_instance<'a>(
    call: &'a LocatedExpression,
    def: &LocatedExpression,
) -> Result<(Box<LocatedExpression>, Vec<&'a OriginalOperand>), SourceRange> {
    use OriginalExpression as E;
    let E::Apply {
        symbol,
        declaration,
        arguments,
        result: None,
        ..
    } = &call.1
    else {
        return Err(call.0);
    };
    let E::PredicateBody {
        symbol: owner,
        parameters,
        written,
        body,
        ..
    } = &def.1
    else {
        return Err(call.0);
    };
    if symbol != owner
        || declaration != &def.0
        || arguments.len() != parameters.len()
        || written.len() != parameters.len()
    {
        return Err(call.0);
    }
    let order = declared_to_written(written).map_err(|_| call.0)?;
    let mut declared = Vec::with_capacity(order.len());
    for (slot, position) in order.into_iter().enumerate() {
        let operand @ (index, formal, actual) = &arguments[position];
        if *index != slot
            || formal != &parameters[slot]
            || actual.1.term_domain() != Some(&formal.1.1)
        {
            return Err(actual.0);
        }
        declared.push(operand);
    }
    Ok((body.clone(), declared))
}

/// Compare one unresolved obligation. Select the open statement, its guard
/// predicate and the support predicate called under the guard's existential.
/// Inspect the original roots, outer/witness/goal bindings, the two local
/// universal conditions, whole guard and support instances, and the goal.
/// The instances are hypothetical syntax, never facts or a discharged guard.
pub fn compare_original_obligation(
    tree: &str,
    originals: &BTreeMap<&str, (SourceId, &str)>,
    modules: &[ComparisonModule<'_>],
    selected: [(&str, &str, mizar_session::TextRange); 3],
    inspect: impl FnOnce(
        &[LocatedExpression],
        [&[OriginalBinding]; 3],
        [&LocatedExpression; 2],
        [&LocatedExpression; 2],
        &LocatedExpression,
    ),
) -> Result<(), String> {
    use OriginalExpression as E;
    use mizar_syntax::{SurfaceFormulaConnective as C, SurfaceQuantifierKind as Q};

    // The collector assigns distinct source sites to every binder, including
    // shadowing declarations. Replace only formal identities, simultaneously:
    // never visit a replacement again or rename an unrelated local binding.
    fn substitute(
        node: &mut LocatedExpression,
        arguments: &[&OriginalOperand],
        allowed_call: Option<SourceRange>,
    ) -> Result<(), (SourceRange, &'static str)> {
        let visit = |child: &mut LocatedExpression| substitute(child, arguments, allowed_call);
        match &mut node.1 {
            E::Bound(binding) => {
                if let Some((_, _, actual)) = arguments.iter().find(|(_, b, _)| b == binding) {
                    *node = actual.clone();
                }
            }
            E::Group(inner) | E::Field(inner, _) => visit(inner)?,
            E::Member(a, _, b) | E::Binary(_, a, b) => {
                visit(a)?;
                visit(b)?;
            }
            E::Quantified {
                condition, body, ..
            } => {
                if let Some(condition) = condition {
                    visit(condition)?;
                }
                visit(body)?;
            }
            E::Apply {
                arguments, result, ..
            } => {
                if result.is_some() {
                    return Err((node.0, "unverified functor or named code"));
                }
                if Some(node.0) != allowed_call {
                    return Err((node.0, "unselected predicate call"));
                }
                for (_, _, actual) in arguments {
                    visit(actual)?;
                }
            }
            _ => return Err((node.0, "unexpected declaration")),
        }
        Ok(())
    }

    let roots = compare_original_formulas(tree, originals, modules, &selected)?;
    let error = |(r, reason): (SourceRange, &str)| {
        let path = originals
            .iter()
            .find(|(_, (id, _))| *id == r.source_id)
            .unwrap()
            .0;
        comparison_error(path, r, reason)
    };
    let [statement, guard_def, support_def] = roots.as_slice() else {
        unreachable!()
    };
    let E::OpenStatement { body, .. } = &statement.1 else {
        return Err(error((statement.0, "expected open statement")));
    };
    let mut body = body.clone();
    let E::Quantified {
        kind: Q::Universal,
        bindings: outer,
        condition: Some(guard),
        body: target,
    } = &mut body.1
    else {
        return Err(error((body.0, "missing universal guard")));
    };
    let guard_site = guard.0;
    substitute(guard, &[], Some(guard_site)).map_err(error)?;
    substitute(target, &[], None).map_err(error)?;
    let E::Quantified {
        kind: Q::Universal,
        bindings: locals,
        condition: Some(condition),
        body: goal,
    } = &target.1
    else {
        return Err(error((target.0, "missing local guard")));
    };
    let mismatch = |at| error((at, "predicate definition mismatch"));
    let (mut exists, arguments) = predicate_instance(guard, guard_def).map_err(mismatch)?;
    let E::Quantified {
        kind: Q::Existential,
        bindings: witnesses,
        condition: None,
        body: conjunction,
    } = &mut exists.1
    else {
        return Err(error((exists.0, "expected existential guard body")));
    };
    let E::Binary((_, C::And), support, rest) = &mut conjunction.1 else {
        return Err(error((conjunction.0, "expected support conjunction")));
    };
    let support_site = support.0;
    substitute(support, &arguments, Some(support_site)).map_err(error)?;
    substitute(rest, &arguments, None).map_err(error)?;
    let (mut support_body, actuals) = predicate_instance(support, support_def).map_err(mismatch)?;
    if !witnesses.iter().all(|w| {
        actuals
            .iter()
            .any(|(_, _, term)| matches!(&term.1, E::Bound(b) if b == w))
    }) {
        return Err(error((support.0, "missing existential witness")));
    }
    substitute(&mut support_body, &actuals, None).map_err(error)?;
    let witnesses = witnesses.clone();
    inspect(
        &roots,
        [outer, &witnesses, locals],
        [guard, condition],
        [&exists, &support_body],
        goal,
    );
    Ok(())
}

fn import_child<'a>(
    ast: &'a SurfaceAst,
    parent: &SurfaceNode,
    id: SurfaceNodeId,
) -> Option<&'a SurfaceNode> {
    let child = ast.node(id)?;
    (parent.range.source_id == ast.source_id
        && child.range.source_id == ast.source_id
        && parent.range.start <= parent.range.end
        && child.range.start <= child.range.end
        && parent.range.start <= child.range.start
        && child.range.end <= parent.range.end)
        .then_some(child)
}

fn valid_import_subtree(ast: &SurfaceAst, node: &SurfaceNode) -> bool {
    if node.recovered || matches!(node.kind, SurfaceNodeKind::ErrorRecovery(_)) {
        return false;
    }
    let mut previous_end = node.range.start;
    node.children.iter().all(|id| {
        let Some(child) = import_child(ast, node, *id) else {
            return false;
        };
        if child.range.start < previous_end || !valid_import_subtree(ast, child) {
            return false;
        }
        previous_end = child.range.end;
        true
    })
}

fn import_token(
    ast: &SurfaceAst,
    parent: &SurfaceNode,
    id: SurfaceNodeId,
    kind: SurfaceTokenKind,
    text: &str,
) -> bool {
    import_child(ast, parent, id).is_some_and(|child| {
        matches!(&child.kind, SurfaceNodeKind::Token(token)
            if token.kind == kind && token.text.as_ref() == text)
    })
}

fn import_segment(ast: &SurfaceAst, node: &SurfaceNode) -> Option<String> {
    if !matches!(node.kind, SurfaceNodeKind::PathSegment) {
        return None;
    }
    let [id] = node.children.as_slice() else {
        return None;
    };
    let token = import_child(ast, node, *id)?;
    match &token.kind {
        SurfaceNodeKind::Token(token)
            if token.kind == SurfaceTokenKind::Identifier && !token.text.is_empty() =>
        {
            Some(token.text.to_string())
        }
        _ => None,
    }
}

fn import_path(ast: &SurfaceAst, node: &SurfaceNode) -> Option<(ImportPathPrefix, Vec<String>)> {
    if !matches!(node.kind, SurfaceNodeKind::ModulePath) {
        return None;
    }
    let mut index = 0;
    let prefix = if let Some(first) = node
        .children
        .first()
        .and_then(|id| import_child(ast, node, *id))
        && matches!(first.kind, SurfaceNodeKind::RelativePrefix)
    {
        index = 1;
        let [prefix_token] = first.children.as_slice() else {
            return None;
        };
        let token = import_child(ast, first, *prefix_token)?;
        let SurfaceNodeKind::Token(token) = &token.kind else {
            return None;
        };
        if token.kind != SurfaceTokenKind::ReservedSymbol {
            return None;
        }
        match token.text.as_ref() {
            "." => ImportPathPrefix::Current,
            ".." => ImportPathPrefix::Parent,
            _ => return None,
        }
    } else {
        ImportPathPrefix::Unprefixed
    };
    let mut components = Vec::new();
    let first = import_child(ast, node, *node.children.get(index)?)?;
    components.push(import_segment(ast, first)?);
    index += 1;
    while index < node.children.len() {
        if !import_token(
            ast,
            node,
            node.children[index],
            SurfaceTokenKind::ReservedSymbol,
            ".",
        ) {
            return None;
        }
        let segment = import_child(ast, node, *node.children.get(index + 1)?)?;
        components.push(import_segment(ast, segment)?);
        index += 2;
    }
    Some((prefix, components))
}

fn import_alias_candidate(
    ast: &SurfaceAst,
    node: &SurfaceNode,
    ordinal: usize,
) -> Option<ImportPathCandidate> {
    let path = import_child(ast, node, *node.children.first()?)?;
    let (prefix, components) = import_path(ast, path)?;
    let mut candidate = ImportPathCandidate::new(components, prefix, None, node.range, ordinal);
    match node.children.as_slice() {
        [_] => {}
        [_, as_id, alias_id]
            if import_token(ast, node, *as_id, SurfaceTokenKind::ReservedWord, "as") =>
        {
            let alias = import_child(ast, node, *alias_id)?;
            candidate.alias = Some(import_segment(ast, alias)?);
            candidate.alias_range = Some(alias.range);
        }
        _ => return None,
    }
    Some(candidate)
}

fn branch_import_candidates(
    ast: &SurfaceAst,
    node: &SurfaceNode,
    ordinal: usize,
) -> Option<Vec<ImportPathCandidate>> {
    let path = import_child(ast, node, *node.children.first()?)?;
    let (prefix, base) = import_path(ast, path)?;
    let children = &node.children;
    if children.len() < 4
        || !children.len().is_multiple_of(2)
        || !import_token(
            ast,
            node,
            children[1],
            SurfaceTokenKind::ReservedSymbol,
            ".{",
        )
        || !import_token(
            ast,
            node,
            *children.last()?,
            SurfaceTokenKind::ReservedSymbol,
            "}",
        )
    {
        return None;
    }
    let mut candidates = Vec::new();
    for (index, id) in children[2..children.len() - 1].iter().enumerate() {
        if index % 2 == 1 {
            if !import_token(ast, node, *id, SurfaceTokenKind::ReservedSymbol, ",") {
                return None;
            }
            continue;
        }
        let member = import_child(ast, node, *id)?;
        let mut components = base.clone();
        components.push(import_segment(ast, member)?);
        candidates.push(
            ImportPathCandidate::new(
                components,
                prefix,
                None,
                node.range,
                ordinal + candidates.len(),
            )
            .with_branch_provenance(path.range, member.range),
        );
    }
    Some(candidates)
}

/// Package, namespace, or module candidate found before a path-resolution
/// failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPathPartialCandidate {
    namespace_root: Option<NamespaceRoot>,
    matched_prefix: Vec<String>,
    package: Option<PackageId>,
    remaining_components: Vec<String>,
}

impl ImportPathPartialCandidate {
    fn new(
        namespace_root: Option<NamespaceRoot>,
        matched_prefix: Vec<String>,
        package: Option<PackageId>,
        remaining_components: Vec<String>,
    ) -> Self {
        Self {
            namespace_root,
            matched_prefix,
            package,
            remaining_components,
        }
    }

    /// Returns the namespace root that matched, if any.
    #[must_use]
    pub const fn namespace_root(&self) -> Option<NamespaceRoot> {
        self.namespace_root
    }

    /// Returns the matched namespace/package prefix.
    #[must_use]
    pub fn matched_prefix(&self) -> &[String] {
        &self.matched_prefix
    }

    /// Returns the matched package candidate, if one was found.
    #[must_use]
    pub const fn package(&self) -> Option<&PackageId> {
        self.package.as_ref()
    }

    /// Returns module-path components remaining after namespace/package
    /// selection.
    #[must_use]
    pub fn remaining_components(&self) -> &[String] {
        &self.remaining_components
    }
}

/// Resolved source-shaped import before graph-edge deduplication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedImportCandidate {
    target: ModuleId,
    alias: String,
    explicit_alias: Option<String>,
    range: SourceRange,
    alias_range: Option<SourceRange>,
    ordinal: usize,
    spelling: String,
    components: Vec<String>,
    prefix: ImportPathPrefix,
    binding: Option<ImportPathPartialCandidate>,
    branch_base_range: Option<SourceRange>,
    branch_member_range: Option<SourceRange>,
    recovered: bool,
}

impl ResolvedImportCandidate {
    fn new(
        candidate: &ImportPathCandidate,
        target: ModuleId,
        alias: String,
        binding: Option<ImportPathPartialCandidate>,
    ) -> Self {
        Self {
            target,
            alias,
            explicit_alias: candidate.alias.clone(),
            range: candidate.range,
            alias_range: candidate.alias_range,
            ordinal: candidate.ordinal,
            spelling: candidate.spelling(),
            components: candidate.components.clone(),
            prefix: candidate.prefix,
            binding,
            branch_base_range: candidate.branch_base_range,
            branch_member_range: candidate.branch_member_range,
            recovered: candidate.recovered,
        }
    }

    /// Returns the canonical, alias-independent target module.
    #[must_use]
    pub const fn target(&self) -> &ModuleId {
        &self.target
    }

    /// Returns the local import alias spelling.
    #[must_use]
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// Returns the explicit alias spelling, if the source used `as`.
    #[must_use]
    pub fn explicit_alias(&self) -> Option<&str> {
        self.explicit_alias.as_deref()
    }

    /// Returns the source span that introduced the import.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the explicit alias source span, if present.
    #[must_use]
    pub const fn alias_range(&self) -> Option<SourceRange> {
        self.alias_range
    }

    /// Returns the source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns the source path spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns normalized path components.
    #[must_use]
    pub fn components(&self) -> &[String] {
        &self.components
    }

    /// Returns the relative or unprefixed path marker.
    #[must_use]
    pub const fn prefix(&self) -> ImportPathPrefix {
        self.prefix
    }

    /// Returns namespace/package binding provenance, if cross-package
    /// resolution was used.
    #[must_use]
    pub const fn binding(&self) -> Option<&ImportPathPartialCandidate> {
        self.binding.as_ref()
    }

    /// Returns the shared branch base span, if this came from a branch import.
    #[must_use]
    pub const fn branch_base_range(&self) -> Option<SourceRange> {
        self.branch_base_range
    }

    /// Returns the branch member span, if this came from a branch import.
    #[must_use]
    pub const fn branch_member_range(&self) -> Option<SourceRange> {
        self.branch_member_range
    }

    /// Returns whether parser recovery was involved.
    #[must_use]
    pub const fn recovered(&self) -> bool {
        self.recovered
    }

    /// Converts the resolved source candidate into a canonical graph edge
    /// candidate.
    #[must_use]
    pub fn graph_candidate(&self) -> ImportEdgeCandidate {
        ImportEdgeCandidate::new(self.target.clone(), self.range, self.ordinal)
    }
}

/// Unresolved source-shaped import retained for recovery and later
/// diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedImportCandidate {
    spelling: String,
    components: Vec<String>,
    prefix: ImportPathPrefix,
    alias: Option<String>,
    alias_range: Option<SourceRange>,
    range: SourceRange,
    ordinal: usize,
    class: ImportPathFailureClass,
    partial: Option<ImportPathPartialCandidate>,
    candidate_target: Option<ModuleId>,
    branch_base_range: Option<SourceRange>,
    branch_member_range: Option<SourceRange>,
    recovered: bool,
}

impl UnresolvedImportCandidate {
    fn from_candidate(
        candidate: &ImportPathCandidate,
        class: ImportPathFailureClass,
        partial: Option<ImportPathPartialCandidate>,
        candidate_target: Option<ModuleId>,
    ) -> Self {
        Self {
            spelling: candidate.spelling(),
            components: candidate.components.clone(),
            prefix: candidate.prefix,
            alias: candidate.alias.clone(),
            alias_range: candidate.alias_range,
            range: candidate.range,
            ordinal: candidate.ordinal,
            class,
            partial,
            candidate_target,
            branch_base_range: candidate.branch_base_range,
            branch_member_range: candidate.branch_member_range,
            recovered: candidate.recovered,
        }
    }

    fn from_resolved(resolved: ResolvedImportCandidate, class: ImportPathFailureClass) -> Self {
        Self {
            spelling: resolved.spelling,
            components: resolved.components,
            prefix: resolved.prefix,
            alias: resolved.explicit_alias,
            alias_range: resolved.alias_range,
            range: resolved.range,
            ordinal: resolved.ordinal,
            class,
            partial: resolved.binding,
            candidate_target: Some(resolved.target),
            branch_base_range: resolved.branch_base_range,
            branch_member_range: resolved.branch_member_range,
            recovered: resolved.recovered,
        }
    }

    /// Returns the unresolved source path spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns normalized path components when parseable.
    #[must_use]
    pub fn components(&self) -> &[String] {
        &self.components
    }

    /// Returns the relative or unprefixed path marker.
    #[must_use]
    pub const fn prefix(&self) -> ImportPathPrefix {
        self.prefix
    }

    /// Returns the explicit alias spelling, if present.
    #[must_use]
    pub fn alias(&self) -> Option<&str> {
        self.alias.as_deref()
    }

    /// Returns the explicit alias source span, if present.
    #[must_use]
    pub const fn alias_range(&self) -> Option<SourceRange> {
        self.alias_range
    }

    /// Returns the candidate source span.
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
    pub const fn class(&self) -> ImportPathFailureClass {
        self.class
    }

    /// Returns partial namespace/package/module provenance, if any.
    #[must_use]
    pub const fn partial(&self) -> Option<&ImportPathPartialCandidate> {
        self.partial.as_ref()
    }

    /// Returns a canonical module candidate found before a later failure, such
    /// as duplicate alias rejection.
    #[must_use]
    pub const fn candidate_target(&self) -> Option<&ModuleId> {
        self.candidate_target.as_ref()
    }

    /// Returns the shared branch base span, if this came from a branch import.
    #[must_use]
    pub const fn branch_base_range(&self) -> Option<SourceRange> {
        self.branch_base_range
    }

    /// Returns the branch member span, if this came from a branch import.
    #[must_use]
    pub const fn branch_member_range(&self) -> Option<SourceRange> {
        self.branch_member_range
    }

    /// Returns whether parser recovery was involved.
    #[must_use]
    pub const fn recovered(&self) -> bool {
        self.recovered
    }
}

/// Crate-local import path failure class. These are not public diagnostic
/// codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ImportPathFailureClass {
    /// The candidate had no usable path components.
    EmptyPath,
    /// The namespace root or package-name binding was unknown.
    UnknownNamespaceOrPackage,
    /// The package was known, but the module path was absent.
    UnknownModule,
    /// A `..` prefix would escape the current package root.
    RelativePathEscapesPackage,
    /// The parser recovered a malformed directive.
    RecoveredSyntax,
    /// The alias was bound to multiple canonical modules.
    DuplicateAlias,
    /// The alias collided with a reserved namespace root.
    AliasRootConflict,
    /// The candidate shape was not semantically usable.
    IllegalCandidateState,
}

/// Source-shaped import path resolution result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPathResolution {
    resolved: Vec<ResolvedImportCandidate>,
    unresolved: Vec<UnresolvedImportCandidate>,
}

impl ImportPathResolution {
    fn new(
        mut resolved: Vec<ResolvedImportCandidate>,
        mut unresolved: Vec<UnresolvedImportCandidate>,
    ) -> Self {
        resolved.sort_by(resolved_import_candidate_cmp);
        unresolved.sort_by(unresolved_import_candidate_cmp);
        Self {
            resolved,
            unresolved,
        }
    }

    /// Returns resolved imports in deterministic source order.
    #[must_use]
    pub fn resolved(&self) -> &[ResolvedImportCandidate] {
        &self.resolved
    }

    /// Returns unresolved imports in deterministic source order.
    #[must_use]
    pub fn unresolved(&self) -> &[UnresolvedImportCandidate] {
        &self.unresolved
    }

    /// Returns whether any candidate failed semantic path resolution.
    #[must_use]
    pub const fn has_unresolved(&self) -> bool {
        !self.unresolved.is_empty()
    }

    /// Produces canonical graph candidates for this module from the resolved
    /// import subset.
    #[must_use]
    pub fn module_candidates(&self, module: ModuleId) -> ModuleImportCandidates {
        ModuleImportCandidates::new(
            module,
            self.resolved
                .iter()
                .map(ResolvedImportCandidate::graph_candidate)
                .collect(),
        )
    }
}

fn summary_module(identity: &ModuleSummaryIdentity) -> ModuleId {
    ModuleId::new(
        PackageId::new(&identity.package_id),
        ModulePath::new(&identity.module_path),
    )
}

fn qualified_symbol_path(
    binding: &ResolvedImportCandidate,
    summary: &ModuleSummary,
    row: &ExportedSymbolSummary,
) -> Option<Vec<String>> {
    let identity = &summary.module;
    let owner_prefix = format!("{}::{}::", identity.package_id, identity.module_path);
    let dotted_prefix = format!("{}.{}.", identity.package_id, identity.module_path);
    let relative = row
        .fully_qualified_name
        .strip_prefix(&owner_prefix)
        .or_else(|| row.fully_qualified_name.strip_prefix(&dotted_prefix))?;
    let mut components = relative
        .replace("::", ".")
        .split('.')
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let name = components.pop()?;
    // Colons cannot distinguish a source name from the current opaque local-id encoding.
    if name.contains(':')
        || mizar_lexer::is_reserved_word(&name)
        || mizar_lexer::is_reserved_symbol(&name)
        || !(mizar_lexer::is_identifier(&name)
            || mizar_lexer::is_constructor_name_spelling(&name)
            || mizar_lexer::is_user_symbol_spelling(&name))
        || components
            .iter()
            .any(|part| !mizar_lexer::is_identifier(part))
    {
        return None;
    }
    let canonical_namespace = identity
        .module_path
        .split('.')
        .map(str::to_owned)
        .chain(components.iter().cloned())
        .collect::<Vec<_>>();
    if row.namespace_path != components && row.namespace_path != canonical_namespace {
        return None;
    }
    components.insert(0, binding.alias.clone());
    components.push(name);
    Some(components)
}

fn load_public_closure(
    module_index: ModuleIndexInput<'_>,
    module: &IndexedModuleId,
    expected: Option<Hash>,
    anchor: SourceAnchor,
    reader: &mut impl FnMut(&IndexedModuleId, Option<Hash>, SourceAnchor) -> Option<ModuleSummary>,
    summaries: &mut BTreeMap<ModuleId, ModuleSummary>,
    visiting: &mut BTreeSet<ModuleId>,
) -> Option<()> {
    let id = module_index.resolver_module_id(module);
    if let Some(summary) = summaries.get(&id) {
        return expected
            .is_none_or(|hash| hash == summary.interface_hash)
            .then_some(());
    }
    if !visiting.insert(id.clone()) {
        return None;
    }
    let summary = reader(module, expected, anchor.clone())?;
    if summary_module(&summary.module) != id
        || expected.is_some_and(|hash| summary.interface_hash != hash)
    {
        return None;
    }
    for edge in &summary.reexports {
        if edge.target_item_origin_id.is_some()
            || edge.exported_name.is_some()
            || !summary
                .dependency_interfaces
                .iter()
                .any(|reference| reference.module == edge.target_module)
        {
            return None;
        }
    }
    for reference in &summary.dependency_interfaces {
        let target = IndexedModuleId::new(
            PackageId::new(&reference.module.package_id),
            ModulePath::new(&reference.module.module_path),
        );
        load_public_closure(
            module_index,
            &target,
            Some(reference.interface_hash),
            anchor.clone(),
            reader,
            summaries,
            visiting,
        )?;
        if summaries
            .get(&module_index.resolver_module_id(&target))?
            .module
            != reference.module
        {
            return None;
        }
    }
    visiting.remove(&id);
    summaries.insert(id, summary);
    Some(())
}

fn frontend_export_paths(
    ast: &SurfaceAst,
    source: &mizar_frontend::source::SourceUnit,
) -> Option<Vec<ImportPathCandidate>> {
    let module = ModuleId::new(source.package_id.clone(), source.module_path.clone());
    let shells = crate::declarations::DeclarationShellCollector::new(ast, &module).collect();
    let root = ast.node(ast.root()?)?;
    let unit = root
        .children
        .iter()
        .filter_map(|id| ast.node(*id))
        .find(|node| matches!(node.kind, SurfaceNodeKind::CompilationUnit))?;
    let items = import_child(ast, unit, *unit.children.first()?)?;
    let mut prelude = true;
    let mut export_count = 0;
    for id in &items.children {
        let item = import_child(ast, items, *id)?;
        if matches!(item.kind, SurfaceNodeKind::ExportItem) {
            if !prelude {
                return None;
            }
            export_count += 1;
        } else if !matches!(item.kind, SurfaceNodeKind::ImportItem) {
            prelude = false;
        }
    }
    if export_count != shells.exports().len() {
        return None;
    }
    let mut paths = Vec::new();
    for shell in shells.exports() {
        let item = ast.node(shell.node_id())?;
        if shell.recovered()
            || !valid_import_subtree(ast, item)
            || item.children.len() < 3
            || item.children.len().is_multiple_of(2)
            || !import_token(
                ast,
                item,
                item.children[0],
                SurfaceTokenKind::ReservedWord,
                "export",
            )
            || !import_token(
                ast,
                item,
                *item.children.last()?,
                SurfaceTokenKind::ReservedSymbol,
                ";",
            )
        {
            return None;
        }
        for view in ast.token_views().filter(|view| {
            item.range.start <= view.range().start && view.range().end <= item.range.end
        }) {
            source.line_map.validate_range(view.range()).ok()?;
            if source
                .source_text
                .get(view.range().start..view.range().end)?
                != view.as_token()?.text.as_ref()
            {
                return None;
            }
        }
        let mut represented = 0;
        for (index, id) in item.children[1..item.children.len() - 1].iter().enumerate() {
            if index % 2 == 1 {
                if !import_token(ast, item, *id, SurfaceTokenKind::ReservedSymbol, ",") {
                    return None;
                }
                continue;
            }
            let path = import_child(ast, item, *id)?;
            let (prefix, components) = import_path(ast, path)?;
            let candidate =
                ImportPathCandidate::new(components, prefix, None, path.range, paths.len());
            let shell_path = shell.paths().get(represented)?;
            if shell_path.range() != path.range || shell_path.spelling() != candidate.spelling() {
                return None;
            }
            represented += 1;
            paths.push(candidate);
        }
        if represented != shell.paths().len() {
            return None;
        }
    }
    Some(paths)
}

/// Resolves source-shaped import paths through the resolver module-index seam.
#[derive(Clone, Copy)]
pub struct ImportPathResolver<'a> {
    module_index: ModuleIndexInput<'a>,
    cargo_roots: Option<&'a BTreeMap<String, PackageId>>,
}

/// Immutable source bindings and canonical dependency surfaces from one frontend run.
/// Failed semantic imports remain explicit; they make the whole visible surface unavailable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedImportView {
    module: ModuleId,
    source_id: SourceId,
    source_hash: Hash,
    resolution: ImportPathResolution,
    summaries: Vec<ModuleSummary>,
    exports: Vec<(SourceRange, ModuleSummaryIdentity)>,
    reexports: Vec<ModuleReexportSummary>,
    dependency_interfaces: Vec<DependencyInterfaceRef>,
    visible: Option<Vec<(usize, usize)>>,
    aliases: Vec<ExportedSymbolSummary>,
}

impl PublishedImportView {
    /// Adds authenticated forwarding/dependency inputs to the caller's genuine source summary.
    /// The caller owns declaration/lexical provenance; this only authenticates composition.
    pub fn compose_summary(&self, mut summary: ModuleSummary) -> Option<ModuleSummary> {
        self.visible.as_ref()?;
        if summary_module(&summary.module) != self.module
            || summary.source_hash != self.source_hash
            || !summary.reexports.is_empty()
            || !summary.dependency_interfaces.is_empty()
        {
            return None;
        }
        mizar_artifact::module_summary::module_summary_json(&summary).ok()?;
        for mut alias in self.aliases.iter().cloned() {
            alias.interface_fingerprint = alias
                .compute_interface_fingerprint(summary.schema_version, &summary.module)
                .ok()?;
            summary.exported_symbols.push(alias);
        }
        summary.reexports.clone_from(&self.reexports);
        summary
            .dependency_interfaces
            .clone_from(&self.dependency_interfaces);
        summary.refresh_interface_hash().ok()?;
        mizar_artifact::module_summary::module_summary_json(&summary).ok()?;
        Some(summary)
    }

    /// Returns the importing module's canonical identity.
    pub const fn module(&self) -> &ModuleId {
        &self.module
    }
    /// Returns the original importing source identity.
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }
    /// Returns the exact importing source hash.
    pub const fn source_hash(&self) -> Hash {
        self.source_hash
    }
    /// Returns every resolved and unresolved source binding, including duplicates and conflicts.
    pub const fn resolution(&self) -> &ImportPathResolution {
        &self.resolution
    }
    /// Returns canonical public summaries, without rehoming foreign lexical envelopes.
    pub fn summaries(&self) -> &[ModuleSummary] {
        &self.summaries
    }
    /// Returns source-ordered export paths and their canonical targets, preserving duplicates.
    pub fn exports(&self) -> &[(SourceRange, ModuleSummaryIdentity)] {
        &self.exports
    }
    /// Returns canonical outgoing module forwarding edges; ordinary imports add no edges.
    pub fn reexports(&self) -> &[ModuleReexportSummary] {
        &self.reexports
    }
    /// Returns all consumed dependency interfaces in canonical module order.
    pub fn dependency_interfaces(&self) -> &[DependencyInterfaceRef] {
        &self.dependency_interfaces
    }
    /// Pairs each source namespace binding with every public surface in its forwarding closure.
    /// The binding owns local access spelling; each summary retains canonical origin/name paths.
    pub fn visible_surfaces(
        &self,
    ) -> Option<impl Iterator<Item = (&ResolvedImportCandidate, &ModuleSummary)>> {
        self.visible.as_ref().map(|visible| {
            visible.iter().map(|(binding, summary)| {
                (
                    &self.resolution.resolved[*binding],
                    &self.summaries[*summary],
                )
            })
        })
    }

    /// Returns resolver-qualified symbol access paths and their unchanged canonical rows.
    // Rationale: pair existing owner rows and local paths without a parallel wrapper type.
    #[allow(clippy::type_complexity)]
    pub fn visible_symbols(
        &self,
    ) -> Option<
        Vec<(
            &ResolvedImportCandidate,
            &ModuleSummaryIdentity,
            &ExportedSymbolSummary,
            Vec<String>,
        )>,
    > {
        self.visible_surfaces()?
            .flat_map(|(binding, summary)| {
                summary.exported_symbols.iter().map(move |row| {
                    Some((
                        binding,
                        &summary.module,
                        row,
                        qualified_symbol_path(binding, summary, row)?,
                    ))
                })
            })
            .collect()
    }

    /// Returns label access paths in their owner's relative namespace, retaining label origin.
    // Rationale: pair existing owner rows and local paths without a parallel wrapper type.
    #[allow(clippy::type_complexity)]
    pub fn visible_labels(
        &self,
    ) -> Option<
        Vec<(
            &ResolvedImportCandidate,
            &ModuleSummaryIdentity,
            &ExportedLabelSummary,
            Vec<String>,
        )>,
    > {
        self.visible_surfaces()?
            .flat_map(|(binding, summary)| {
                summary.exported_labels.iter().map(move |row| {
                    let mut owners = summary.exported_symbols.iter().filter(|symbol| {
                        symbol.fully_qualified_name == row.owner_fully_qualified_name
                    });
                    let owner = owners.next()?;
                    if owners.next().is_some() || !mizar_lexer::is_identifier(&row.label) {
                        return None;
                    }
                    let mut access = qualified_symbol_path(binding, summary, owner)?;
                    *access.last_mut()? = row.label.clone();
                    Some((binding, &summary.module, row, access))
                })
            })
            .collect()
    }
}

impl<'a> ImportPathResolver<'a> {
    /// Creates a path resolver backed by the resolver module-index input.
    #[must_use]
    pub const fn new(module_index: ModuleIndexInput<'a>) -> Self {
        Self {
            module_index,
            cargo_roots: None,
        }
    }

    /// Publishes complete source import/export bindings and their validated public closure.
    /// The caller retains genuine frontend provenance and publication freshness ownership.
    pub fn publish_frontend(
        self,
        output: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
        source: &mizar_frontend::source::SourceUnit,
        mut summary_reader: impl FnMut(&IndexedModuleId, Option<Hash>) -> Option<CanonicalJson>,
    ) -> Option<PublishedImportView> {
        self.publish(output, source, |module, expected, anchor| {
            let mut request =
                crate::module_summary_reuse::ModuleSummaryReuseRequest::new(module, anchor);
            if let Some(hash) = expected {
                request = request.with_expected_interface_hash(hash);
            }
            crate::module_summary_reuse::ModuleSummaryReuse::new(self.module_index)
                .read_public_summary(request, &summary_reader(module, expected)?)
        })
    }

    fn publish(
        self,
        output: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
        source: &mizar_frontend::source::SourceUnit,
        mut summary_reader: impl FnMut(
            &IndexedModuleId,
            Option<Hash>,
            SourceAnchor,
        ) -> Option<ModuleSummary>,
    ) -> Option<PublishedImportView> {
        if !output.diagnostics.is_empty()
            || source.line_map.source_id() != source.source_id
            || source.line_map.source() != source.source_text.as_ref()
            || source.line_map.text_hash() != source.source_hash
        {
            return None;
        }
        let resolution = self.resolve_frontend(output, source)?;
        let module = ModuleId::new(source.package_id.clone(), source.module_path.clone());
        let export_paths = frontend_export_paths(output.ast.as_ref()?, source)?;
        let mut view = PublishedImportView {
            module: module.clone(),
            source_id: source.source_id,
            source_hash: source.source_hash,
            resolution,
            summaries: Vec::new(),
            exports: Vec::new(),
            reexports: Vec::new(),
            dependency_interfaces: Vec::new(),
            visible: None,
            aliases: vec![],
        };
        let ast = output.ast.as_ref()?;
        if ast
            .node_views()
            .any(|n| n.kind() == &SurfaceNodeKind::TypeAliasDeclaration)
        {
            let arena = crate::resolved_ast::SurfaceResolvedArena::lower(ast, &module).ok()?;
            // An invalid declaration supplies no import candidate. Checker replays
            // all declarations from the locked sources and reports the cause.
            if let Ok(aliases) = crate::symbols::source_type_aliases(&arena) {
                for (name, bindings) in aliases {
                    let Some(alias) = bindings.into_iter().find(|alias| alias.public) else {
                        continue;
                    };
                    let slot = |id| {
                        if let Some(i) = alias.formals.iter().position(|(binder, _)| *binder == id)
                        {
                            return Some(format!("${i}"));
                        }
                        match arena.arena().node(id)?.kind() {
                            SurfaceNodeKind::Token(t)
                                if matches!(t.text.as_ref(), "set" | "object") =>
                            {
                                Some(t.text.to_string())
                            }
                            _ => None,
                        }
                    };
                    let domains = alias
                        .formals
                        .iter()
                        .map(|(_, domain)| match domain {
                            None => Some("type".to_owned()),
                            Some(id) => slot(*id),
                        })
                        .collect::<Option<Vec<_>>>()?;
                    view.aliases.push(ExportedSymbolSummary {
                        origin_id: format!("type-alias/v1/{name}"),
                        fully_qualified_name: format!(
                            "{}::{}::{name}",
                            module.package().as_str(),
                            module.path().as_str()
                        ),
                        namespace_path: vec![],
                        visibility: "public".into(),
                        declaration_kind: "type-alias".into(),
                        source_range: mizar_artifact::module_summary::SourceRangeSummary {
                            start_byte: alias.range.start as u64,
                            end_byte: alias.range.end as u64,
                        },
                        rendered_signature: format!(
                            "type [{}] = {}",
                            domains.join(","),
                            slot(alias.expansion)?
                        ),
                        interface_fingerprint: source.source_hash,
                        proof_status: None,
                    });
                }
            }
        }
        if view.resolution.has_unresolved() {
            return export_paths.is_empty().then_some(view);
        }
        let mut summaries = BTreeMap::new();
        for binding in view.resolution.resolved() {
            if binding.target == module {
                return None;
            }
            load_public_closure(
                self.module_index,
                &IndexedModuleId::new(
                    binding.target.package().clone(),
                    binding.target.path().clone(),
                ),
                None,
                SourceAnchor::Range(binding.range),
                &mut summary_reader,
                &mut summaries,
                &mut BTreeSet::new(),
            )?;
        }
        if summaries.contains_key(&module) {
            return None;
        }
        for candidate in export_paths {
            let range = candidate.range;
            let aliases = view
                .resolution
                .resolved()
                .iter()
                .filter(|binding| {
                    candidate.prefix == ImportPathPrefix::Unprefixed
                        && candidate.components.len() == 1
                        && candidate.components[0] == binding.alias()
                })
                .map(|binding| binding.target.clone())
                .collect::<BTreeSet<_>>();
            let target = if let Some(target) = aliases.first() {
                target.clone()
            } else {
                let resolved = self.resolve(&module, &[candidate]);
                let [binding] = resolved.resolved() else {
                    return None;
                };
                binding.target.clone()
            };
            if !view
                .resolution
                .resolved()
                .iter()
                .any(|binding| binding.target == target)
            {
                return None;
            }
            view.exports
                .push((range, summaries.get(&target)?.module.clone()));
        }
        view.reexports = view
            .exports
            .iter()
            .map(|(_, identity)| identity.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|target_module| ModuleReexportSummary {
                target_module,
                target_item_origin_id: None,
                exported_name: None,
                provenance_origin_id: None,
            })
            .collect();
        view.summaries = summaries.into_values().collect();
        view.dependency_interfaces = view
            .summaries
            .iter()
            .map(|summary| DependencyInterfaceRef {
                module: summary.module.clone(),
                interface_hash: summary.interface_hash,
            })
            .collect();
        let mut visible = Vec::new();
        for (binding_index, binding) in view.resolution.resolved().iter().enumerate() {
            let mut pending = vec![binding.target.clone()];
            let mut seen = BTreeSet::new();
            while let Some(target) = pending.pop() {
                if !seen.insert(target.clone()) {
                    continue;
                }
                let index = view
                    .summaries
                    .iter()
                    .position(|summary| summary_module(&summary.module) == target)?;
                visible.push((binding_index, index));
                pending.extend(
                    view.summaries[index]
                        .reexports
                        .iter()
                        .map(|edge| summary_module(&edge.target_module)),
                );
            }
        }
        visible.sort_unstable();
        view.visible = Some(visible);
        view.visible_symbols()?;
        view.visible_labels()?;
        Some(view)
    }

    /// Checks trusted frontend/source correspondence before resolving parsed imports.
    /// The caller owns sealed provenance, currentness and diagnostic admission.
    pub fn resolve_frontend(
        self,
        output: &mizar_frontend::orchestration::FrontendOutput<SurfaceAst>,
        source: &mizar_frontend::source::SourceUnit,
    ) -> Option<ImportPathResolution> {
        let ast = output.ast.as_ref()?;
        output.cache_keys.ast.as_ref()?;
        if output.source != *source
            || output.preprocessed.source_id != source.source_id
            || ast.source_id != source.source_id
            || ast
                .node_views()
                .any(|view| view.as_recovery().is_some() || view.is_recovered())
        {
            return None;
        }
        let candidates = ImportPathCandidate::from_surface_ast(ast)?;
        let provisional = ImportPathCandidate::from_frontend_imports(
            &mizar_frontend::lexical_env::LexicalEnvironmentRequest {
                source_id: source.source_id,
                import_stubs: &output.preprocessed.import_stubs,
                edition: source.edition.clone(),
            },
        )?;
        if candidates.len() != provisional.len() {
            return None;
        }
        for ((candidate, prescan), stub) in candidates
            .iter()
            .zip(&provisional)
            .zip(&output.preprocessed.import_stubs)
        {
            if candidate.components() != prescan.components()
                || candidate.prefix() != prescan.prefix()
                || candidate.alias() != prescan.alias()
                || candidate.alias_range() != prescan.alias_range()
                || candidate.branch_base_range() != prescan.branch_base_range()
                || candidate.branch_member_range() != prescan.branch_member_range()
                || if candidate.branch_member_range().is_some() {
                    candidate.range().start > prescan.range().start
                        || candidate.range().end < prescan.range().end
                } else {
                    candidate.range() != prescan.range()
                }
            {
                return None;
            }
            for range in std::iter::once(candidate.range())
                .chain(std::iter::once(stub.span))
                .chain(std::iter::once(stub.path.span))
                .chain(stub.path.source_segments.iter().copied())
                .chain(candidate.alias_range())
            {
                source.line_map.validate_range(range).ok()?;
            }
            let prefix = match candidate.prefix() {
                ImportPathPrefix::Unprefixed => "",
                ImportPathPrefix::Current => ".",
                ImportPathPrefix::Parent => "..",
            };
            if stub.path.spelling.as_ref()
                != format!("{prefix}{}", candidate.components().join("."))
            {
                return None;
            }
        }
        // Authenticate the whole import framing, not just path coordinates.
        for item in ast.node_views().filter_map(|view| view.as_import_item()) {
            let range = item.range();
            source.line_map.validate_range(range).ok()?;
            for view in ast
                .token_views()
                .filter(|view| range.start <= view.range().start && view.range().end <= range.end)
            {
                source.line_map.validate_range(view.range()).ok()?;
                if source
                    .source_text
                    .get(view.range().start..view.range().end)?
                    != view.as_token()?.text.as_ref()
                {
                    return None;
                }
            }
        }
        Some(self.resolve(
            &ModuleId::new(source.package_id.clone(), source.module_path.clone()),
            &candidates,
        ))
    }

    /// Resolves import path candidates for the current module.
    #[must_use]
    pub fn resolve(
        self,
        current_module: &ModuleId,
        candidates: &[ImportPathCandidate],
    ) -> ImportPathResolution {
        let mut ordered = candidates.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| import_path_candidate_cmp(left, right));

        let mut resolved = Vec::new();
        let mut unresolved = Vec::new();

        for candidate in ordered {
            match self.resolve_one(current_module, candidate) {
                PathCandidateResolution::Resolved(candidate) => resolved.push(candidate),
                PathCandidateResolution::Unresolved(candidate) => unresolved.push(candidate),
            }
        }

        let conflict_aliases = conflicting_aliases(&resolved);
        if !conflict_aliases.is_empty() {
            let mut kept = Vec::with_capacity(resolved.len());
            for candidate in resolved {
                if conflict_aliases.contains(candidate.alias()) {
                    unresolved.push(UnresolvedImportCandidate::from_resolved(
                        candidate,
                        ImportPathFailureClass::DuplicateAlias,
                    ));
                } else {
                    kept.push(candidate);
                }
            }
            resolved = kept;
        }

        ImportPathResolution::new(resolved, unresolved)
    }

    fn resolve_one(
        self,
        current_module: &ModuleId,
        candidate: &ImportPathCandidate,
    ) -> PathCandidateResolution {
        if candidate.recovered() {
            return self.unresolved(
                candidate,
                ImportPathFailureClass::RecoveredSyntax,
                None,
                None,
            );
        }

        if candidate.components().is_empty() {
            return self.unresolved(candidate, ImportPathFailureClass::EmptyPath, None, None);
        }

        let Some(alias) = candidate.effective_alias() else {
            return self.unresolved(candidate, ImportPathFailureClass::EmptyPath, None, None);
        };
        if alias.is_empty() {
            return self.unresolved(
                candidate,
                ImportPathFailureClass::IllegalCandidateState,
                None,
                None,
            );
        }
        if self.cargo_roots.map_or_else(
            || reserved_namespace_root(&alias).is_some(),
            |_| alias == "core",
        ) {
            return self.unresolved(
                candidate,
                ImportPathFailureClass::AliasRootConflict,
                None,
                None,
            );
        }

        match candidate.prefix() {
            ImportPathPrefix::Current => {
                self.resolve_current_relative(current_module, candidate, alias)
            }
            ImportPathPrefix::Parent => {
                self.resolve_parent_relative(current_module, candidate, alias)
            }
            ImportPathPrefix::Unprefixed => {
                self.resolve_unprefixed(current_module, candidate, alias)
            }
        }
    }

    fn resolve_current_relative(
        self,
        current_module: &ModuleId,
        candidate: &ImportPathCandidate,
        alias: String,
    ) -> PathCandidateResolution {
        let mut path = module_dir_components(current_module);
        path.extend(candidate.components().iter().cloned());
        let partial = package_local_partial(current_module.package(), &path);
        self.resolve_package_module(
            candidate,
            current_module.package().clone(),
            path,
            alias,
            Some(partial),
        )
    }

    fn resolve_parent_relative(
        self,
        current_module: &ModuleId,
        candidate: &ImportPathCandidate,
        alias: String,
    ) -> PathCandidateResolution {
        let mut path = module_dir_components(current_module);
        if path.pop().is_none() {
            return self.unresolved(
                candidate,
                ImportPathFailureClass::RelativePathEscapesPackage,
                None,
                None,
            );
        }
        path.extend(candidate.components().iter().cloned());
        let partial = package_local_partial(current_module.package(), &path);
        self.resolve_package_module(
            candidate,
            current_module.package().clone(),
            path,
            alias,
            Some(partial),
        )
    }

    fn resolve_unprefixed(
        self,
        current_module: &ModuleId,
        candidate: &ImportPathCandidate,
        alias: String,
    ) -> PathCandidateResolution {
        let components = candidate.components();
        if let Some(roots) = self.cargo_roots {
            if components[0] == "core"
                && components.len() == 1
                && candidate.alias().is_some()
                && let Ok(core) = ModuleId::language_core()
            {
                return PathCandidateResolution::Resolved(ResolvedImportCandidate::new(
                    candidate, core, alias, None,
                ));
            }
            let Some(package) = roots.get(&components[0]) else {
                return self.unresolved(
                    candidate,
                    ImportPathFailureClass::UnknownNamespaceOrPackage,
                    None,
                    None,
                );
            };
            return self.resolve_package_module(
                candidate,
                package.clone(),
                components[1..].to_vec(),
                alias,
                None,
            );
        }
        if let Some(root) = reserved_namespace_root(&components[0]) {
            return self.resolve_reserved_root(candidate, root, &components[1..], alias);
        }

        if let Some(binding) =
            longest_namespace_binding(self.module_index.namespace_bindings(), components)
        {
            return self.resolve_binding(candidate, binding, components, alias);
        }

        self.resolve_package_module(
            candidate,
            current_module.package().clone(),
            components.to_vec(),
            alias,
            Some(ImportPathPartialCandidate::new(
                None,
                Vec::new(),
                Some(current_module.package().clone()),
                components.to_vec(),
            )),
        )
    }

    fn resolve_reserved_root(
        self,
        candidate: &ImportPathCandidate,
        root: NamespaceRoot,
        components_after_root: &[String],
        alias: String,
    ) -> PathCandidateResolution {
        let Some(binding) = longest_root_binding(
            self.module_index.namespace_bindings(),
            root,
            components_after_root,
        ) else {
            return self.unresolved(
                candidate,
                ImportPathFailureClass::UnknownNamespaceOrPackage,
                Some(ImportPathPartialCandidate::new(
                    Some(root),
                    Vec::new(),
                    None,
                    components_after_root.to_vec(),
                )),
                None,
            );
        };

        self.resolve_binding(candidate, binding, components_after_root, alias)
    }

    fn resolve_binding(
        self,
        candidate: &ImportPathCandidate,
        binding: &NamespaceIndexEntry,
        components: &[String],
        alias: String,
    ) -> PathCandidateResolution {
        let remaining_components = components[binding.prefix.len()..].to_vec();
        let partial = ImportPathPartialCandidate::new(
            Some(binding.root),
            binding.prefix.clone(),
            Some(binding.package_id.clone()),
            remaining_components.clone(),
        );

        match self.module_index.package(&binding.package_id) {
            Ok(_) => self.resolve_package_module(
                candidate,
                binding.package_id.clone(),
                remaining_components,
                alias,
                Some(partial),
            ),
            Err(_) => self.unresolved(
                candidate,
                ImportPathFailureClass::UnknownNamespaceOrPackage,
                Some(partial),
                None,
            ),
        }
    }

    fn resolve_package_module(
        self,
        candidate: &ImportPathCandidate,
        package: PackageId,
        path_components: Vec<String>,
        alias: String,
        partial: Option<ImportPathPartialCandidate>,
    ) -> PathCandidateResolution {
        let Some(module_path) = module_path_from_components(&path_components) else {
            return self.unresolved(
                candidate,
                ImportPathFailureClass::UnknownModule,
                partial,
                None,
            );
        };
        let module = IndexedModuleId::new(package, module_path);
        match self.module_index.module(&module) {
            Ok(entry) => PathCandidateResolution::Resolved(ResolvedImportCandidate::new(
                candidate,
                self.module_index.module_identity(entry),
                alias,
                partial,
            )),
            Err(_) => self.unresolved(
                candidate,
                ImportPathFailureClass::UnknownModule,
                partial,
                None,
            ),
        }
    }

    fn unresolved(
        self,
        candidate: &ImportPathCandidate,
        class: ImportPathFailureClass,
        partial: Option<ImportPathPartialCandidate>,
        candidate_target: Option<ModuleId>,
    ) -> PathCandidateResolution {
        PathCandidateResolution::Unresolved(UnresolvedImportCandidate::from_candidate(
            candidate,
            class,
            partial,
            candidate_target,
        ))
    }
}

enum PathCandidateResolution {
    Resolved(ResolvedImportCandidate),
    Unresolved(UnresolvedImportCandidate),
}

fn path_spelling(prefix: ImportPathPrefix, components: &[String]) -> String {
    let path = components.join(".");
    match prefix {
        ImportPathPrefix::Unprefixed => path,
        ImportPathPrefix::Current => {
            if path.is_empty() {
                ".".to_owned()
            } else {
                format!(".{path}")
            }
        }
        ImportPathPrefix::Parent => {
            if path.is_empty() {
                "..".to_owned()
            } else {
                format!("..{path}")
            }
        }
    }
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

fn module_dir_components(module: &ModuleId) -> Vec<String> {
    let mut components = split_module_path(module.path());
    components.pop();
    components
}

fn split_module_path(path: &ModulePath) -> Vec<String> {
    path.as_str()
        .split('.')
        .filter(|component| !component.is_empty())
        .map(str::to_owned)
        .collect()
}

fn module_path_from_components(components: &[String]) -> Option<ModulePath> {
    if components.is_empty() || components.iter().any(String::is_empty) {
        None
    } else {
        Some(ModulePath::new(components.join(".")))
    }
}

fn package_local_partial(
    package: &PackageId,
    path_components: &[String],
) -> ImportPathPartialCandidate {
    ImportPathPartialCandidate::new(
        None,
        Vec::new(),
        Some(package.clone()),
        path_components.to_vec(),
    )
}

fn conflicting_aliases(candidates: &[ResolvedImportCandidate]) -> BTreeSet<String> {
    let mut targets_by_alias = BTreeMap::<String, BTreeSet<ModuleId>>::new();
    for candidate in candidates {
        targets_by_alias
            .entry(candidate.alias().to_owned())
            .or_default()
            .insert(candidate.target().clone());
    }
    targets_by_alias
        .into_iter()
        .filter_map(|(alias, targets)| (targets.len() > 1).then_some(alias))
        .collect()
}

fn import_path_candidate_cmp(left: &ImportPathCandidate, right: &ImportPathCandidate) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.range()).cmp(&range_key(right.range())))
        .then_with(|| left.prefix().cmp(&right.prefix()))
        .then_with(|| left.components().cmp(right.components()))
        .then_with(|| left.alias().cmp(&right.alias()))
}

fn resolved_import_candidate_cmp(
    left: &ResolvedImportCandidate,
    right: &ResolvedImportCandidate,
) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.range()).cmp(&range_key(right.range())))
        .then_with(|| left.spelling().cmp(right.spelling()))
        .then_with(|| left.alias().cmp(right.alias()))
        .then_with(|| left.target().cmp(right.target()))
}

fn unresolved_import_candidate_cmp(
    left: &UnresolvedImportCandidate,
    right: &UnresolvedImportCandidate,
) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.range()).cmp(&range_key(right.range())))
        .then_with(|| left.class().cmp(&right.class()))
        .then_with(|| left.spelling().cmp(right.spelling()))
}

/// Canonical import candidates for one source module.
///
/// Callers must pass an explicit empty candidate set for a zero-import module
/// that should participate in graph ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleImportCandidates {
    module: ModuleId,
    imports: Vec<ImportEdgeCandidate>,
}

impl ModuleImportCandidates {
    /// Creates a candidate set for one module.
    #[must_use]
    pub fn new(module: ModuleId, imports: Vec<ImportEdgeCandidate>) -> Self {
        Self { module, imports }
    }

    /// Returns the source module.
    #[must_use]
    pub const fn module(&self) -> &ModuleId {
        &self.module
    }

    /// Returns canonical import-edge candidates in source collection order.
    #[must_use]
    pub fn imports(&self) -> &[ImportEdgeCandidate] {
        &self.imports
    }
}

/// A canonical import edge candidate before graph deduplication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportEdgeCandidate {
    target: ModuleId,
    range: SourceRange,
    ordinal: usize,
}

impl ImportEdgeCandidate {
    /// Creates a canonical import edge candidate.
    #[must_use]
    pub const fn new(target: ModuleId, range: SourceRange, ordinal: usize) -> Self {
        Self {
            target,
            range,
            ordinal,
        }
    }

    /// Returns the target module.
    #[must_use]
    pub const fn target(&self) -> &ModuleId {
        &self.target
    }

    /// Returns the source range that introduced this candidate.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the source-order ordinal for this candidate.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }
}

/// Builds import graphs against the resolver module-index input.
#[derive(Clone, Copy)]
pub struct ImportGraphBuilder<'a> {
    module_index: ModuleIndexInput<'a>,
}

impl<'a> ImportGraphBuilder<'a> {
    /// Creates a graph builder backed by the resolver module-index input.
    #[must_use]
    pub const fn new(module_index: ModuleIndexInput<'a>) -> Self {
        Self { module_index }
    }

    /// Builds a deterministic import graph and rejects cyclic components.
    ///
    /// Inputs must already contain canonical module identities. Unknown source
    /// or target modules are invalid builder inputs and are reported as build
    /// errors; semantic unresolved-import recovery is a higher-level concern for
    /// the alias/path recovery task.
    pub fn build(
        self,
        modules: &[ModuleImportCandidates],
    ) -> Result<ImportGraphResolution, ImportGraphBuildError> {
        let mut nodes = BTreeSet::<ModuleId>::new();
        let mut canonical_edges = BTreeMap::<(ModuleId, ModuleId), ImportGraphEdge>::new();

        for module in modules {
            self.ensure_source_module(module.module())?;
            nodes.insert(module.module().clone());
            for candidate in module.imports() {
                self.ensure_target_module(module.module(), candidate)?;
                nodes.insert(candidate.target().clone());
                let edge = ImportGraphEdge::new(
                    module.module().clone(),
                    candidate.target().clone(),
                    candidate.range(),
                    candidate.ordinal(),
                );
                canonical_edges
                    .entry((edge.source().clone(), edge.target().clone()))
                    .and_modify(|existing| {
                        if edge_provenance_cmp(&edge, existing).is_lt() {
                            *existing = edge.clone();
                        }
                    })
                    .or_insert(edge);
            }
        }

        let edges = canonical_edges.into_values().collect::<Vec<_>>();
        let cycles = detect_cycles(&nodes, &edges);
        let cyclic_nodes = cycles
            .iter()
            .flat_map(|cycle| cycle.modules().iter().cloned())
            .collect::<BTreeSet<_>>();
        let accepted_nodes = nodes
            .into_iter()
            .filter(|node| !cyclic_nodes.contains(node))
            .collect::<BTreeSet<_>>();
        let accepted_edges = edges
            .iter()
            .filter(|edge| {
                !cyclic_nodes.contains(edge.source()) && !cyclic_nodes.contains(edge.target())
            })
            .cloned()
            .collect::<Vec<_>>();
        let topological_order =
            dependency_first_topological_order(&accepted_nodes, &accepted_edges);
        let graph = ImportGraph::new(
            accepted_nodes.into_iter().collect(),
            accepted_edges,
            topological_order,
        );

        Ok(ImportGraphResolution::new(graph, cycles))
    }

    fn ensure_source_module(&self, module: &ModuleId) -> Result<(), ImportGraphBuildError> {
        self.module_index
            .module(&indexed_module_id(module))
            .map(|_| ())
            .map_err(|lookup| ImportGraphBuildError::UnknownSourceModule {
                module: Box::new(module.clone()),
                lookup: Box::new(lookup),
            })
    }

    fn ensure_target_module(
        &self,
        source: &ModuleId,
        candidate: &ImportEdgeCandidate,
    ) -> Result<(), ImportGraphBuildError> {
        self.module_index
            .module(&indexed_module_id(candidate.target()))
            .map(|_| ())
            .map_err(|lookup| ImportGraphBuildError::UnknownTargetModule {
                source: Box::new(source.clone()),
                target: Box::new(candidate.target().clone()),
                range: candidate.range(),
                ordinal: candidate.ordinal(),
                lookup: Box::new(lookup),
            })
    }
}

/// Completed import graph construction result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportGraphResolution {
    graph: ImportGraph,
    cycles: Vec<ImportCycle>,
}

impl ImportGraphResolution {
    fn new(graph: ImportGraph, mut cycles: Vec<ImportCycle>) -> Self {
        cycles.sort_by(import_cycle_cmp);
        Self { graph, cycles }
    }

    /// Returns the accepted acyclic graph portion.
    #[must_use]
    pub const fn graph(&self) -> &ImportGraph {
        &self.graph
    }

    /// Returns rejected cycles in deterministic order.
    #[must_use]
    pub fn cycles(&self) -> &[ImportCycle] {
        &self.cycles
    }

    /// Returns whether any cycles were rejected.
    #[must_use]
    pub const fn has_cycles(&self) -> bool {
        !self.cycles.is_empty()
    }
}

/// Accepted acyclic import graph portion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportGraph {
    nodes: Vec<ModuleId>,
    edges: Vec<ImportGraphEdge>,
    topological_order: Vec<ModuleId>,
}

impl ImportGraph {
    fn new(
        mut nodes: Vec<ModuleId>,
        mut edges: Vec<ImportGraphEdge>,
        topological_order: Vec<ModuleId>,
    ) -> Self {
        nodes.sort();
        edges.sort_by(import_edge_cmp);
        Self {
            nodes,
            edges,
            topological_order,
        }
    }

    /// Returns accepted graph nodes in canonical order.
    #[must_use]
    pub fn nodes(&self) -> &[ModuleId] {
        &self.nodes
    }

    /// Returns accepted graph edges in deterministic canonical order.
    #[must_use]
    pub fn edges(&self) -> &[ImportGraphEdge] {
        &self.edges
    }

    /// Returns dependency-first topological order for accepted graph nodes.
    #[must_use]
    pub fn topological_order(&self) -> &[ModuleId] {
        &self.topological_order
    }
}

/// A canonical import graph edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportGraphEdge {
    source: ModuleId,
    target: ModuleId,
    range: SourceRange,
    ordinal: usize,
}

impl ImportGraphEdge {
    fn new(source: ModuleId, target: ModuleId, range: SourceRange, ordinal: usize) -> Self {
        Self {
            source,
            target,
            range,
            ordinal,
        }
    }

    /// Returns the importing module.
    #[must_use]
    pub const fn source(&self) -> &ModuleId {
        &self.source
    }

    /// Returns the imported module.
    #[must_use]
    pub const fn target(&self) -> &ModuleId {
        &self.target
    }

    /// Returns the source range for the retained edge provenance.
    #[must_use]
    pub const fn range(&self) -> SourceRange {
        self.range
    }

    /// Returns the source-order ordinal for the retained edge provenance.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }
}

/// A rejected import cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportCycle {
    modules: Vec<ModuleId>,
    edges: Vec<ImportGraphEdge>,
}

impl ImportCycle {
    fn new(mut modules: Vec<ModuleId>, mut edges: Vec<ImportGraphEdge>) -> Self {
        modules.sort();
        edges.sort_by(cycle_edge_cmp);
        Self { modules, edges }
    }

    /// Returns cyclic modules in canonical order.
    #[must_use]
    pub fn modules(&self) -> &[ModuleId] {
        &self.modules
    }

    /// Returns internal cycle edges in deterministic order.
    #[must_use]
    pub fn edges(&self) -> &[ImportGraphEdge] {
        &self.edges
    }
}

/// Build error for canonical import graph construction.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportGraphBuildError {
    /// Source module was not present in the module index.
    UnknownSourceModule {
        /// Missing source module.
        module: Box<ModuleId>,
        /// Underlying module-index lookup error.
        lookup: Box<ModuleIndexProviderError>,
    },
    /// Target module was not present in the module index.
    UnknownTargetModule {
        /// Source module that requested the import.
        source: Box<ModuleId>,
        /// Missing target module.
        target: Box<ModuleId>,
        /// Source range for the import candidate.
        range: SourceRange,
        /// Source-order ordinal for the import candidate.
        ordinal: usize,
        /// Underlying module-index lookup error.
        lookup: Box<ModuleIndexProviderError>,
    },
}

fn indexed_module_id(module: &ModuleId) -> IndexedModuleId {
    IndexedModuleId::new(module.package().clone(), module.path().clone())
}

fn detect_cycles(nodes: &BTreeSet<ModuleId>, edges: &[ImportGraphEdge]) -> Vec<ImportCycle> {
    let adjacency = adjacency(nodes, edges);
    let self_edges = edges
        .iter()
        .filter(|edge| edge.source() == edge.target())
        .map(|edge| edge.source().clone())
        .collect::<BTreeSet<_>>();
    let components = strongly_connected_components(nodes, &adjacency);
    components
        .into_iter()
        .filter(|component| component.len() > 1 || self_edges.contains(&component[0]))
        .map(|component| {
            let component_nodes = component.iter().cloned().collect::<BTreeSet<_>>();
            let cycle_edges = edges
                .iter()
                .filter(|edge| {
                    component_nodes.contains(edge.source())
                        && component_nodes.contains(edge.target())
                })
                .cloned()
                .collect();
            ImportCycle::new(component, cycle_edges)
        })
        .collect()
}

fn adjacency(
    nodes: &BTreeSet<ModuleId>,
    edges: &[ImportGraphEdge],
) -> BTreeMap<ModuleId, Vec<ModuleId>> {
    let mut adjacency = nodes
        .iter()
        .map(|node| (node.clone(), BTreeSet::new()))
        .collect::<BTreeMap<_, _>>();
    for edge in edges {
        adjacency
            .entry(edge.source().clone())
            .or_default()
            .insert(edge.target().clone());
    }
    adjacency
        .into_iter()
        .map(|(node, targets)| (node, targets.into_iter().collect()))
        .collect()
}

fn strongly_connected_components(
    nodes: &BTreeSet<ModuleId>,
    adjacency: &BTreeMap<ModuleId, Vec<ModuleId>>,
) -> Vec<Vec<ModuleId>> {
    let mut state = TarjanState::default();
    for node in nodes {
        if !state.indices.contains_key(node) {
            strong_connect(node.clone(), adjacency, &mut state);
        }
    }
    state.components
}

#[derive(Default)]
struct TarjanState {
    next_index: usize,
    indices: BTreeMap<ModuleId, usize>,
    lowlinks: BTreeMap<ModuleId, usize>,
    stack: Vec<ModuleId>,
    on_stack: BTreeSet<ModuleId>,
    components: Vec<Vec<ModuleId>>,
}

fn strong_connect(
    node: ModuleId,
    adjacency: &BTreeMap<ModuleId, Vec<ModuleId>>,
    state: &mut TarjanState,
) {
    let index = state.next_index;
    state.next_index += 1;
    state.indices.insert(node.clone(), index);
    state.lowlinks.insert(node.clone(), index);
    state.stack.push(node.clone());
    state.on_stack.insert(node.clone());

    if let Some(targets) = adjacency.get(&node) {
        for target in targets {
            if !state.indices.contains_key(target) {
                strong_connect(target.clone(), adjacency, state);
                let target_lowlink = state.lowlinks[target];
                let node_lowlink = state
                    .lowlinks
                    .get_mut(&node)
                    .expect("node lowlink must exist after recursive visit");
                *node_lowlink = (*node_lowlink).min(target_lowlink);
            } else if state.on_stack.contains(target) {
                let target_index = state.indices[target];
                let node_lowlink = state
                    .lowlinks
                    .get_mut(&node)
                    .expect("node lowlink must exist for stack target");
                *node_lowlink = (*node_lowlink).min(target_index);
            }
        }
    }

    if state.lowlinks[&node] == state.indices[&node] {
        let mut component = Vec::new();
        loop {
            let stacked = state
                .stack
                .pop()
                .expect("root node must be present on Tarjan stack");
            state.on_stack.remove(&stacked);
            let is_root = stacked == node;
            component.push(stacked);
            if is_root {
                break;
            }
        }
        component.sort();
        state.components.push(component);
    }
}

fn dependency_first_topological_order(
    nodes: &BTreeSet<ModuleId>,
    edges: &[ImportGraphEdge],
) -> Vec<ModuleId> {
    let mut dependency_counts = nodes
        .iter()
        .map(|node| (node.clone(), 0usize))
        .collect::<BTreeMap<_, _>>();
    let mut dependents_by_dependency = BTreeMap::<ModuleId, BTreeSet<ModuleId>>::new();

    for edge in edges {
        if let Some(count) = dependency_counts.get_mut(edge.source()) {
            *count += 1;
        }
        dependents_by_dependency
            .entry(edge.target().clone())
            .or_default()
            .insert(edge.source().clone());
    }

    let mut ready = dependency_counts
        .iter()
        .filter_map(|(node, count)| (*count == 0).then_some(node.clone()))
        .collect::<BTreeSet<_>>();
    let mut order = Vec::with_capacity(nodes.len());

    while let Some(node) = ready.pop_first() {
        order.push(node.clone());
        if let Some(dependents) = dependents_by_dependency.get(&node) {
            for dependent in dependents {
                let count = dependency_counts
                    .get_mut(dependent)
                    .expect("dependent must be present in accepted node set");
                *count -= 1;
                if *count == 0 {
                    ready.insert(dependent.clone());
                }
            }
        }
    }

    order
}

fn import_edge_cmp(left: &ImportGraphEdge, right: &ImportGraphEdge) -> Ordering {
    left.source()
        .cmp(right.source())
        .then_with(|| left.target().cmp(right.target()))
        .then_with(|| edge_provenance_cmp(left, right))
}

fn edge_provenance_cmp(left: &ImportGraphEdge, right: &ImportGraphEdge) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.range()).cmp(&range_key(right.range())))
}

fn import_cycle_cmp(left: &ImportCycle, right: &ImportCycle) -> Ordering {
    first_cycle_edge(left)
        .and_then(|left_edge| {
            first_cycle_edge(right).map(|right_edge| cycle_edge_cmp(left_edge, right_edge))
        })
        .unwrap_or_else(|| left.edges().len().cmp(&right.edges().len()))
        .then_with(|| left.modules().cmp(right.modules()))
        .then_with(|| edge_slice_cmp(left.edges(), right.edges(), cycle_edge_cmp))
}

fn first_cycle_edge(cycle: &ImportCycle) -> Option<&ImportGraphEdge> {
    cycle.edges().first()
}

const fn range_key(range: SourceRange) -> (usize, usize) {
    (range.start, range.end)
}

fn cycle_edge_cmp(left: &ImportGraphEdge, right: &ImportGraphEdge) -> Ordering {
    range_key(left.range())
        .cmp(&range_key(right.range()))
        .then_with(|| left.source().cmp(right.source()))
        .then_with(|| left.target().cmp(right.target()))
        .then_with(|| left.ordinal().cmp(&right.ordinal()))
}

fn edge_slice_cmp(
    left: &[ImportGraphEdge],
    right: &[ImportGraphEdge],
    cmp: fn(&ImportGraphEdge, &ImportGraphEdge) -> Ordering,
) -> Ordering {
    for (left_edge, right_edge) in left.iter().zip(right.iter()) {
        let ordering = cmp(left_edge, right_edge);
        if !ordering.is_eq() {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

#[cfg(test)]
mod tests;
