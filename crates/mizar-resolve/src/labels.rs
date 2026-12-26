//! Label declaration and citation resolution.
//!
//! This module implements the R-018 label-resolution slice. It resolves
//! theorem/lemma and proof-step label projections, keeps proof labels in a
//! separate lexical scope family, populates `LabelRefTable` outcomes, and
//! records crate-local/internal label conflict diagnostics. It does not prove
//! statements, instantiate templates, generate obligations, select ATP
//! premises, or assign public resolver diagnostic codes.

use crate::env::{
    ExportStatus, LabelEntry, LabelIndex, NamespacePath, SourceContributionId, SymbolEnv,
    SymbolKind, Visibility,
};
use crate::recovery::suppress_dependent_diagnostic_for_recovered_origin;
use crate::resolved_ast::{
    AmbiguousLabelRef, LabelCandidate, LabelExpectation, LabelKind, LabelOriginPath, LabelRef,
    LabelRefEntry, LabelRefId, LabelRefTable, LabelResolution, ModuleId, ReferenceSite,
    SemanticOrigin, SurfaceResolvedArena, SurfaceResolvedArenaError, UnresolvedLabelRef,
};
use mizar_session::{SourceAnchor, SourceRange};
use mizar_syntax::{SurfaceAst, SurfaceNodeId, SurfaceNodeKind, SurfaceNodeView, SurfaceTokenKind};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

/// Stable proof-label scope path.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LabelScopePath {
    path: Vec<u32>,
}

impl LabelScopePath {
    /// Creates a label scope path from stable proof-block components.
    #[must_use]
    pub fn new(path: impl Into<Vec<u32>>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the proof-block path components.
    #[must_use]
    pub fn path(&self) -> &[u32] {
        &self.path
    }

    fn contains(&self, other: &Self) -> bool {
        other.path.starts_with(&self.path)
    }
}

/// Source of a label projection.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelProjectionSource {
    /// Current-module label that becomes visible after the source-order ordinal.
    CurrentModule {
        /// Source-order ordinal after which this declaration is visible.
        visible_after_ordinal: usize,
        /// Proof scope for proof-step labels.
        proof_scope: Option<LabelScopePath>,
    },
    /// Imported public or dependency-summary label projection.
    Imported,
}

/// Common data for a resolver-visible label projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelProjectionData {
    /// Normalized label origin path.
    pub origin_path: LabelOriginPath,
    /// Declaring module.
    pub module: ModuleId,
    /// Namespace projection used for label lookup.
    pub namespace: NamespacePath,
    /// Primary source spelling.
    pub primary_spelling: String,
    /// Label kind.
    pub kind: LabelKind,
    /// Declaration source range.
    pub declaration_range: SourceRange,
    /// Normalized declaration provenance.
    pub origin: SemanticOrigin,
    /// Source contribution id.
    pub contribution: SourceContributionId,
}

/// Resolver-visible label projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelProjection {
    origin_path: LabelOriginPath,
    module: ModuleId,
    namespace: NamespacePath,
    primary_spelling: String,
    kind: LabelKind,
    visibility: Visibility,
    export_status: ExportStatus,
    declaration_range: SourceRange,
    origin: SemanticOrigin,
    contribution: SourceContributionId,
    source: LabelProjectionSource,
}

impl LabelProjection {
    /// Creates a current-module label projection.
    #[must_use]
    pub fn current_module(data: LabelProjectionData, visible_after_ordinal: usize) -> Self {
        Self {
            origin_path: data.origin_path,
            module: data.module,
            namespace: data.namespace,
            primary_spelling: data.primary_spelling,
            kind: data.kind,
            visibility: Visibility::Private,
            export_status: ExportStatus::LocalOnly,
            declaration_range: data.declaration_range,
            origin: data.origin,
            contribution: data.contribution,
            source: LabelProjectionSource::CurrentModule {
                visible_after_ordinal,
                proof_scope: None,
            },
        }
    }

    /// Creates a current-module proof-step label projection.
    #[must_use]
    pub fn proof_step(
        mut data: LabelProjectionData,
        visible_after_ordinal: usize,
        proof_scope: LabelScopePath,
    ) -> Self {
        data.kind = LabelKind::ProofStep;
        Self {
            origin_path: data.origin_path,
            module: data.module,
            namespace: data.namespace,
            primary_spelling: data.primary_spelling,
            kind: LabelKind::ProofStep,
            visibility: Visibility::Private,
            export_status: ExportStatus::LocalOnly,
            declaration_range: data.declaration_range,
            origin: data.origin,
            contribution: data.contribution,
            source: LabelProjectionSource::CurrentModule {
                visible_after_ordinal,
                proof_scope: Some(proof_scope),
            },
        }
    }

    /// Creates an imported theorem/lemma label projection.
    #[must_use]
    pub fn imported(data: LabelProjectionData) -> Self {
        Self {
            origin_path: data.origin_path,
            module: data.module,
            namespace: data.namespace,
            primary_spelling: data.primary_spelling,
            kind: data.kind,
            visibility: Visibility::Public,
            export_status: ExportStatus::ReExported,
            declaration_range: data.declaration_range,
            origin: data.origin,
            contribution: data.contribution,
            source: LabelProjectionSource::Imported,
        }
    }

    /// Sets visibility.
    #[must_use]
    pub const fn with_visibility(mut self, visibility: Visibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// Sets export status.
    #[must_use]
    pub const fn with_export_status(mut self, export_status: ExportStatus) -> Self {
        self.export_status = export_status;
        self
    }

    /// Returns the normalized label origin path.
    #[must_use]
    pub const fn origin_path(&self) -> &LabelOriginPath {
        &self.origin_path
    }

    /// Returns the declaring module.
    #[must_use]
    pub const fn module(&self) -> &ModuleId {
        &self.module
    }

    /// Returns the namespace projection.
    #[must_use]
    pub const fn namespace(&self) -> &NamespacePath {
        &self.namespace
    }

    /// Returns the primary source spelling.
    #[must_use]
    pub fn primary_spelling(&self) -> &str {
        &self.primary_spelling
    }

    /// Returns the label kind.
    #[must_use]
    pub const fn kind(&self) -> LabelKind {
        self.kind
    }

    /// Returns visibility.
    #[must_use]
    pub const fn visibility(&self) -> Visibility {
        self.visibility
    }

    /// Returns export status.
    #[must_use]
    pub const fn export_status(&self) -> ExportStatus {
        self.export_status
    }

    /// Returns the declaration range.
    #[must_use]
    pub const fn declaration_range(&self) -> SourceRange {
        self.declaration_range
    }

    /// Returns normalized provenance.
    #[must_use]
    pub const fn origin(&self) -> &SemanticOrigin {
        &self.origin
    }

    /// Returns the source contribution id.
    #[must_use]
    pub const fn contribution(&self) -> SourceContributionId {
        self.contribution
    }

    /// Returns projection source metadata.
    #[must_use]
    pub const fn source(&self) -> &LabelProjectionSource {
        &self.source
    }

    fn visible_after_ordinal(&self) -> Option<usize> {
        match &self.source {
            LabelProjectionSource::CurrentModule {
                visible_after_ordinal,
                ..
            } => Some(*visible_after_ordinal),
            LabelProjectionSource::Imported => None,
        }
    }

    fn proof_scope(&self) -> Option<&LabelScopePath> {
        match &self.source {
            LabelProjectionSource::CurrentModule { proof_scope, .. } => proof_scope.as_ref(),
            LabelProjectionSource::Imported => None,
        }
    }

    fn label_entry(&self) -> LabelEntry {
        LabelEntry::new(
            self.origin_path.clone(),
            self.kind,
            self.namespace.clone(),
            self.primary_spelling.clone(),
            self.origin.clone(),
            self.contribution,
        )
        .with_visibility(self.visibility)
        .with_export_status(self.export_status)
    }
}

/// Label-reference lookup scope.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelReferenceScope {
    /// Unqualified citation in an optional proof scope.
    Unqualified {
        /// Proof scope at the use site.
        proof_scope: Option<LabelScopePath>,
    },
    /// Qualified citation whose namespace prefix was already resolved.
    Qualified {
        /// Canonical target module.
        module: ModuleId,
        /// Namespace projection used for exported label lookup.
        namespace: NamespacePath,
    },
    /// Citation blocked by an unresolved namespace/module prefix.
    FailedNamespace,
}

/// Source-shaped label reference collected before table insertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelReferenceCandidate {
    site: ReferenceSite,
    origin: SemanticOrigin,
    ordinal: usize,
    expectation: LabelExpectation,
    scope: LabelReferenceScope,
}

impl LabelReferenceCandidate {
    /// Creates an unqualified proof/theorem citation candidate.
    #[must_use]
    pub const fn unqualified_citation(
        site: ReferenceSite,
        origin: SemanticOrigin,
        ordinal: usize,
        proof_scope: Option<LabelScopePath>,
    ) -> Self {
        Self {
            site,
            origin,
            ordinal,
            expectation: LabelExpectation::ProofOrTheorem,
            scope: LabelReferenceScope::Unqualified { proof_scope },
        }
    }

    /// Creates a qualified theorem citation candidate.
    #[must_use]
    pub const fn qualified_citation(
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
            expectation: LabelExpectation::Theorem,
            scope: LabelReferenceScope::Qualified { module, namespace },
        }
    }

    /// Creates a candidate blocked by an unresolved namespace.
    #[must_use]
    pub const fn failed_namespace(
        site: ReferenceSite,
        origin: SemanticOrigin,
        ordinal: usize,
        expectation: LabelExpectation,
    ) -> Self {
        Self {
            site,
            origin,
            ordinal,
            expectation,
            scope: LabelReferenceScope::FailedNamespace,
        }
    }

    /// Sets the expected label family.
    #[must_use]
    pub const fn with_expectation(mut self, expectation: LabelExpectation) -> Self {
        self.expectation = expectation;
        self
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

    /// Returns source-order ordinal.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// Returns expected label family.
    #[must_use]
    pub const fn expectation(&self) -> LabelExpectation {
        self.expectation
    }

    /// Returns lookup scope.
    #[must_use]
    pub const fn scope(&self) -> &LabelReferenceScope {
        &self.scope
    }
}

/// Normal-source proof-label projections and citation candidates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofLabelSourceCollection {
    projections: Vec<LabelProjection>,
    references: Vec<LabelReferenceCandidate>,
}

impl ProofLabelSourceCollection {
    /// Returns proof-step label projections in deterministic source order.
    #[must_use]
    pub fn projections(&self) -> &[LabelProjection] {
        &self.projections
    }

    /// Returns simple citation candidates in deterministic source order.
    #[must_use]
    pub fn references(&self) -> &[LabelReferenceCandidate] {
        &self.references
    }
}

/// Failure while collecting proof-label source projections.
#[derive(Debug)]
#[non_exhaustive]
pub enum ProofLabelSourceCollectionError {
    /// The complete surface-to-resolved structural map is invalid.
    SurfaceArena(SurfaceResolvedArenaError),
    /// A proof-scope component cannot be represented by `u32`.
    ScopeComponentOverflow {
        /// Surface node whose scope component overflowed.
        node: SurfaceNodeId,
    },
    /// A richer table-origin component cannot be represented by `u32`.
    StructuralPathComponentOverflow {
        /// Surface node whose structural-path component overflowed.
        node: SurfaceNodeId,
    },
}

impl fmt::Display for ProofLabelSourceCollectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SurfaceArena(error) => {
                write!(formatter, "invalid proof-label surface arena: {error}")
            }
            Self::ScopeComponentOverflow { node } => write!(
                formatter,
                "proof-label scope component at surface node {} cannot be represented",
                node.index()
            ),
            Self::StructuralPathComponentOverflow { node } => write!(
                formatter,
                "proof-label structural path component at surface node {} cannot be represented",
                node.index()
            ),
        }
    }
}

impl Error for ProofLabelSourceCollectionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::SurfaceArena(error) => Some(error),
            _ => None,
        }
    }
}

/// Validated collector for represented normal proof-step labels and citations.
pub struct ProofLabelSourceCollector<'a> {
    ast: &'a SurfaceAst,
    namespace: NamespacePath,
    contribution: SourceContributionId,
    resolved: &'a SurfaceResolvedArena,
}

impl<'a> ProofLabelSourceCollector<'a> {
    /// Creates a collector after validating the complete structural map.
    pub fn new(
        ast: &'a SurfaceAst,
        module: &ModuleId,
        namespace: NamespacePath,
        contribution: SourceContributionId,
        resolved: &'a SurfaceResolvedArena,
    ) -> Result<Self, ProofLabelSourceCollectionError> {
        resolved
            .validate_against(ast, module)
            .map_err(ProofLabelSourceCollectionError::SurfaceArena)?;
        Ok(Self {
            ast,
            namespace,
            contribution,
            resolved,
        })
    }

    /// Collects supported proof-step declarations and simple citations.
    ///
    /// The structural arena is revalidated on every call so a collector never
    /// relies on stale constructor validation.
    pub fn collect(&self) -> Result<ProofLabelSourceCollection, ProofLabelSourceCollectionError> {
        self.collect_impl(false, false, None, false)
    }

    pub fn collect_with_let_conditions(
        &self,
    ) -> Result<ProofLabelSourceCollection, ProofLabelSourceCollectionError> {
        self.collect_impl(true, false, None, false)
    }

    /// Collects labels and citations for bounded proof organization forms.
    ///
    /// This opt-in traversal keeps the existing collection payload and
    /// provenance while admitting Given/Consider conditions, block bodies,
    /// case branches, and iterative-equality justifications.
    pub fn collect_with_proof_organization(
        &self,
    ) -> Result<ProofLabelSourceCollection, ProofLabelSourceCollectionError> {
        self.collect_impl(true, true, None, false)
    }

    /// Collects authenticated theorem/lemma owner labels and proof labels.
    pub fn collect_with_theorem_owners(
        &self,
        symbols: &SymbolEnv,
    ) -> Result<ProofLabelSourceCollection, ProofLabelSourceCollectionError> {
        self.collect_impl(false, false, Some(symbols), false)
    }

    /// Collects native source-owner and organization identities without proof acceptance.
    ///
    /// Callers authenticate the complete environment with `validated_source_symbol_ast`.
    pub fn collect_with_native_proof_organization(
        &self,
        symbols: &SymbolEnv,
    ) -> Result<ProofLabelSourceCollection, ProofLabelSourceCollectionError> {
        self.collect_impl(true, true, Some(symbols), true)
    }

    fn collect_impl(
        &self,
        include_let_conditions: bool,
        include_proof_organization: bool,
        theorem_owners: Option<&SymbolEnv>,
        native: bool,
    ) -> Result<ProofLabelSourceCollection, ProofLabelSourceCollectionError> {
        self.resolved
            .validate_against(self.ast, self.resolved.module())
            .map_err(ProofLabelSourceCollectionError::SurfaceArena)?;

        if theorem_owners.is_some_and(|symbols| symbols.module_id() != self.resolved.module()) {
            return Ok(ProofLabelSourceCollection {
                projections: vec![],
                references: vec![],
            });
        }
        let Some(item_list) = exact_proof_label_item_list(self.ast) else {
            return Ok(ProofLabelSourceCollection {
                projections: Vec::new(),
                references: Vec::new(),
            });
        };
        let mut state = ProofLabelCollectionState::new(self, include_proof_organization, native);
        for child in item_list.child_views() {
            let (child, private) = if theorem_owners.is_some()
                && matches!(child.kind(), SurfaceNodeKind::VisibleItem)
            {
                let children = child.child_views().collect::<Vec<_>>();
                let [marker, theorem] = children.as_slice() else {
                    continue;
                };
                let marker_tokens = marker.child_views().collect::<Vec<_>>();
                if child.is_recovered()
                    || marker.is_recovered()
                    || !matches!(marker.kind(), SurfaceNodeKind::VisibilityMarker)
                    || !matches!(theorem.kind(), SurfaceNodeKind::TheoremItem)
                    || marker_tokens.len() != 1
                    || marker_tokens[0].is_recovered()
                    || !(token_is(&marker_tokens[0], SurfaceTokenKind::ReservedWord, "private")
                        || token_is(&marker_tokens[0], SurfaceTokenKind::ReservedWord, "public"))
                {
                    continue;
                }
                (
                    *theorem,
                    Some(token_is(
                        &marker_tokens[0],
                        SurfaceTokenKind::ReservedWord,
                        "private",
                    )),
                )
            } else {
                (child, None)
            };
            if child.is_recovered()
                || !(matches!(child.kind(), SurfaceNodeKind::TheoremItem)
                    || theorem_owners.is_some()
                        && matches!(child.kind(), SurfaceNodeKind::LemmaItem))
            {
                continue;
            }
            let owner = exact_theorem_owner(child, theorem_owners.is_some(), native);
            let Some(owner) = owner else {
                continue;
            };
            let owner_projection = theorem_owners
                .and_then(|symbols| state.push_theorem_owner(child, owner, symbols, private));
            if theorem_owners.is_some() && owner_projection.is_none() {
                continue;
            }
            state.visit_theorem(child, owner, include_let_conditions)?;
            if let Some(index) = owner_projection {
                state.set_projection_visible_after(index, state.ordinal);
            }
        }
        Ok(state.finish())
    }
}

#[derive(Clone, Copy)]
struct TheoremOwner<'a> {
    spelling: &'a str,
    spelling_range: SourceRange,
    proof: Option<SurfaceNodeView<'a>>,
}

struct ProofLabelCollectionState<'a, 'collector> {
    collector: &'collector ProofLabelSourceCollector<'a>,
    include_proof_organization: bool,
    native: bool,
    projections: Vec<LabelProjection>,
    references: Vec<LabelReferenceCandidate>,
    ordinal: usize,
    theorem_count: usize,
    owner_occurrences: BTreeMap<String, usize>,
    label_occurrences: BTreeMap<(Vec<u32>, String), usize>,
}

impl<'a, 'collector> ProofLabelCollectionState<'a, 'collector> {
    fn new(
        collector: &'collector ProofLabelSourceCollector<'a>,
        include_proof_organization: bool,
        native: bool,
    ) -> Self {
        Self {
            collector,
            include_proof_organization,
            native,
            projections: Vec::new(),
            references: Vec::new(),
            ordinal: 0,
            theorem_count: 0,
            owner_occurrences: BTreeMap::new(),
            label_occurrences: BTreeMap::new(),
        }
    }

    fn finish(self) -> ProofLabelSourceCollection {
        ProofLabelSourceCollection {
            projections: self.projections,
            references: self.references,
        }
    }

    fn visit_theorem(
        &mut self,
        theorem: SurfaceNodeView<'a>,
        owner: TheoremOwner<'a>,
        include_let_conditions: bool,
    ) -> Result<(), ProofLabelSourceCollectionError> {
        let Some(proof) = owner.proof else {
            if self.native {
                self.theorem_count += 1;
                self.ordinal += 1;
                for tail in theorem
                    .child_views()
                    .filter(|child| matches!(child.kind(), SurfaceNodeKind::JustificationClause))
                {
                    self.visit_justification(theorem, theorem, tail, self.ordinal, &[])?;
                }
            }
            return Ok(());
        };
        if !proof_block_boundary_is_supported(proof) {
            return Ok(());
        }

        let root_component = checked_scope_component(theorem.id(), self.theorem_count)?;
        self.theorem_count += 1;
        let owner_occurrence = self
            .owner_occurrences
            .entry(owner.spelling.to_owned())
            .or_insert(0);
        let current_owner_occurrence = *owner_occurrence;
        *owner_occurrence += 1;

        let scope = vec![root_component];
        self.visit_proof(
            theorem,
            owner.spelling,
            current_owner_occurrence,
            proof,
            &scope,
            &[],
            include_let_conditions,
        )
    }

    // Rationale: thread owner/scope identity and the opt-in collection mode without collector state.
    #[allow(clippy::too_many_arguments)]
    fn visit_proof(
        &mut self,
        theorem: SurfaceNodeView<'a>,
        owner_spelling: &str,
        owner_occurrence: usize,
        proof: SurfaceNodeView<'a>,
        scope: &[u32],
        relative_proof_path: &[u32],
        include_let_conditions: bool,
    ) -> Result<(), ProofLabelSourceCollectionError> {
        if !proof_block_boundary_is_supported(proof) {
            return Ok(());
        }

        let mut proof_child_index = 0_usize;
        for statement in proof.child_views() {
            if statement.is_recovered() {
                continue;
            }
            let visitable = matches!(
                statement.kind(),
                SurfaceNodeKind::CompactStatement | SurfaceNodeKind::ConclusionStatement
            ) || (include_let_conditions
                && matches!(statement.kind(), SurfaceNodeKind::LetStatement)
                && exact_compact_statement_label(statement).is_some())
                || (self.include_proof_organization
                    && proof_organization_statement(statement.kind(), self.native));
            if !visitable {
                continue;
            }
            self.visit_statement(
                theorem,
                owner_spelling,
                owner_occurrence,
                statement,
                scope,
                relative_proof_path,
                &mut proof_child_index,
                include_let_conditions,
            )?;
        }
        Ok(())
    }

    // Rationale: thread the frozen owner, scope, and sibling-allocation state explicitly.
    #[allow(clippy::too_many_arguments)]
    fn visit_statement(
        &mut self,
        theorem: SurfaceNodeView<'a>,
        owner_spelling: &str,
        owner_occurrence: usize,
        statement: SurfaceNodeView<'a>,
        scope: &[u32],
        relative_proof_path: &[u32],
        proof_child_index: &mut usize,
        include_let_conditions: bool,
    ) -> Result<(), ProofLabelSourceCollectionError> {
        if self.native && matches!(statement.kind(), SurfaceNodeKind::AnnotatedStatement) {
            let children = statement.child_views().collect::<Vec<_>>();
            let Some((actual, prefix)) = children.split_last() else {
                return Err(ProofLabelSourceCollectionError::SurfaceArena(
                    SurfaceResolvedArenaError::NodeKindMismatch {
                        node: statement.id(),
                    },
                ));
            };
            if prefix.is_empty()
                || prefix.iter().any(|row| {
                    row.is_recovered()
                        || !matches!(
                            row.kind(),
                            SurfaceNodeKind::Annotation | SurfaceNodeKind::LibraryAnnotation
                        )
                })
                || actual.is_recovered()
                || actual.kind() == &SurfaceNodeKind::AnnotatedStatement
                || !(proof_organization_statement(actual.kind(), true)
                    || matches!(
                        actual.kind(),
                        SurfaceNodeKind::SetStatement
                            | SurfaceNodeKind::TakeStatement
                            | SurfaceNodeKind::InlineFunctorDefinition
                            | SurfaceNodeKind::InlinePredicateDefinition
                    ))
            {
                return Err(ProofLabelSourceCollectionError::SurfaceArena(
                    SurfaceResolvedArenaError::NodeKindMismatch {
                        node: statement.id(),
                    },
                ));
            }
            return if proof_organization_statement(actual.kind(), true) {
                self.visit_statement(
                    theorem,
                    owner_spelling,
                    owner_occurrence,
                    *actual,
                    scope,
                    relative_proof_path,
                    proof_child_index,
                    include_let_conditions,
                )
            } else {
                Ok(())
            };
        }
        self.ordinal += 1;
        let statement_ordinal = self.ordinal;

        let branch = matches!(statement.kind(), SurfaceNodeKind::SupposeItem)
            || self.native && matches!(statement.kind(), SurfaceNodeKind::CaseItem);
        let branch_scope = if branch {
            let mut nested = scope.to_vec();
            nested.push(checked_scope_component(
                statement.id(),
                statement.id().index(),
            )?);
            nested
        } else {
            scope.to_vec()
        };
        let body_scope = if matches!(
            statement.kind(),
            SurfaceNodeKind::NowStatement | SurfaceNodeKind::HerebyStatement
        ) {
            let mut nested = scope.to_vec();
            nested.push(checked_scope_component(
                statement.id(),
                statement.id().index(),
            )?);
            nested
        } else if branch {
            branch_scope.clone()
        } else {
            scope.to_vec()
        };
        let mut statement_relative_path = relative_proof_path.to_vec();
        if matches!(
            statement.kind(),
            SurfaceNodeKind::NowStatement
                | SurfaceNodeKind::HerebyStatement
                | SurfaceNodeKind::SupposeItem
        ) || branch
        {
            statement_relative_path.push(checked_scope_component(
                statement.id(),
                statement.id().index(),
            )?);
        }
        let projection_indices = statement_labels(statement, self.native)
            .into_iter()
            .map(|(label_owner, label)| {
                self.push_projection(
                    theorem,
                    label_owner,
                    label,
                    owner_spelling,
                    owner_occurrence,
                    statement_ordinal,
                    if branch { &branch_scope } else { scope },
                    &statement_relative_path,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;

        for child in statement.child_views() {
            if child.is_recovered() {
                continue;
            }
            match child.kind() {
                SurfaceNodeKind::ProofBlock if proof_block_boundary_is_supported(child) => {
                    let component = checked_scope_component(child.id(), *proof_child_index)?;
                    *proof_child_index += 1;
                    let mut child_scope = body_scope.clone();
                    child_scope.push(component);
                    let mut child_relative_path = statement_relative_path.clone();
                    child_relative_path.push(component);
                    self.visit_proof(
                        theorem,
                        owner_spelling,
                        owner_occurrence,
                        child,
                        &child_scope,
                        &child_relative_path,
                        include_let_conditions,
                    )?;
                }
                SurfaceNodeKind::JustificationClause => {
                    self.visit_justification(
                        theorem,
                        statement,
                        child,
                        statement_ordinal,
                        &body_scope,
                    )?;
                }
                _ if self.include_proof_organization
                    && proof_organization_statement(child.kind(), self.native) =>
                {
                    self.visit_statement(
                        theorem,
                        owner_spelling,
                        owner_occurrence,
                        child,
                        &body_scope,
                        &statement_relative_path,
                        proof_child_index,
                        include_let_conditions,
                    )?;
                }
                _ if self.include_proof_organization
                    && matches!(child.kind(), SurfaceNodeKind::IterativeEqualityStep) =>
                {
                    for nested in child.child_views() {
                        if matches!(nested.kind(), SurfaceNodeKind::JustificationClause)
                            && !nested.is_recovered()
                        {
                            self.visit_justification(
                                theorem,
                                child,
                                nested,
                                statement_ordinal,
                                &body_scope,
                            )?;
                        }
                    }
                }
                _ => {}
            }
        }

        if !branch {
            for index in projection_indices {
                self.set_projection_visible_after(index, self.ordinal);
            }
        }
        Ok(())
    }

    // Rationale: keep every frozen identity/provenance component explicit at this single seam.
    #[allow(clippy::too_many_arguments)]
    fn push_projection(
        &mut self,
        theorem: SurfaceNodeView<'a>,
        statement: SurfaceNodeView<'a>,
        label: SurfaceNodeView<'a>,
        owner_spelling: &str,
        owner_occurrence: usize,
        visible_after: usize,
        scope: &[u32],
        relative_proof_path: &[u32],
    ) -> Result<usize, ProofLabelSourceCollectionError> {
        let Some(label_token) = label.as_token() else {
            return Err(ProofLabelSourceCollectionError::SurfaceArena(
                SurfaceResolvedArenaError::NodeKindMismatch { node: label.id() },
            ));
        };
        let spelling = label_token.text.as_ref();
        let occurrence_key = (scope.to_vec(), spelling.to_owned());
        let label_occurrence = self.label_occurrences.entry(occurrence_key).or_insert(0);
        let current_label_occurrence = *label_occurrence;
        *label_occurrence += 1;

        let structural_path = checked_structural_path(&[theorem.id(), statement.id(), label.id()])?;
        let module = self.collector.resolved.module().clone();
        let origin = SemanticOrigin::new(
            self.collector.ast.source_id,
            module.clone(),
            SourceAnchor::Range(label.range()),
            structural_path,
        );
        let owner_kind = if matches!(theorem.kind(), SurfaceNodeKind::LemmaItem) {
            "lemma"
        } else {
            "theorem"
        };
        let origin_path = proof_label_origin_path(
            &module,
            self.collector.contribution,
            (owner_kind, owner_spelling),
            owner_occurrence,
            relative_proof_path,
            spelling,
            current_label_occurrence,
        );
        let projection = LabelProjection::proof_step(
            LabelProjectionData {
                origin_path,
                module,
                namespace: self.collector.namespace.clone(),
                primary_spelling: spelling.to_owned(),
                kind: LabelKind::ProofStep,
                declaration_range: label.range(),
                origin,
                contribution: self.collector.contribution,
            },
            visible_after,
            LabelScopePath::new(scope.to_vec()),
        );
        let index = self.projections.len();
        self.projections.push(projection);
        Ok(index)
    }

    fn set_projection_visible_after(&mut self, index: usize, ordinal: usize) {
        if let LabelProjectionSource::CurrentModule {
            visible_after_ordinal,
            ..
        } = &mut self.projections[index].source
        {
            *visible_after_ordinal = ordinal;
        }
    }

    fn push_theorem_owner(
        &mut self,
        theorem: SurfaceNodeView<'a>,
        owner: TheoremOwner<'a>,
        symbols: &SymbolEnv,
        private: Option<bool>,
    ) -> Option<usize> {
        if owner
            .proof
            .is_some_and(|proof| !proof_block_boundary_is_supported(proof))
        {
            return None;
        }
        let module = self.collector.resolved.module();
        let owner_kind = match theorem.kind() {
            SurfaceNodeKind::TheoremItem => SymbolKind::Theorem,
            SurfaceNodeKind::LemmaItem => SymbolKind::Lemma,
            _ => return None,
        };
        let symbol = symbols
            .symbols()
            .iter()
            .filter(|entry| {
                entry.symbol().module() == module
                    && private.is_none_or(|private| {
                        entry.visibility()
                            == if private {
                                Visibility::Private
                            } else {
                                Visibility::Public
                            }
                            && entry.export_status()
                                == if private {
                                    ExportStatus::LocalOnly
                                } else {
                                    ExportStatus::Exported
                                }
                    })
                    && entry.kind() == owner_kind
                    && entry.namespace() == &self.collector.namespace
                    && entry.primary_spelling() == owner.spelling
                    && entry.contribution() == self.collector.contribution
                    && entry.origin().source_id() == self.collector.ast.source_id
                    && entry.origin().module_id() == module
                    && source_range_from_anchor(entry.origin().anchor()) == Some(theorem.range())
                    && !entry.origin().is_recovered()
            })
            .collect::<Vec<_>>();
        let [symbol] = symbol.as_slice() else {
            return None;
        };
        let owner_range = owner.spelling_range;
        let labels = symbols
            .labels()
            .visible_candidates(&self.collector.namespace, owner.spelling)
            .into_iter()
            .filter(|entry| {
                entry.kind() == LabelKind::Theorem
                    && entry.origin().module_id() == module
                    && entry.origin().source_id() == self.collector.ast.source_id
                    && entry.contribution() == symbol.contribution()
                    && !entry.origin().is_recovered()
            })
            .collect::<Vec<_>>();
        if labels.len() > 1
            || labels.first().is_some_and(|entry| {
                source_range_from_anchor(entry.origin().anchor()) != Some(owner_range)
            })
        {
            return None;
        }
        let (origin_path, origin, declaration_range, contribution) =
            if let Some(label) = labels.first().copied() {
                (
                    label.origin_path().clone(),
                    label.origin().clone(),
                    source_range_from_anchor(label.origin().anchor())?,
                    label.contribution(),
                )
            } else {
                (
                    LabelOriginPath::new(symbol.symbol().fqn().as_str()),
                    symbol.origin().clone(),
                    owner_range,
                    symbol.contribution(),
                )
            };
        let projection = LabelProjection::current_module(
            LabelProjectionData {
                origin_path,
                module: module.clone(),
                namespace: self.collector.namespace.clone(),
                primary_spelling: owner.spelling.to_owned(),
                kind: LabelKind::Theorem,
                declaration_range,
                origin,
                contribution,
            },
            usize::MAX,
        )
        .with_visibility(symbol.visibility())
        .with_export_status(symbol.export_status());
        let index = self.projections.len();
        self.projections.push(projection);
        Some(index)
    }

    fn visit_justification(
        &mut self,
        theorem: SurfaceNodeView<'a>,
        statement: SurfaceNodeView<'a>,
        justification: SurfaceNodeView<'a>,
        ordinal: usize,
        scope: &[u32],
    ) -> Result<(), ProofLabelSourceCollectionError> {
        let children = justification.child_views().collect::<Vec<_>>();
        let invalid = |node| {
            ProofLabelSourceCollectionError::SurfaceArena(
                SurfaceResolvedArenaError::NodeKindMismatch { node },
            )
        };
        if self.native
            && (children.len() != 2
                || !token_is(&children[0], SurfaceTokenKind::ReservedWord, "by")
                || children[1].kind() != &SurfaceNodeKind::ReferenceList
                || children.iter().any(|child| child.is_recovered()))
        {
            return Err(invalid(justification.id()));
        }
        if children.first().is_none_or(|first| {
            first.is_recovered() || !token_is(first, SurfaceTokenKind::ReservedWord, "by")
        }) {
            return Ok(());
        }
        let lists = children
            .iter()
            .copied()
            .filter(|child| matches!(child.kind(), SurfaceNodeKind::ReferenceList))
            .collect::<Vec<_>>();
        if lists.len() != 1 || lists[0].is_recovered() {
            return Ok(());
        }
        if self.native {
            let references = lists[0].child_views().collect::<Vec<_>>();
            if references.is_empty()
                || references.len().is_multiple_of(2)
                || references.iter().enumerate().any(|(index, child)| {
                    child.is_recovered()
                        || if index % 2 == 0 {
                            child.kind() != &SurfaceNodeKind::Reference
                        } else {
                            !token_is(child, SurfaceTokenKind::ReservedSymbol, ",")
                        }
                })
            {
                return Err(invalid(lists[0].id()));
            }
        }

        for reference in lists[0].child_views() {
            if reference.is_recovered() || !matches!(reference.kind(), SurfaceNodeKind::Reference) {
                continue;
            }
            let Some(identifier) = exact_simple_reference_identifier(reference) else {
                if self.native {
                    return Err(invalid(reference.id()));
                }
                continue;
            };
            let Some(resolved_node) = self.collector.resolved.resolved_node_for(reference.id())
            else {
                return Err(ProofLabelSourceCollectionError::SurfaceArena(
                    SurfaceResolvedArenaError::NodeCountMismatch,
                ));
            };
            let structural_path =
                checked_structural_path(&[theorem.id(), statement.id(), reference.id()])?;
            let origin = SemanticOrigin::new(
                self.collector.ast.source_id,
                self.collector.resolved.module().clone(),
                SourceAnchor::Range(reference.range()),
                structural_path,
            );
            let Some(identifier_token) = identifier.as_token() else {
                return Err(ProofLabelSourceCollectionError::SurfaceArena(
                    SurfaceResolvedArenaError::NodeKindMismatch {
                        node: identifier.id(),
                    },
                ));
            };
            self.references
                .push(LabelReferenceCandidate::unqualified_citation(
                    ReferenceSite::new(
                        resolved_node,
                        reference.range(),
                        identifier_token.text.as_ref(),
                    ),
                    origin,
                    ordinal,
                    Some(LabelScopePath::new(scope.to_vec())),
                ));
        }
        Ok(())
    }
}

fn exact_proof_label_item_list(ast: &SurfaceAst) -> Option<SurfaceNodeView<'_>> {
    let root = ast.root_view()?;
    if root.is_recovered() || !matches!(root.kind(), SurfaceNodeKind::Root) {
        return None;
    }
    let mut compilation_unit = None;
    for child in root.child_views() {
        match child.kind() {
            SurfaceNodeKind::Token(_) => {}
            SurfaceNodeKind::CompilationUnit
                if compilation_unit.is_none() && !child.is_recovered() =>
            {
                compilation_unit = Some(child);
            }
            _ => return None,
        }
    }
    let compilation_unit = compilation_unit?;
    let children = compilation_unit.child_views().collect::<Vec<_>>();
    if children.len() != 1
        || children[0].is_recovered()
        || !matches!(children[0].kind(), SurfaceNodeKind::ItemList)
    {
        return None;
    }
    Some(children[0])
}

fn proof_organization_statement(kind: &SurfaceNodeKind, native: bool) -> bool {
    matches!(
        kind,
        SurfaceNodeKind::CompactStatement
            | SurfaceNodeKind::ConclusionStatement
            | SurfaceNodeKind::LetStatement
            | SurfaceNodeKind::GivenStatement
            | SurfaceNodeKind::AssumptionStatement
            | SurfaceNodeKind::ThenStatement
            | SurfaceNodeKind::ConsiderStatement
            | SurfaceNodeKind::NowStatement
            | SurfaceNodeKind::HerebyStatement
            | SurfaceNodeKind::CaseReasoningStatement
            | SurfaceNodeKind::SupposeItem
            | SurfaceNodeKind::IterativeEqualityStatement
    ) || native
        && matches!(
            kind,
            SurfaceNodeKind::CaseItem
                | SurfaceNodeKind::ReconsiderStatement
                | SurfaceNodeKind::AnnotatedStatement
        )
}

fn statement_labels<'a>(
    statement: SurfaceNodeView<'a>,
    native: bool,
) -> Vec<(SurfaceNodeView<'a>, SurfaceNodeView<'a>)> {
    match statement.kind() {
        SurfaceNodeKind::LetStatement if native => condition_labels(statement),
        SurfaceNodeKind::ConclusionStatement | SurfaceNodeKind::CaseItem if native => {
            branch_labels(statement)
        }
        SurfaceNodeKind::LetStatement
        | SurfaceNodeKind::CompactStatement
        | SurfaceNodeKind::ConclusionStatement => exact_compact_statement_label(statement)
            .into_iter()
            .map(|label| (statement, label))
            .collect(),
        SurfaceNodeKind::GivenStatement | SurfaceNodeKind::ConsiderStatement => {
            condition_labels(statement)
        }
        SurfaceNodeKind::AssumptionStatement | SurfaceNodeKind::SupposeItem => {
            branch_labels(statement)
        }
        SurfaceNodeKind::NowStatement
        | SurfaceNodeKind::HerebyStatement
        | SurfaceNodeKind::CaseReasoningStatement
        | SurfaceNodeKind::IterativeEqualityStatement => exact_statement_label(statement)
            .into_iter()
            .map(|label| (statement, label))
            .collect(),
        _ => Vec::new(),
    }
}

fn condition_labels<'a>(
    statement: SurfaceNodeView<'a>,
) -> Vec<(SurfaceNodeView<'a>, SurfaceNodeView<'a>)> {
    statement
        .child_views()
        .filter(|child| matches!(child.kind(), SurfaceNodeKind::ConditionList))
        .flat_map(|conditions| {
            conditions
                .child_views()
                .filter(|child| matches!(child.kind(), SurfaceNodeKind::Proposition))
                .filter_map(|proposition| {
                    exact_statement_label(proposition).map(|label| (proposition, label))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn branch_labels<'a>(
    statement: SurfaceNodeView<'a>,
) -> Vec<(SurfaceNodeView<'a>, SurfaceNodeView<'a>)> {
    let labels = condition_labels(statement);
    if !labels.is_empty() {
        return labels;
    }
    statement
        .child_views()
        .filter(|child| matches!(child.kind(), SurfaceNodeKind::Proposition))
        .filter_map(|proposition| {
            exact_statement_label(proposition).map(|label| (proposition, label))
        })
        .collect()
}

fn exact_statement_label(statement: SurfaceNodeView<'_>) -> Option<SurfaceNodeView<'_>> {
    let children = statement.child_views().collect::<Vec<_>>();
    if children.len() < 2
        || children[0].is_recovered()
        || children[1].is_recovered()
        || !token_has_kind(&children[0], SurfaceTokenKind::Identifier)
        || !token_is(&children[1], SurfaceTokenKind::ReservedSymbol, ":")
    {
        return None;
    }
    Some(children[0])
}

fn exact_theorem_owner(
    item: SurfaceNodeView<'_>,
    allow_proofless: bool,
    native: bool,
) -> Option<TheoremOwner<'_>> {
    let expected_role = match item.kind() {
        SurfaceNodeKind::TheoremItem => "theorem",
        SurfaceNodeKind::LemmaItem => "lemma",
        _ => return None,
    };
    let children = item.child_views().collect::<Vec<_>>();
    if children.len() < 4 {
        return None;
    }
    let proofless = allow_proofless
        && children.first().is_some_and(|child| {
            token_is(child, SurfaceTokenKind::ReservedWord, "open")
                || token_is(child, SurfaceTokenKind::ReservedWord, "assumed")
        });
    let index = usize::from(proofless);
    let role_token = children.get(index)?;
    let spelling_token = children.get(index + 1)?;
    let colon = children.get(index + 2)?;
    if [role_token, spelling_token, colon]
        .iter()
        .any(|child| child.is_recovered())
        || !token_is(role_token, SurfaceTokenKind::ReservedWord, expected_role)
        || !token_has_kind(spelling_token, SurfaceTokenKind::Identifier)
        || !token_is(colon, SurfaceTokenKind::ReservedSymbol, ":")
    {
        return None;
    }
    if native {
        let tail = children.get(index + 4..)?;
        if children.iter().any(|child| child.is_recovered())
            || children.get(index + 3)?.kind() != &SurfaceNodeKind::FormulaExpression
            || !matches!(tail,
                [end] if token_is(end, SurfaceTokenKind::ReservedSymbol, ";"))
                && !matches!(tail, [justification, end]
                    if matches!(justification.kind(), SurfaceNodeKind::ProofBlock | SurfaceNodeKind::JustificationClause)
                    && token_is(end, SurfaceTokenKind::ReservedSymbol, ";"))
        {
            return None;
        }
    }
    let proofs = children
        .iter()
        .copied()
        .filter(|child| matches!(child.kind(), SurfaceNodeKind::ProofBlock))
        .collect::<Vec<_>>();
    let proof = match proofs.as_slice() {
        [proof] if !proofless && !proof.is_recovered() => Some(*proof),
        [] if proofless || native => None,
        _ => return None,
    };
    let spelling = spelling_token.as_token()?.text.as_ref();
    Some(TheoremOwner {
        spelling,
        spelling_range: spelling_token.range(),
        proof,
    })
}

fn proof_block_boundary_is_supported(proof: SurfaceNodeView<'_>) -> bool {
    if proof.is_recovered() || !matches!(proof.kind(), SurfaceNodeKind::ProofBlock) {
        return false;
    }
    let children = proof.child_views().collect::<Vec<_>>();
    let (Some(first), Some(last)) = (children.first(), children.last()) else {
        return false;
    };
    children.len() >= 2
        && !children.iter().any(|child| child.is_recovered())
        && token_is(first, SurfaceTokenKind::ReservedWord, "proof")
        && token_is(last, SurfaceTokenKind::ReservedWord, "end")
}

fn exact_compact_statement_label(statement: SurfaceNodeView<'_>) -> Option<SurfaceNodeView<'_>> {
    let statement = match statement.kind() {
        SurfaceNodeKind::LetStatement => {
            let condition_lists = statement
                .child_views()
                .filter(|child| matches!(child.kind(), SurfaceNodeKind::ConditionList))
                .collect::<Vec<_>>();
            *condition_lists
                .first()
                .filter(|_| condition_lists.len() == 1)?
        }
        SurfaceNodeKind::CompactStatement => statement,
        _ => return None,
    };
    let propositions = statement
        .child_views()
        .filter(|child| matches!(child.kind(), SurfaceNodeKind::Proposition))
        .collect::<Vec<_>>();
    if propositions.len() != 1 || propositions[0].is_recovered() {
        return None;
    }
    let children = propositions[0].child_views().collect::<Vec<_>>();
    if children.len() < 2
        || children[0].is_recovered()
        || children[1].is_recovered()
        || !token_has_kind(&children[0], SurfaceTokenKind::Identifier)
        || !token_is(&children[1], SurfaceTokenKind::ReservedSymbol, ":")
    {
        return None;
    }
    Some(children[0])
}

fn exact_simple_reference_identifier(
    reference: SurfaceNodeView<'_>,
) -> Option<SurfaceNodeView<'_>> {
    let children = reference.child_views().collect::<Vec<_>>();
    if children.len() != 1
        || children[0].is_recovered()
        || !token_has_kind(&children[0], SurfaceTokenKind::Identifier)
    {
        return None;
    }
    Some(children[0])
}

fn token_has_kind(node: &SurfaceNodeView<'_>, kind: SurfaceTokenKind) -> bool {
    node.as_token().is_some_and(|token| token.kind == kind)
}

fn token_is(node: &SurfaceNodeView<'_>, kind: SurfaceTokenKind, text: &str) -> bool {
    node.as_token()
        .is_some_and(|token| token.kind == kind && token.text.as_ref() == text)
}

fn checked_scope_component(
    node: SurfaceNodeId,
    value: usize,
) -> Result<u32, ProofLabelSourceCollectionError> {
    u32::try_from(value)
        .map_err(|_| ProofLabelSourceCollectionError::ScopeComponentOverflow { node })
}

fn checked_structural_component(
    node: SurfaceNodeId,
) -> Result<u32, ProofLabelSourceCollectionError> {
    checked_structural_component_value(node, node.index())
}

fn checked_structural_component_value(
    node: SurfaceNodeId,
    value: usize,
) -> Result<u32, ProofLabelSourceCollectionError> {
    u32::try_from(value)
        .map_err(|_| ProofLabelSourceCollectionError::StructuralPathComponentOverflow { node })
}

fn checked_structural_path(
    nodes: &[SurfaceNodeId],
) -> Result<Vec<u32>, ProofLabelSourceCollectionError> {
    nodes
        .iter()
        .copied()
        .map(checked_structural_component)
        .collect()
}

fn proof_label_origin_path(
    module: &ModuleId,
    contribution: SourceContributionId,
    (owner_kind, owner): (&str, &str),
    owner_occurrence: usize,
    proof_path: &[u32],
    label: &str,
    label_occurrence: usize,
) -> LabelOriginPath {
    let components = proof_path
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    LabelOriginPath::new(format!(
        "proof-step-v1|package={}:{}|module={}:{}|contribution={}|owner-kind={owner_kind}|owner={}:{}|owner-occurrence={}|proof-path={}:{}|label={}:{}|label-occurrence={}",
        module.package().as_str().len(),
        module.package().as_str(),
        module.path().as_str().len(),
        module.path().as_str(),
        contribution.index(),
        owner.len(),
        owner,
        owner_occurrence,
        proof_path.len(),
        components,
        label.len(),
        label,
        label_occurrence,
    ))
}

fn source_range_from_anchor(anchor: &SourceAnchor) -> Option<SourceRange> {
    if let SourceAnchor::Range(range) = anchor {
        Some(*range)
    } else {
        None
    }
}
/// Crate-local/internal label diagnostic kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LabelDiagnosticKind {
    /// Duplicate declaration in the same label scope.
    DuplicateLabel,
    /// Inner declaration conflicts with an already visible outer label.
    ConflictingVisibleLabel,
}

/// Crate-local/internal label diagnostic record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelDiagnostic {
    kind: LabelDiagnosticKind,
    spelling: String,
    label_kind: LabelKind,
    origin_path: LabelOriginPath,
    primary_range: SourceRange,
    related_ranges: Vec<SourceRange>,
}

impl LabelDiagnostic {
    fn new(
        kind: LabelDiagnosticKind,
        spelling: String,
        label_kind: LabelKind,
        origin_path: LabelOriginPath,
        primary_range: SourceRange,
        mut related_ranges: Vec<SourceRange>,
    ) -> Self {
        related_ranges.sort_by_key(|range| range_key(*range));
        related_ranges.dedup();
        Self {
            kind,
            spelling,
            label_kind,
            origin_path,
            primary_range,
            related_ranges,
        }
    }

    /// Returns the internal diagnostic kind.
    #[must_use]
    pub const fn kind(&self) -> LabelDiagnosticKind {
        self.kind
    }

    /// Returns the conflicting spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    /// Returns the label family involved.
    #[must_use]
    pub const fn label_kind(&self) -> LabelKind {
        self.label_kind
    }

    /// Returns the primary label origin path.
    #[must_use]
    pub const fn origin_path(&self) -> &LabelOriginPath {
        &self.origin_path
    }

    /// Returns the primary declaration range.
    #[must_use]
    pub const fn primary_range(&self) -> SourceRange {
        self.primary_range
    }

    /// Returns related declaration ranges.
    #[must_use]
    pub fn related_ranges(&self) -> &[SourceRange] {
        &self.related_ranges
    }
}

/// Deterministic label-resolution output.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LabelResolutionResult {
    index: LabelIndex,
    table: LabelRefTable,
    ids: Vec<LabelRefId>,
    diagnostics: Vec<LabelDiagnostic>,
}

impl LabelResolutionResult {
    fn new(
        index: LabelIndex,
        table: LabelRefTable,
        ids: Vec<LabelRefId>,
        mut diagnostics: Vec<LabelDiagnostic>,
    ) -> Self {
        diagnostics.sort_by(label_diagnostic_cmp);
        Self {
            index,
            table,
            ids,
            diagnostics,
        }
    }

    /// Returns the populated label index.
    #[must_use]
    pub const fn index(&self) -> &LabelIndex {
        &self.index
    }

    /// Returns the populated label-reference table.
    #[must_use]
    pub const fn table(&self) -> &LabelRefTable {
        &self.table
    }

    /// Returns table ids in deterministic reference order.
    #[must_use]
    pub fn ids(&self) -> &[LabelRefId] {
        &self.ids
    }

    /// Returns crate-local/internal label diagnostics.
    #[must_use]
    pub fn diagnostics(&self) -> &[LabelDiagnostic] {
        &self.diagnostics
    }

    /// Returns whether any label reference is unresolved.
    #[must_use]
    pub fn has_unresolved(&self) -> bool {
        self.ids.iter().any(|id| {
            self.table
                .get(*id)
                .is_some_and(|entry| matches!(entry.resolution(), LabelResolution::Unresolved(_)))
        })
    }
}

/// Label resolver over preliminary label projections.
pub struct LabelResolver<'a> {
    projections: &'a [LabelProjection],
}

impl<'a> LabelResolver<'a> {
    /// Creates a label resolver.
    #[must_use]
    pub const fn new(projections: &'a [LabelProjection]) -> Self {
        Self { projections }
    }

    /// Resolves label references for the current module.
    #[must_use]
    pub fn resolve(
        &self,
        current_module: &ModuleId,
        current_namespace: &NamespacePath,
        references: &[LabelReferenceCandidate],
    ) -> LabelResolutionResult {
        let mut ordered = references.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| label_reference_candidate_cmp(left, right));

        let mut table = LabelRefTable::new();
        let mut ids = Vec::with_capacity(ordered.len());
        for reference in ordered {
            let resolution = self.resolve_one(current_module, current_namespace, reference);
            let id = table.insert(LabelRefEntry::new(
                reference.site().clone(),
                resolution,
                reference.origin().clone(),
            ));
            ids.push(id);
        }

        LabelResolutionResult::new(self.label_index(), table, ids, self.diagnostics())
    }

    fn label_index(&self) -> LabelIndex {
        let mut index = LabelIndex::new();
        let mut ordered = self.projections.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| label_projection_cmp(left, right));
        for projection in ordered {
            if projection_index_visible(projection) {
                index.insert(projection.label_entry());
            }
        }
        index
    }

    fn diagnostics(&self) -> Vec<LabelDiagnostic> {
        let mut diagnostics = Vec::new();
        let mut ordered = self
            .projections
            .iter()
            .filter(|projection| {
                matches!(
                    projection.source(),
                    LabelProjectionSource::CurrentModule { .. }
                ) && !suppress_dependent_diagnostic_for_recovered_origin(projection.origin())
            })
            .collect::<Vec<_>>();
        ordered.sort_by(|left, right| label_projection_cmp(left, right));

        for index in 0..ordered.len() {
            let current = ordered[index];
            let mut duplicate_ranges = Vec::new();
            let mut conflict_ranges = Vec::new();
            for previous in &ordered[..index] {
                match label_conflict_kind(previous, current) {
                    Some(LabelDiagnosticKind::DuplicateLabel) => {
                        duplicate_ranges.push(previous.declaration_range());
                    }
                    Some(LabelDiagnosticKind::ConflictingVisibleLabel) => {
                        conflict_ranges.push(previous.declaration_range());
                    }
                    None => {}
                }
            }
            if !duplicate_ranges.is_empty() {
                diagnostics.push(LabelDiagnostic::new(
                    LabelDiagnosticKind::DuplicateLabel,
                    current.primary_spelling().to_owned(),
                    current.kind(),
                    current.origin_path().clone(),
                    current.declaration_range(),
                    duplicate_ranges,
                ));
            }
            if !conflict_ranges.is_empty() {
                diagnostics.push(LabelDiagnostic::new(
                    LabelDiagnosticKind::ConflictingVisibleLabel,
                    current.primary_spelling().to_owned(),
                    current.kind(),
                    current.origin_path().clone(),
                    current.declaration_range(),
                    conflict_ranges,
                ));
            }
        }
        diagnostics
    }

    fn resolve_one(
        &self,
        current_module: &ModuleId,
        current_namespace: &NamespacePath,
        reference: &LabelReferenceCandidate,
    ) -> LabelResolution {
        if reference.origin().is_recovered() || reference.site().spelling().is_empty() {
            return unresolved_label(reference);
        }

        match reference.scope() {
            LabelReferenceScope::Unqualified { proof_scope } => {
                self.resolve_unqualified(current_module, current_namespace, reference, proof_scope)
            }
            LabelReferenceScope::Qualified { module, namespace } => {
                self.resolve_qualified(current_module, module, namespace, reference)
            }
            LabelReferenceScope::FailedNamespace => unresolved_label(reference),
        }
    }

    fn resolve_unqualified(
        &self,
        current_module: &ModuleId,
        current_namespace: &NamespacePath,
        reference: &LabelReferenceCandidate,
        proof_scope: &Option<LabelScopePath>,
    ) -> LabelResolution {
        let proof_steps = self
            .projections
            .iter()
            .filter(|projection| {
                reference.expectation().accepts(projection.kind())
                    && projection.kind() == LabelKind::ProofStep
                    && projection.module() == current_module
                    && projection.primary_spelling() == reference.site().spelling()
                    && current_projection_visible(projection, current_module, reference.ordinal())
                    && reference_projection_visible(projection)
                    && proof_label_visible(projection.proof_scope(), proof_scope.as_ref())
            })
            .collect::<Vec<_>>();

        let current_theorems = self
            .projections
            .iter()
            .filter(|projection| {
                reference.expectation().accepts(projection.kind())
                    && projection.kind() == LabelKind::Theorem
                    && projection.module() == current_module
                    && projection.namespace() == current_namespace
                    && projection.primary_spelling() == reference.site().spelling()
                    && current_projection_visible(projection, current_module, reference.ordinal())
                    && reference_projection_visible(projection)
            })
            .collect::<Vec<_>>();

        let imported_theorems = self
            .projections
            .iter()
            .filter(|projection| {
                reference.expectation().accepts(projection.kind())
                    && projection.kind() == LabelKind::Theorem
                    && projection.namespace() == current_namespace
                    && projection.primary_spelling() == reference.site().spelling()
                    && imported_projection_visible(projection)
                    && reference_projection_visible(projection)
            })
            .collect::<Vec<_>>();

        let mut candidates = Vec::new();
        candidates.extend(proof_steps);
        candidates.extend(current_theorems);
        candidates.extend(imported_theorems);
        resolution_from_label_candidates(reference, candidates)
    }

    fn resolve_qualified(
        &self,
        current_module: &ModuleId,
        module: &ModuleId,
        namespace: &NamespacePath,
        reference: &LabelReferenceCandidate,
    ) -> LabelResolution {
        let candidates = self
            .projections
            .iter()
            .filter(|projection| {
                reference.expectation().accepts(projection.kind())
                    && projection.kind() == LabelKind::Theorem
                    && projection.module() == module
                    && projection.namespace() == namespace
                    && projection.primary_spelling() == reference.site().spelling()
                    && qualified_projection_visible(projection, current_module, reference.ordinal())
                    && reference_projection_visible(projection)
            })
            .collect::<Vec<_>>();
        resolution_from_label_candidates(reference, candidates)
    }
}

fn resolution_from_label_candidates(
    reference: &LabelReferenceCandidate,
    candidates: Vec<&LabelProjection>,
) -> LabelResolution {
    match candidates.len() {
        0 => unresolved_label(reference),
        1 => {
            let projection = candidates[0];
            LabelResolution::Resolved(LabelRef::new(
                projection.origin_path().clone(),
                projection.kind(),
                reference.site().range(),
            ))
        }
        _ => LabelResolution::Ambiguous(AmbiguousLabelRef::new(
            reference.site().spelling(),
            reference.site().range(),
            candidates
                .into_iter()
                .map(|candidate| {
                    LabelCandidate::new(
                        candidate.origin_path().clone(),
                        candidate.kind(),
                        candidate.declaration_range(),
                    )
                })
                .collect(),
        )),
    }
}

fn unresolved_label(reference: &LabelReferenceCandidate) -> LabelResolution {
    LabelResolution::Unresolved(UnresolvedLabelRef::new(
        reference.site().spelling(),
        reference.site().range(),
        reference.expectation(),
    ))
}

fn current_projection_visible(
    projection: &LabelProjection,
    current_module: &ModuleId,
    ordinal: usize,
) -> bool {
    projection.module() == current_module
        && projection
            .visible_after_ordinal()
            .is_some_and(|visible_after| visible_after < ordinal)
}

fn imported_projection_visible(projection: &LabelProjection) -> bool {
    matches!(projection.source(), LabelProjectionSource::Imported)
        && projection.visibility() == Visibility::Public
        && projection.export_status() != ExportStatus::LocalOnly
}

fn projection_index_visible(projection: &LabelProjection) -> bool {
    matches!(
        projection.source(),
        LabelProjectionSource::CurrentModule { .. }
    ) || imported_projection_visible(projection)
}

fn reference_projection_visible(projection: &LabelProjection) -> bool {
    !projection.origin().is_recovered()
}

fn qualified_projection_visible(
    projection: &LabelProjection,
    current_module: &ModuleId,
    ordinal: usize,
) -> bool {
    if projection.module() == current_module {
        current_projection_visible(projection, current_module, ordinal)
    } else {
        imported_projection_visible(projection)
    }
}

fn proof_label_visible(
    declaration_scope: Option<&LabelScopePath>,
    reference_scope: Option<&LabelScopePath>,
) -> bool {
    match (declaration_scope, reference_scope) {
        (Some(declaration_scope), Some(reference_scope)) => {
            declaration_scope.contains(reference_scope)
        }
        _ => false,
    }
}

fn label_conflict_kind(
    previous: &LabelProjection,
    current: &LabelProjection,
) -> Option<LabelDiagnosticKind> {
    if previous.module() != current.module()
        || previous.namespace() != current.namespace()
        || previous.primary_spelling() != current.primary_spelling()
        || previous.kind() != current.kind()
    {
        return None;
    }

    match (
        previous.kind(),
        previous.proof_scope(),
        current.proof_scope(),
    ) {
        (LabelKind::ProofStep, Some(previous_scope), Some(current_scope)) => {
            if previous_scope == current_scope {
                return Some(LabelDiagnosticKind::DuplicateLabel);
            }
            if previous_scope.contains(current_scope)
                && previous
                    .visible_after_ordinal()
                    .zip(current.visible_after_ordinal())
                    .is_some_and(|(previous_ordinal, current_ordinal)| {
                        previous_ordinal < current_ordinal
                    })
            {
                return Some(LabelDiagnosticKind::ConflictingVisibleLabel);
            }
            None
        }
        (LabelKind::Theorem | LabelKind::Definition | LabelKind::Registration, _, _) => {
            Some(LabelDiagnosticKind::DuplicateLabel)
        }
        _ => None,
    }
}

fn label_projection_cmp(left: &LabelProjection, right: &LabelProjection) -> Ordering {
    label_source_order_key(left)
        .cmp(&label_source_order_key(right))
        .then_with(|| {
            range_key(left.declaration_range()).cmp(&range_key(right.declaration_range()))
        })
        .then_with(|| left.origin_path().cmp(right.origin_path()))
        .then_with(|| left.kind().cmp(&right.kind()))
}

fn label_source_order_key(projection: &LabelProjection) -> (u8, usize) {
    match projection.source() {
        LabelProjectionSource::CurrentModule {
            visible_after_ordinal,
            ..
        } => (0, *visible_after_ordinal),
        LabelProjectionSource::Imported => (1, usize::MAX),
    }
}

fn label_reference_candidate_cmp(
    left: &LabelReferenceCandidate,
    right: &LabelReferenceCandidate,
) -> Ordering {
    left.ordinal()
        .cmp(&right.ordinal())
        .then_with(|| range_key(left.site().range()).cmp(&range_key(right.site().range())))
        .then_with(|| left.site().spelling().cmp(right.site().spelling()))
        .then_with(|| left.expectation().cmp(&right.expectation()))
}

fn label_diagnostic_cmp(left: &LabelDiagnostic, right: &LabelDiagnostic) -> Ordering {
    range_key(left.primary_range())
        .cmp(&range_key(right.primary_range()))
        .then_with(|| left.kind().cmp(&right.kind()))
        .then_with(|| left.spelling().cmp(right.spelling()))
        .then_with(|| left.label_kind().cmp(&right.label_kind()))
        .then_with(|| left.origin_path().cmp(right.origin_path()))
}

fn range_key(range: SourceRange) -> (String, usize, usize) {
    (format!("{:?}", range.source_id), range.start, range.end)
}

/// Derives unpublished public theorem-label rows from corresponding source inputs.
pub fn source_public_theorem_label_candidates(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<Option<Vec<mizar_artifact::module_summary::ExportedLabelSummary>>, String> {
    source
        .validate_against(ast, source.module())
        .map_err(|error| error.to_string())?;
    crate::symbols::validate_source_symbol_env(source, symbols)?;
    let Some(items) = exact_proof_label_item_list(ast) else {
        return Ok(None);
    };
    for item in items.child_views() {
        let item = if matches!(item.kind(), SurfaceNodeKind::VisibleItem) {
            let children = item.child_views().collect::<Vec<_>>();
            let [marker, theorem] = children.as_slice() else {
                return Ok(None);
            };
            let tokens = marker.child_views().collect::<Vec<_>>();
            if item.is_recovered()
                || marker.is_recovered()
                || !matches!(marker.kind(), SurfaceNodeKind::VisibilityMarker)
                || !matches!(theorem.kind(), SurfaceNodeKind::TheoremItem)
                || tokens.len() != 1
                || tokens[0].is_recovered()
                || !(token_is(&tokens[0], SurfaceTokenKind::ReservedWord, "private")
                    || token_is(&tokens[0], SurfaceTokenKind::ReservedWord, "public"))
            {
                return Ok(None);
            }
            *theorem
        } else {
            item
        };
        let Some(owner) = exact_theorem_owner(item, true, false) else {
            return Ok(None);
        };
        if item.is_recovered()
            || item
                .child_views()
                .any(|child| matches!(child.kind(), SurfaceNodeKind::JustificationClause))
            || owner
                .proof
                .is_some_and(|proof| !proof_block_boundary_is_supported(proof))
        {
            return Ok(None);
        }
    }
    if !symbols.labels().is_empty() {
        return Ok(None);
    }
    let namespace = NamespacePath::new(source.module().path().as_str());
    let owners = symbols
        .symbols()
        .iter()
        .filter(|entry| {
            entry.symbol().module() == source.module()
                && entry.namespace() == &namespace
                && matches!(entry.kind(), SymbolKind::Theorem | SymbolKind::Lemma)
                && entry.visibility() == Visibility::Public
                && entry.export_status() == ExportStatus::Exported
        })
        .collect::<Vec<_>>();
    let contributions = owners
        .iter()
        .map(|owner| owner.contribution())
        .collect::<std::collections::BTreeSet<_>>();
    let mut seen = std::collections::BTreeSet::new();
    let mut rows = Vec::new();
    for contribution in contributions {
        let collection = ProofLabelSourceCollector::new(
            ast,
            source.module(),
            namespace.clone(),
            contribution,
            source,
        )
        .and_then(|collector| collector.collect_with_theorem_owners(symbols))
        .map_err(|error| error.to_string())?;
        for projection in collection.projections().iter().filter(|projection| {
            projection.kind() == LabelKind::Theorem
                && projection.visibility() == Visibility::Public
                && projection.export_status() == ExportStatus::Exported
        }) {
            let matching = owners
                .iter()
                .filter(|owner| owner.symbol().fqn().as_str() == projection.origin_path().as_str())
                .collect::<Vec<_>>();
            let [owner] = matching.as_slice() else {
                return Ok(None);
            };
            if !seen.insert(owner.symbol()) {
                return Ok(None);
            }
            let range = projection.declaration_range();
            rows.push(mizar_artifact::module_summary::ExportedLabelSummary {
                origin_id: projection.origin_path().as_str().to_owned(),
                label: projection.primary_spelling().to_owned(),
                owner_fully_qualified_name: owner.symbol().fqn().as_str().to_owned(),
                visibility: "public".to_owned(),
                source_range: mizar_artifact::module_summary::SourceRangeSummary {
                    start_byte: u64::try_from(range.start)
                        .map_err(|_| "source label range start exceeds u64".to_owned())?,
                    end_byte: u64::try_from(range.end)
                        .map_err(|_| "source label range end exceeds u64".to_owned())?,
                },
                target_kind: "theorem".to_owned(),
            });
        }
    }
    if seen.len() != owners.len() {
        return Ok(None);
    }
    rows.sort_by(|left, right| {
        left.label
            .cmp(&right.label)
            .then_with(|| {
                left.owner_fully_qualified_name
                    .cmp(&right.owner_fully_qualified_name)
            })
            .then_with(|| left.origin_id.cmp(&right.origin_id))
    });
    Ok(Some(rows))
}

/// Associates unpublished public source owners with their written formula nodes.
pub fn source_public_theorem_formula_candidates(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<Option<BTreeMap<crate::resolved_ast::SymbolId, SurfaceNodeId>>, String> {
    let Some(rows) = source_public_theorem_label_candidates(ast, source, symbols)? else {
        return Ok(None);
    };
    let Some(items) = exact_proof_label_item_list(ast) else {
        return Ok(None);
    };
    let mut formulas = BTreeMap::new();
    for row in &rows {
        let owners = symbols
            .symbols()
            .iter()
            .filter(|entry| {
                entry.symbol().fqn().as_str() == row.owner_fully_qualified_name
                    && entry.primary_spelling() == row.label
            })
            .collect::<Vec<_>>();
        let [owner] = owners.as_slice() else {
            return Ok(None);
        };
        let Some(owner_range) = source_range_from_anchor(owner.origin().anchor()) else {
            return Ok(None);
        };
        let matches = items
            .child_views()
            .map(|item| {
                if matches!(item.kind(), SurfaceNodeKind::VisibleItem) {
                    item.child_views()
                        .nth(1)
                        .expect("validated theorem visibility wrapper")
                } else {
                    item
                }
            })
            .filter(|item| {
                item.range() == owner_range
                    && matches!(
                        (owner.kind(), item.kind()),
                        (SymbolKind::Theorem, SurfaceNodeKind::TheoremItem)
                            | (SymbolKind::Lemma, SurfaceNodeKind::LemmaItem)
                    )
                    && exact_theorem_owner(*item, true, false)
                        .is_some_and(|theorem| theorem.spelling == row.label)
            })
            .collect::<Vec<_>>();
        let [item] = matches.as_slice() else {
            return Ok(None);
        };
        let children = item.child_views().collect::<Vec<_>>();
        let [first, _, _, _, fifth, terminator] = children.as_slice() else {
            return Ok(None);
        };
        let proofless = token_is(first, SurfaceTokenKind::ReservedWord, "open")
            || token_is(first, SurfaceTokenKind::ReservedWord, "assumed");
        let colon = children[2 + usize::from(proofless)];
        let formula = children[3 + usize::from(proofless)];
        if formula.as_formula_expression().is_none()
            || (!proofless && !matches!(fifth.kind(), SurfaceNodeKind::ProofBlock))
            || !token_is(terminator, SurfaceTokenKind::ReservedSymbol, ";")
        {
            return Ok(None);
        }
        let range = formula.range();
        let boundary = if proofless { terminator } else { fifth };
        if owner_range.source_id != ast.source_id
            || range.start >= range.end
            || range.start < owner_range.start
            || range.end > owner_range.end
            || range.start < colon.range().end
            || range.end > boundary.range().start
        {
            return Ok(None);
        }
        let mut pending = vec![formula];
        while let Some(node) = pending.pop() {
            let child_range = node.range();
            if child_range.source_id != ast.source_id
                || child_range.start > child_range.end
                || child_range.start < range.start
                || child_range.end > range.end
                || matches!(
                    node.kind(),
                    SurfaceNodeKind::ProofBlock
                        | SurfaceNodeKind::JustificationClause
                        | SurfaceNodeKind::ComputationJustification
                )
            {
                return Ok(None);
            }
            pending.extend(node.child_views());
        }
        if formulas
            .insert(owner.symbol().clone(), formula.id())
            .is_some()
        {
            return Ok(None);
        }
    }
    Ok(Some(formulas))
}

/// Resolves a fully covered bounded batch of original source citations.
pub fn source_theorem_label_reference_candidates(
    ast: &SurfaceAst,
    source: &SurfaceResolvedArena,
    symbols: &SymbolEnv,
) -> Result<Option<LabelResolutionResult>, String> {
    if source_public_theorem_label_candidates(ast, source, symbols)?.is_none() {
        return Ok(None);
    }
    let contributions = symbols
        .contributions()
        .iter()
        .filter(|entry| {
            entry.module() == source.module()
                && matches!(entry.kind(), crate::env::ContributionKind::LocalSource { source_id } if *source_id == ast.source_id)
        })
        .collect::<Vec<_>>();
    let [contribution] = contributions.as_slice() else {
        return Ok(None);
    };
    let namespace = NamespacePath::new(source.module().path().as_str());
    let collection = ProofLabelSourceCollector::new(
        ast,
        source.module(),
        namespace.clone(),
        contribution.id(),
        source,
    )
    .and_then(|collector| collector.collect_with_theorem_owners(symbols))
    .map_err(|error| error.to_string())?;
    let Some(items) = exact_proof_label_item_list(ast) else {
        return Ok(None);
    };
    let mut pending = Vec::new();
    for item in items.child_views() {
        let item = if matches!(item.kind(), SurfaceNodeKind::VisibleItem) {
            item.child_views()
                .nth(1)
                .expect("validated private wrapper")
        } else {
            item
        };
        if let Some(proof) = exact_theorem_owner(item, true, false).and_then(|owner| owner.proof) {
            pending.push((proof, item, None, false));
        }
    }
    let mut visited = std::collections::BTreeSet::new();
    let mut sites = std::collections::BTreeSet::new();
    while let Some((node, parent, grandparent, in_let)) = pending.pop() {
        let range = node.range();
        if range.source_id != ast.source_id
            || range.source_id != parent.range().source_id
            || range.start > range.end
            || range.start < parent.range().start
            || range.end > parent.range().end
            || !visited.insert(node.id())
        {
            return Ok(None);
        }
        let children = node.child_views().collect::<Vec<_>>();
        if children
            .windows(2)
            .any(|pair| pair[0].range().end > pair[1].range().start)
        {
            return Ok(None);
        }
        match node.kind() {
            SurfaceNodeKind::ProofBlock
                if in_let
                    || !matches!(
                        parent.kind(),
                        SurfaceNodeKind::TheoremItem
                            | SurfaceNodeKind::LemmaItem
                            | SurfaceNodeKind::CompactStatement
                            | SurfaceNodeKind::ConclusionStatement
                    )
                    || !proof_block_boundary_is_supported(node)
                    || children[1..children.len() - 1].iter().any(|statement| {
                        !matches!(
                            statement.kind(),
                            SurfaceNodeKind::CompactStatement
                                | SurfaceNodeKind::ConclusionStatement
                                | SurfaceNodeKind::LetStatement
                        )
                    }) =>
            {
                return Ok(None);
            }
            SurfaceNodeKind::CompactStatement
            | SurfaceNodeKind::ConclusionStatement
            | SurfaceNodeKind::LetStatement
                if !matches!(parent.kind(), SurfaceNodeKind::ProofBlock) =>
            {
                return Ok(None);
            }
            SurfaceNodeKind::JustificationClause
                if in_let
                    || !matches!(
                        parent.kind(),
                        SurfaceNodeKind::CompactStatement | SurfaceNodeKind::ConclusionStatement
                    )
                    || children.len() != 2
                    || !token_is(&children[0], SurfaceTokenKind::ReservedWord, "by")
                    || !matches!(children[1].kind(), SurfaceNodeKind::ReferenceList) =>
            {
                return Ok(None);
            }
            SurfaceNodeKind::ReferenceList
                if in_let
                    || !matches!(parent.kind(), SurfaceNodeKind::JustificationClause)
                    || children.is_empty()
                    || children.len() % 2 != 1
                    || children.iter().enumerate().any(|(index, child)| {
                        if index % 2 == 0 {
                            !matches!(child.kind(), SurfaceNodeKind::Reference)
                        } else {
                            !token_is(child, SurfaceTokenKind::ReservedSymbol, ",")
                        }
                    }) =>
            {
                return Ok(None);
            }
            SurfaceNodeKind::Reference => {
                if in_let || !matches!(parent.kind(), SurfaceNodeKind::ReferenceList) {
                    return Ok(None);
                }
                let Some(identifier) = exact_simple_reference_identifier(node) else {
                    return Ok(None);
                };
                let Some(mapped) = source.resolved_node_for(node.id()) else {
                    return Ok(None);
                };
                let site = ReferenceSite::new(
                    mapped,
                    range,
                    identifier
                        .as_token()
                        .expect("validated identifier")
                        .text
                        .as_ref(),
                );
                if !sites.insert(mapped)
                    || collection
                        .references()
                        .iter()
                        .filter(|reference| reference.site() == &site)
                        .count()
                        != 1
                {
                    return Ok(None);
                }
            }
            SurfaceNodeKind::QualifiedReference
            | SurfaceNodeKind::GroupedReference
            | SurfaceNodeKind::GroupedReferenceItem
            | SurfaceNodeKind::BulkReference
            | SurfaceNodeKind::ComputationJustification => return Ok(None),
            _ => {}
        }
        if token_is(&node, SurfaceTokenKind::ReservedSymbol, ":") {
            let label = grandparent
                .filter(|statement: &SurfaceNodeView<'_>| {
                    matches!(statement.kind(), SurfaceNodeKind::CompactStatement)
                })
                .and_then(exact_compact_statement_label);
            if in_let
                || !matches!(parent.kind(), SurfaceNodeKind::Proposition)
                || parent.child_views().nth(1).map(|child| child.id()) != Some(node.id())
                || label.is_none_or(|label| {
                    collection
                        .projections()
                        .iter()
                        .filter(|projection| {
                            projection.kind() == LabelKind::ProofStep
                                && projection.declaration_range() == label.range()
                        })
                        .count()
                        != 1
                })
            {
                return Ok(None);
            }
        }
        let in_let = in_let || matches!(node.kind(), SurfaceNodeKind::LetStatement);
        pending.extend(
            children
                .into_iter()
                .map(|child| (child, node, Some(parent), in_let)),
        );
    }
    if sites.len() != collection.references().len()
        || ast.node_views().any(|node| {
            matches!(
                node.kind(),
                SurfaceNodeKind::ProofBlock
                    | SurfaceNodeKind::JustificationClause
                    | SurfaceNodeKind::ReferenceList
                    | SurfaceNodeKind::Reference
                    | SurfaceNodeKind::QualifiedReference
                    | SurfaceNodeKind::GroupedReference
                    | SurfaceNodeKind::GroupedReferenceItem
                    | SurfaceNodeKind::BulkReference
                    | SurfaceNodeKind::ComputationJustification
            ) && !visited.contains(&node.id())
        })
    {
        return Ok(None);
    }
    Ok(Some(LabelResolver::new(collection.projections()).resolve(
        source.module(),
        &namespace,
        collection.references(),
    )))
}

#[cfg(test)]
mod tests;
